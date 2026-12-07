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
            refresh_tick: Signal::new(0),
        }
    }

    pub fn dir(&self) -> PathBuf {
        data_dir()
    }

    /// Navigates forward, remembering where the user came from.
    pub fn go(mut self, route: Route) {
        let current = self.route.read().clone();
        if current != route {
            if route.is_tab() {
                self.history.write().clear();
            } else {
                self.history.write().push(current);
            }
        }
        self.route.set(route);
    }

    /// Replaces the stack (used after sign-in, sign-out and account deletion).
    pub fn reset_to(mut self, route: Route) {
        self.history.write().clear();
        self.route.set(route);
    }

    pub fn back(mut self) {
        let previous = self.history.write().pop();
        self.route.set(previous.unwrap_or(Route::Home));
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
