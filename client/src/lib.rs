//! Transport and domain layer shared by the KovaPay mobile UI.
//!
//! Nothing here depends on a UI framework, so it can be unit tested on the host
//! and reused by any future client (desktop, web, CLI).

pub mod api;
pub mod error;
pub mod format;
pub mod models;
pub mod qr;
pub mod session;
pub mod validation;

pub use api::Api;
pub use error::ApiError;
pub use models::*;
pub use session::StoredSession;

/// Default API origin. Override at build time with `KOVAPAY_API_URL`.
pub fn default_api_base() -> String {
    option_env!("KOVAPAY_API_URL")
        .map(str::to_string)
        .unwrap_or_else(|| "http://10.0.2.2:8080".to_string())
}
