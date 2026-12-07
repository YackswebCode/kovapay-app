//! Withdrawing naira from the ledger to a Nigerian bank account.

use dioxus::prelude::*;
use kovapay_client::format::naira;
use kovapay_client::validation;

use crate::components::{AppBar, Field, KeyValue, Notice, SectionHead};
use crate::icons::Icon;
use crate::store::{PendingAction, Route, Store, ToastKind, WithdrawDraft};

#[component]
pub fn Withdraw() -> Element {
    let mut store = use_context::<Store>();
    let initial = store.withdraw_draft.read().clone();

    let mut banks = use_signal(Vec::<kovapay_client::Bank>::new);
    let mut bank_code = use_signal(|| initial.bank_code.clone());
    let mut bank_name = use_signal(|| initial.bank_name.clone());
    let mut manual_bank = use_signal(String::new);
    let mut account_number = use_signal(|| initial.account_number.clone());
    let mut account_name = use_signal(|| initial.account_name.clone());
    let mut amount = use_signal(|| initial.amount.clone());
    let mut step = use_signal(|| 0u8);
    let mut fee = use_signal(|| None::<kovapay_client::WithdrawalFee>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut resolving = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            if let Ok(list) = store.api.banks().await {
                if !list.is_empty() {
                    banks.set(list);
                }
            }
        });
    });

    let available = store.ledger_balance();
    let list = banks.read().clone();
    let has_banks = !list.is_empty();
    let chosen_code = bank_code.read().clone();
    let chosen_name = bank_name.read().clone();
    let account_text = account_name.read().clone();
    let account_no = account_number.read().clone();
    let amount_text = amount.read().clone();
    let stage = *step.read();
    let preview = fee.read().clone();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let checking = *resolving.read();

    let resolve = move |_| {
        if *resolving.peek() {
            return;
        }
        let number = account_number.read().trim().to_string();
        let mut code = bank_code.read().clone();
        if code.is_empty() {
            code = manual_bank.read().trim().to_string();
        }
        if !validation::account_number_valid(&number) {
            error.set(Some("Enter a valid 10-digit account number.".into()));
            return;
        }
        if code.is_empty() {
            error.set(Some("Choose your bank first.".into()));
            return;
        }
        error.set(None);
        resolving.set(true);
        spawn(async move {
            match store.api.resolve_bank(&number, &code).await {
                Ok(resolved) => {
                    resolving.set(false);
                    account_name.set(resolved.account_name.clone());
                    store.notify(ToastKind::Success, format!("Account: {}", resolved.account_name));
                }
                Err(error_value) => {
                    resolving.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let review = move |_| {
        if *busy.peek() {
            return;
        }
        let value = amount.read().trim().to_string();
        let name = account_name.read().trim().to_string();
        let number = account_number.read().trim().to_string();
        if validation::parse_amount(&value).is_none() {
            error.set(Some("Enter an amount greater than zero.".into()));
            return;
        }
        if name.is_empty() || !validation::account_number_valid(&number) {
            error.set(Some("Confirm the account before continuing.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match store.api.withdrawal_fee(&value).await {
                Ok(info) => {
                    busy.set(false);
                    if !info.sufficient {
                        error.set(Some(format!("Your ledger balance is {} — not enough for this withdrawal.", naira(&info.available))));
                        return;
                    }
                    fee.set(Some(info));
                    step.set(1);
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let confirm = move |_| {
        let mut code = bank_code.read().clone();
        if code.is_empty() {
            code = manual_bank.read().trim().to_string();
        }
        let draft = WithdrawDraft {
            amount: amount.read().trim().to_string(),
            bank_code: code,
            bank_name: bank_name.read().clone(),
            account_number: account_number.read().trim().to_string(),
            account_name: account_name.read().trim().to_string(),
            fee: fee.read().as_ref().map(|f| f.fee.clone()).unwrap_or_default(),
            total: fee.read().as_ref().map(|f| f.total.clone()).unwrap_or_default(),
        };
        store.withdraw_draft.set(draft.clone());
        store.request_action(PendingAction::Withdraw(draft));
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "Withdraw".to_string(), back: true }

            if stage == 0 {
                h2 { class: "h2", "Withdraw to your bank" }
                p { class: "small muted mt-8", "Available in your ledger: {naira(&available)}" }

                div { class: "section",
                    SectionHead { title: "Destination".to_string() }
                    if has_banks {
                        div { class: "field",
                            label { class: "field-label", "Bank" }
                            select {
                                class: "select",
                                onchange: move |e| {
                                    let code = e.value();
                                    let name = banks
                                        .read()
                                        .iter()
                                        .find(|b| b.code == code)
                                        .map(|b| b.name.clone())
                                        .unwrap_or_default();
                                    bank_code.set(code);
                                    bank_name.set(name);
                                    account_name.set(String::new());
                                },
                                option { value: "", selected: chosen_code.is_empty(), "Select your bank" }
                                for bank in list.iter() {
                                    option {
                                        value: "{bank.code}",
                                        selected: bank.code == chosen_code,
                                        "{bank.name}"
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "stack",
                            Notice {
                                tone: "warn".to_string(),
                                text: "The bank list isn't available right now. Enter your bank name and 3-digit bank code.".to_string(),
                            }
                            Field {
                                label: "Bank name".to_string(),
                                value: bank_name,
                                placeholder: "GTBank".to_string(),
                            }
                            Field {
                                label: "Bank code".to_string(),
                                value: manual_bank,
                                placeholder: "058".to_string(),
                                mono: true,
                            }
                        }
                    }

                    div { class: "stack mt-16",
                        Field {
                            label: "Account number".to_string(),
                            value: account_number,
                            placeholder: "0123456789".to_string(),
                            mono: true,
                            hint: Some("10-digit NUBAN account number".to_string()),
                        }
                        if account_text.is_empty() {
                            button {
                                class: "btn btn--secondary btn--sm",
                                r#type: "button",
                                disabled: checking,
                                onclick: resolve,
                                if checking { "Checking account…" } else { "Confirm account name" }
                            }
                        } else {
                            div { class: "notice",
                                span { style: "color:#006400;display:flex", Icon { name: "check", size: 16 } }
                                span { "{account_text}" }
                            }
                        }
                        Field {
                            label: "Amount (₦)".to_string(),
                            value: amount,
                            placeholder: "0.00".to_string(),
                        }
                    }
                }

                if !err.is_empty() {
                    div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
                }

                button {
                    class: "btn btn--primary mt-20",
                    r#type: "button",
                    disabled: loading,
                    onclick: review,
                    if loading { "Calculating fee…" } else { "Continue" }
                }
                p { class: "tiny muted center mt-12", "Payouts usually arrive within minutes." }
            } else {
                h2 { class: "h2", "Review withdrawal" }
                p { class: "small muted mt-8", "Confirm the destination and amount." }
                div { class: "card mt-20",
                    KeyValue { label: "Amount".to_string(), value: naira(&amount_text) }
                    if let Some(preview) = preview.clone() {
                        KeyValue { label: "Fee".to_string(), value: naira(&preview.fee) }
                        KeyValue { label: "Total debit".to_string(), value: naira(&preview.total) }
                    }
                    div { class: "divider" }
                    KeyValue { label: "Account".to_string(), value: if account_text.is_empty() { account_no.clone() } else { account_text.clone() } }
                    KeyValue { label: "Bank".to_string(), value: chosen_name.clone() }
                    KeyValue { label: "Number".to_string(), value: account_no.clone() }
                }

                if !err.is_empty() {
                    div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
                }

                div { class: "btn-row mt-20",
                    button { class: "btn btn--secondary", r#type: "button", onclick: move |_| step.set(0), "Back" }
                    button {
                        class: "btn btn--primary",
                        r#type: "button",
                        onclick: confirm,
                        Icon { name: "lock", size: 17 }
                        "Confirm with PIN"
                    }
                }
            }
        }
    }
}

#[component]
pub fn WithdrawSuccess() -> Element {
    let mut store = use_context::<Store>();
    let outcome = store.withdraw_result.read().clone();
    let reference = outcome
        .as_ref()
        .map(|o| o.withdrawal.reference.clone())
        .unwrap_or_default();
    let status = outcome
        .as_ref()
        .map(|o| o.withdrawal.status.clone())
        .unwrap_or_else(|| "processing".into());
    let total = outcome
        .as_ref()
        .map(|o| naira(&o.withdrawal.amount))
        .unwrap_or_default();
    let account = outcome
        .as_ref()
        .map(|o| format!("{} · {}", o.withdrawal.account_name, o.withdrawal.account_number))
        .unwrap_or_default();

    rsx! {
        div { class: "screen",
            div { class: "col gap-8 center", style: "margin-top:44px",
                div { class: "success-burst", Icon { name: "check", size: 34 } }
                h2 { class: "h2", "Withdrawal sent" }
                p { class: "small muted center", "Your bank will credit the account shortly." }
            }
            div { class: "card mt-24",
                KeyValue { label: "Amount".to_string(), value: total }
                KeyValue { label: "Account".to_string(), value: account }
                KeyValue { label: "Status".to_string(), value: status }
                if !reference.is_empty() {
                    KeyValue { label: "Reference".to_string(), value: reference }
                }
            }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                onclick: move |_| {
                    store.withdraw_result.set(None);
                    store.reset_to(Route::Home);
                    store.load_dashboard();
                },
                "Back to dashboard"
            }
        }
    }
}
