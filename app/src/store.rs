use std::path::PathBuf;

use dioxus::prelude::*;
use kovapay_client::session::{data_dir, Preferences};
use kovapay_client::{
    default_api_base, Api, ApiError, Catalog, Dashboard, KycStatus, Profile, SendOutcome,
    StoredSession, WithdrawalOutcome,
};

#[derive(Clone, PartialEq, Debug)]
pub enum Route {
    Welcome,
    Register,
    VerifyEmail { email: String, debug_code: Option<String> },
    Login,
    Forgot { email: String },
    ResetPassword { email: String, debug_code: Option<String> },
    SetupPin { change: bool },
    Unlock,
    Kyc,
    Home,
    Activity,
    Notifications,
    Wallets,
    WalletDetail { id: String },
    CreateWallet,
    Send,
    SendSuccess,
    Receive,
    Withdraw,
    WithdrawSuccess,
    Profile,
    Security,
    CloseAccount,
}

impl Route {
    pub fn is_tab(&self) -> bool {
        matches!(self, Route::Home | Route::Activity | Route::Wallets | Route::Profile)
    }

    pub fn is_public(&self) -> bool {
        matches!(
            self,
            Route::Welcome
                | Route::Register
                | Route::VerifyEmail { .. }
                | Route::Login
                | Route::Forgot { .. }
                | Route::ResetPassword { .. }
                | Route::Unlock
        )
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct SendDraft {
    pub network: String,
    pub asset: String,
    pub address: String,
    pub amount: String,
    pub note: String,
    pub naira_value: String,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct WithdrawDraft {
    pub amount: String,
    pub bank_code: String,
    pub bank_name: String,
    pub account_number: String,
    pub account_name: String,
    pub fee: String,
    pub total: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum PendingAction {
    Send(SendDraft),
    Withdraw(WithdrawDraft),
    CloseAccount { password: String, reason: Option<String> },
}

impl PendingAction {
    pub fn headline(&self) -> String {
        match self {
            PendingAction::Send(draft) => format!("Send {} {}", draft.amount, draft.asset),
            PendingAction::Withdraw(draft) => format!("Withdraw ₦{}", draft.amount),
            PendingAction::CloseAccount { .. } => "Close your KovaPay account".to_string(),
        }
    }

    pub fn detail(&self) -> String {
        match self {
            PendingAction::Send(draft) => {
                if draft.naira_value.is_empty() {
                    draft.address.clone()
                } else {
                    format!("{} · ≈ ₦{}", draft.address, draft.naira_value)
                }
            }
            PendingAction::Withdraw(draft) => format!(
                "{} · {} · {}",
                draft.account_name, draft.account_number, draft.bank_name
            ),
            PendingAction::CloseAccount { .. } => {
                "This permanently deletes your wallets, accounts and history.".to_string()
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ToastMsg {
    pub text: String,
    pub kind: ToastKind,
}

/// Application-wide state.
///
/// The store is deliberately `Copy`: every screen can capture it in as many
/// event handlers as it likes without cloning, which keeps view code free of
/// ownership noise. `Api` lives for the process lifetime.
#[derive(Clone, Copy)]
pub struct Store {
    pub api: &'static Api,
    pub route: Signal<Route>,
    pub history: Signal<Vec<Route>>,
    pub profile: Signal<Option<Profile>>,
    pub kyc: Signal<Option<KycStatus>>,
    pub dashboard: Signal<Option<Dashboard>>,
    pub catalog: Signal<Option<Catalog>>,
    pub prefs: Signal<Preferences>,
    pub toast: Signal<Option<ToastMsg>>,
    pub pending: Signal<Option<PendingAction>>,
    pub pin_entry: Signal<String>,
    pub pin_error: Signal<Option<String>>,
    pub pin_busy: Signal<bool>,
    pub unlocked: Signal<bool>,
    pub send_draft: Signal<SendDraft>,
    pub withdraw_draft: Signal<WithdrawDraft>,
    pub send_result: Signal<Option<SendOutcome>>,
    pub withdraw_result: Signal<Option<WithdrawalOutcome>>,
    /// The wallet the API just created. The dashboard refresh is async, so the
    /// detail screen falls back to this until the list catches up.
    pub created_wallet: Signal<Option<kovapay_client::Wallet>>,
    pub notifications: Signal<Vec<kovapay_client::Notification>>,
    pub notifications_unread: Signal<i64>,
    pub refresh_tick: Signal<u32>,
}

impl Store {
    pub fn new() -> Self {
        let api: &'static Api = Box::leak(Box::new(Api::new(default_api_base())));
        let dir = data_dir();
        Self {
            api,
            route: Signal::new(Route::Welcome),
            history: Signal::new(Vec::new()),
            profile: Signal::new(None),
            kyc: Signal::new(None),
            dashboard: Signal::new(None),
            catalog: Signal::new(None),
            prefs: Signal::new(Preferences::load(&dir)),
            toast: Signal::new(None),
            pending: Signal::new(None),
            pin_entry: Signal::new(String::new()),
            pin_error: Signal::new(None),
            pin_busy: Signal::new(false),
            unlocked: Signal::new(false),
            send_draft: Signal::new(SendDraft::default()),
            withdraw_draft: Signal::new(WithdrawDraft::default()),
            send_result: Signal::new(None),
            withdraw_result: Signal::new(None),
            created_wallet: Signal::new(None),
            notifications: Signal::new(Vec::new()),
            notifications_unread: Signal::new(0),
            refresh_tick: Signal::new(0),
        }
    }

    pub fn dir(&self) -> PathBuf {
        data_dir()
    }

    /// Navigates forward, remembering where the user came from.
    pub fn go(mut self, route: Route) {
        let current = self.route.read().clone();
        let is_tab = route.is_tab();
        if current != route {
            if is_tab {
                self.history.write().clear();
            } else {
                self.history.write().push(current);
            }
            // Mirror pushed screens into WebView history so the Android back key
            // rewinds in-app instead of closing the app.
            if !is_tab {
                let _ = document::eval(
                    "try { history.pushState({ kova: 1 }, ''); window.__kovaDepth = (window.__kovaDepth || 0) + 1; } catch (e) {}",
                );
            }
        }
        self.route.set(route);
    }

    /// Replaces the stack (used after sign-in, sign-out and account deletion).
    pub fn reset_to(mut self, route: Route) {
        self.history.write().clear();
        self.route.set(route);
        // Reset the browser-side depth so a tab never unwinds pre-login screens.
        let _ = document::eval("try { window.__kovaDepth = 0; } catch (e) {}");
    }

    /// Pops one screen when the WebView reports a back navigation (hardware
    /// back key or an in-app back button that called `history.back()`).
    pub fn pop_route(mut self) {
        if let Some(previous) = self.history.write().pop() {
            self.route.set(previous);
        }
    }

    /// In-app back: drive the WebView history so the hardware back key and the
    /// back button share one path. Falls back to the Rust stack if the browser
    /// has no entry for us.
    pub fn back(mut self) {
        if self.history.read().is_empty() {
            self.route.set(Route::Home);
            return;
        }
        spawn(async move {
            let mut eval = document::eval(
                "if ((window.__kovaDepth || 0) > 0) { history.back(); dioxus.send(true); } else { dioxus.send(false); }",
            );
            let went = eval.recv::<bool>().await.unwrap_or(false);
            if !went {
                self.pop_route();
            }
        });
    }

    pub fn notify(mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast.set(Some(ToastMsg { text: text.into(), kind }));
    }

    pub fn fail(mut self, error: ApiError) {
        if error.is_unauthorized() {
            self.sign_out_local();
            self.reset_to(Route::Login);
            self.notify(ToastKind::Info, "Session ended. Please sign in again.");
        } else {
            self.notify(ToastKind::Error, error.message());
        }
    }

    pub fn clear_pin(mut self) {
        self.pin_entry.set(String::new());
        self.pin_error.set(None);
    }

    pub fn request_action(mut self, action: PendingAction) {
        self.clear_pin();
        self.pending.set(Some(action));
    }

    pub fn sign_out_local(mut self) {
        self.api.clear_tokens();
        StoredSession::clear(&self.dir());
        self.profile.set(None);
        self.dashboard.set(None);
        self.kyc.set(None);
        self.unlocked.set(false);
        self.pending.set(None);
        self.notifications.set(Vec::new());
        self.notifications_unread.set(0);
        self.history.write().clear();
    }

    pub fn store_session(&self) {
        if let Some(session) = self.api.stored() {
            let _ = session.save(&self.dir());
        }
    }

    pub fn save_prefs(mut self) {
        let snapshot = self.prefs.read().clone();
        snapshot.save(&self.dir());
    }

    /// Persists the two dashboard switches without tracking signals, which keeps
    /// it safe to call from an effect.
    pub fn set_prefs(mut self, hide_balance: bool, push_enabled: bool) {
        let mut snapshot = Preferences::load(&self.dir());
        snapshot.last_email = self.prefs.peek().last_email.clone();
        snapshot.hide_balance = hide_balance;
        snapshot.push_enabled = push_enabled;
        snapshot.save(&self.dir());
        self.prefs.set(snapshot);
    }

    /// Restores a persisted session, then decides the first screen: PIN lock for
    /// returning users, identity verification for new ones.
    pub fn boot(mut self) {
        let mut store = self;
        spawn(async move {
            let session = StoredSession::load(&store.dir());
            let Some(session) = session else { return };
            store.api.restore(&session);
            match store.api.profile().await {
                Ok(profile) => {
                    let pin_set = profile.pin_set;
                    let kyc_done = profile.is_kyc_verified();
                    store.profile.set(Some(profile));
                    if pin_set {
                        store.reset_to(Route::Unlock);
                    } else if kyc_done {
                        store.reset_to(Route::Home);
                        store.unlocked.set(true);
                    } else {
                        store.reset_to(Route::Kyc);
                        store.unlocked.set(true);
                    }
                    store.load_dashboard();
                }
                Err(_) => {
                    store.api.clear_tokens();
                    StoredSession::clear(&store.dir());
                    store.reset_to(Route::Welcome);
                }
            }
        });
    }

    pub fn load_dashboard(mut self) {
        let mut store = self;
        spawn(async move {
            match store.api.dashboard().await {
                Ok(dashboard) => {
                    store.profile.set(Some(dashboard.profile.clone()));
                    store.dashboard.set(Some(dashboard));
                    store.refresh_tick.with_mut(|t| *t += 1);
                }
                Err(e) => {
                    if e.is_unauthorized() {
                        store.fail(e);
                    }
                }
            }
        });
        store.load_notifications();
    }

    /// Pulls the first page of notifications plus the unread count.
    pub fn load_notifications(mut self) {
        let mut store = self;
        spawn(async move {
            if let Ok(page) = store.api.notifications(50, 0).await {
                store.notifications.set(page.items);
                store.notifications_unread.set(page.unread);
            }
        });
    }

    pub fn mark_all_notifications_read(mut self) {
        let mut store = self;
        spawn(async move {
            if store.api.mark_all_notifications_read().await.is_ok() {
                store.notifications.with_mut(|items| {
                    for item in items.iter_mut() {
                        if item.read_at.is_none() {
                            item.read_at = Some(String::from("read"));
                        }
                    }
                });
                store.notifications_unread.set(0);
            }
        });
    }

    pub fn mark_notification_read(mut self, id: String) {
        let mut store = self;
        let id_for_api = id.clone();
        spawn(async move {
            if store.api.mark_notification_read(&id_for_api).await.is_ok() {
                store.notifications.with_mut(|items| {
                    if let Some(item) = items.iter_mut().find(|n| n.id == id_for_api) {
                        item.read_at = Some(String::from("read"));
                    }
                });
                let next = (*store.notifications_unread.peek() - 1).max(0);
                store.notifications_unread.set(next);
            }
        });
    }

    /// Stable install id used to tell this phone apart from another device.
    pub fn device(&self) -> kovapay_client::api::DeviceInfo {
        let id = self.prefs.read().device_id.clone();
        kovapay_client::api::DeviceInfo::default().with_install_id(id)
    }

    pub fn load_catalog(mut self) {
        if self.catalog.read().is_some() {
            return;
        }
        let mut store = self;
        spawn(async move {
            if let Ok(catalog) = store.api.catalog().await {
                store.catalog.set(Some(catalog));
            }
        });
    }

    pub fn load_kyc(mut self) {
        let mut store = self;
        spawn(async move {
            if let Ok(status) = store.api.kyc_status().await {
                store.kyc.set(Some(status));
            }
        });
    }

    pub fn ledger_balance(&self) -> String {
        self.dashboard
            .read()
            .as_ref()
            .map(|d| d.ledger.available.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "0.00".into())
    }

    pub fn virtual_accounts(&self) -> Vec<kovapay_client::VirtualAccount> {
        self.dashboard
            .read()
            .as_ref()
            .map(|d| d.virtual_accounts.clone())
            .unwrap_or_default()
    }

    pub fn wallets(&self) -> Vec<kovapay_client::Wallet> {
        self.dashboard
            .read()
            .as_ref()
            .map(|d| d.wallets.clone())
            .unwrap_or_default()
    }

    pub fn recent(&self) -> Vec<kovapay_client::Transaction> {
        self.dashboard
            .read()
            .as_ref()
            .map(|d| d.recent.clone())
            .unwrap_or_default()
    }

    pub fn is_sandbox(&self) -> bool {
        self.profile
            .read()
            .as_ref()
            .map(|p| p.environment != "live")
            .unwrap_or(false)
    }
}
