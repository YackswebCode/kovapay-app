//! Every movement of money is confirmed with the 4-digit PIN. The PIN is
//! exchanged for a single-use transaction token by the backend, then the action
//! runs exactly once with an idempotency key.

use dioxus::prelude::*;
use kovapay_client::ApiError;

use crate::store::{PendingAction, Route, SendDraft, Store, ToastKind, WithdrawDraft};

pub fn pin_message(error: &ApiError) -> String {
    match error.code() {
        Some("pin_locked") => "Too many attempts. Try again in a few minutes.".into(),
        Some("invalid_pin") | Some("pin_incorrect") => "That PIN is not correct.".into(),
        _ => error.message(),
    }
}

fn pin_failed(mut store: Store, error: ApiError) {
    store.pin_busy.set(false);
    store.pin_entry.set(String::new());
    if error.is_unauthorized() {
        store.pending.set(None);
        store.fail(error);
        return;
    }
    store.pin_error.set(Some(pin_message(&error)));
}

/// Validates the PIN for the lock screen. The issued approval token is simply
/// discarded; the goal is to prove the caller knows the PIN.
pub fn unlock(mut store: Store, pin: String) {
    if pin.chars().count() != 4 || *store.pin_busy.peek() {
        return;
    }
    store.pin_busy.set(true);
    store.pin_error.set(None);
    spawn(async move {
        match store.api.approve_with_pin(&pin).await {
            Ok(_) => {
                store.pin_busy.set(false);
                store.clear_pin();
                store.unlocked.set(true);
                let destination = match store.profile.read().as_ref() {
                    Some(profile) if profile.is_kyc_verified() => Route::Home,
                    Some(_) => Route::Kyc,
                    None => Route::Login,
                };
                store.reset_to(destination);
                store.load_dashboard();
            }
            Err(error) => {
                if error.is_unauthorized() {
                    pin_failed(store, error);
                } else {
                    pin_failed(store, error);
                }
            }
        }
    });
}

/// Runs the pending action after a successful PIN approval.
pub fn confirm(mut store: Store, pin: String) {
    let Some(action) = store.pending.read().clone() else { return };
    if pin.chars().count() != 4 || *store.pin_busy.peek() {
        return;
    }
    store.pin_busy.set(true);
    store.pin_error.set(None);

    spawn(async move {
        let approval = match store.api.approve_with_pin(&pin).await {
            Ok(approval) => approval,
            Err(error) => {
                pin_failed(store, error);
                return;
            }
        };
        let token = approval.transaction_token;

        match action {
            PendingAction::Send(draft) => {
                let note = draft.note.trim();
                let result = store
                    .api
                    .send_crypto(
                        &draft.network,
                        &draft.asset,
                        &draft.address,
                        &draft.amount,
                        if note.is_empty() { None } else { Some(note) },
                        &token,
                    )
                    .await;
                store.pin_busy.set(false);
                match result {
                    Ok(outcome) => {
                        finish(store, Route::SendSuccess);
                        store.send_result.set(Some(outcome));
                        store.send_draft.set(SendDraft::default());
                        store.notify(ToastKind::Success, "Crypto sent");
                        store.load_dashboard();
                    }
                    Err(error) => pin_failed(store, error),
                }
            }
            PendingAction::Withdraw(draft) => {
                let result = store
                    .api
                    .withdraw(
                        &draft.amount,
                        &draft.bank_code,
                        &draft.account_number,
                        &draft.account_name,
                        None,
                        &token,
                    )
                    .await;
                store.pin_busy.set(false);
                match result {
                    Ok(outcome) => {
                        finish(store, Route::WithdrawSuccess);
                        store.withdraw_result.set(Some(outcome));
                        store.withdraw_draft.set(WithdrawDraft::default());
                        store.notify(ToastKind::Success, "Withdrawal submitted");
                        store.load_dashboard();
                    }
                    Err(error) => pin_failed(store, error),
                }
            }
            PendingAction::CloseAccount { password, reason } => {
                let result = store
                    .api
                    .close_account(&password, &pin, reason.as_deref())
                    .await;
                store.pin_busy.set(false);
                match result {
                    Ok(_) => {
                        store.pending.set(None);
                        store.clear_pin();
                        store.sign_out_local();
                        store.reset_to(Route::Welcome);
                        store.notify(ToastKind::Info, "Your account has been closed.");
                    }
                    Err(error) => pin_failed(store, error),
                }
            }
        }
    });
}

fn finish(mut store: Store, route: Route) {
    store.pending.set(None);
    store.clear_pin();
    store.reset_to(route);
}
