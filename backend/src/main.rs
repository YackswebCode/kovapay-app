mod api;
mod auth_user;
mod banks;
mod catalog;
mod config;
mod error;
mod kovapay;
mod mail;
mod models;
mod normalize;
mod push;
mod ratelimit;
mod security;
mod state;

use std::sync::Arc;
use std::time::Duration;

use axum::http::{header, HeaderValue, Method};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,kovapay_api=debug,tower_http=info")),
        )
        .init();

    let cfg = Arc::new(Config::from_env()?);

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&cfg.database_url)
        .await
        .map_err(|e| anyhow::anyhow!("could not connect to Postgres: {e}"))?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let http = reqwest::Client::new();
    let state = AppState {
        db: pool,
        cfg: cfg.clone(),
        kova: kovapay::KovaPay::new(&cfg),
        mail: Arc::new(mail::Mailer::new(cfg.smtp.as_ref())),
        push: Arc::new(push::Push::new(http, cfg.fcm_service_account.as_deref())),
        limits: Arc::new(ratelimit::Limiters::new()),
    };

    let cors = if cfg.cors_origins.is_empty() {
        CorsLayer::new()
    } else {
        let origins: Vec<HeaderValue> = cfg
            .cors_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods(Any)
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::ACCEPT,
                header::USER_AGENT,
                axum::http::HeaderName::from_static("idempotency-key"),
                axum::http::HeaderName::from_static("x-transaction-token"),
            ])
            .max_age(Duration::from_secs(600))
    };

    let router = Router::new()
        .route("/healthz", get(health))
        // Auth
        .route("/v1/auth/register", post(api::auth::register))
        .route("/v1/auth/verify-email", post(api::auth::verify_email))
        .route("/v1/auth/resend-otp", post(api::auth::resend_otp))
        .route("/v1/auth/login", post(api::auth::login))
        .route("/v1/auth/refresh", post(api::auth::refresh))
        .route("/v1/auth/logout", post(api::auth::logout))
        .route("/v1/auth/pin", post(api::auth::set_pin))
        .route("/v1/auth/pin/verify", post(api::auth::verify_pin))
        .route("/v1/auth/pin/change", post(api::auth::change_pin))
        .route("/v1/auth/password/forgot", post(api::auth::forgot_password))
        .route("/v1/auth/password/reset", post(api::auth::reset_password))
        .route("/v1/auth/password/change", post(api::auth::change_password))
        // Account
        .route("/v1/me", get(api::profile::me).patch(api::profile::update_me))
        .route("/v1/me", delete(api::profile::close_account))
        .route("/v1/me/security", get(api::profile::security))
        .route("/v1/me/sessions/{id}", delete(api::profile::revoke_session))
        .route("/v1/me/device", post(api::profile::register_device))
        // Notifications
        .route(
            "/v1/notifications",
            get(api::notifications::list).post(api::notifications::mark_all_read),
        )
        .route("/v1/notifications/read-all", post(api::notifications::mark_all_read))
        .route("/v1/notifications/{id}/read", post(api::notifications::mark_read))
        .route("/v1/admin/notifications", post(api::notifications::broadcast))
        // Identity
        .route("/v1/kyc", get(api::kyc::status))
        .route("/v1/kyc/verify", post(api::kyc::verify))
        .route("/v1/kyc/identities", post(api::kyc::add_identity))
        // Wallets
        .route("/v1/catalog", get(api::wallets::catalog))
        .route("/v1/wallets", get(api::wallets::list).post(api::wallets::create))
        .route("/v1/wallets/{id}", delete(api::wallets::remove))
        .route("/v1/wallets/{id}/balance", get(api::wallets::balance))
        // Money
        .route("/v1/dashboard", get(api::money::dashboard))
        .route("/v1/ledger", get(api::money::ledger))
        .route("/v1/transactions", get(api::money::transactions))
        .route("/v1/crypto/quote", get(api::money::quote))
        .route("/v1/crypto/send", post(api::money::send_crypto))
        .route(
            "/v1/virtual-accounts",
            get(api::money::list_virtual_accounts).post(api::money::create_virtual_account),
        )
        .route("/v1/banks", get(api::money::banks))
        .route("/v1/banks/resolve", post(api::money::resolve_bank))
        .route("/v1/withdrawals/fee", post(api::money::withdrawal_fee))
        .route("/v1/withdrawals", post(api::money::withdraw))
        .route("/v1/withdrawals/{reference}", get(api::money::withdrawal))
        .route("/v1/sandbox/fund", post(api::money::sandbox_fund))
        // Provider callbacks
        .route("/webhooks/kovapay", post(api::webhooks::receive))
        .fallback(not_found)
        .layer(TraceLayer::new_for_http())
        .layer(RequestBodyLimitLayer::new(256 * 1024))
        .layer(TimeoutLayer::new(Duration::from_secs(120)))
        .layer(cors)
        .with_state(state);

    tracing::info!(
        bind = %cfg.bind,
        environment = cfg.kova_env.as_str(),
        simulator = cfg.kova_mock,
        "KovaPay mobile API starting"
    );

    let listener = tokio::net::TcpListener::bind(cfg.bind).await?;
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "kovapay-mobile-api",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn not_found(method: Method, uri: axum::http::Uri) -> (axum::http::StatusCode, Json<serde_json::Value>) {
    (
        axum::http::StatusCode::NOT_FOUND,
        Json(json!({
            "error": {
                "code": "not_found",
                "message": format!("No route for {method} {uri}")
            }
        })),
    )
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
