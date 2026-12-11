//! Withdrawing naira from the ledger to a Nigerian bank account.

use dioxus::prelude::*;
use kovapay_client::format::naira;
use kovapay_client::validation;

use crate::components::{AppBar, Field, KeyValue, Notice, SectionHead};
use crate::icons::Icon;
use crate::platform;
use crate::store::{PendingAction, Route, Store, ToastKind, WithdrawDraft};

/// Resolves the account holder through the backend, which proxies
/// `POST /v1/banks/validate`. Kept as a free function so both the button and the
/// automatic 10-digit trigger can use it without cloning closures.
fn resolve_account(
    store: Store,
    mut account_name: Signal<String>,
    mut error: Signal<Option<String>>,
    mut resolving: Signal<bool>,
    number: String,
    code: String,
) {
    if *resolving.peek() {
        return;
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
            Ok(resolved) if !resolved.account_name.trim().is_empty() => {
                resolving.set(false);
                account_name.set(resolved.account_name.clone());
                store.notify(ToastKind::Success, format!("Account: {}", resolved.account_name));
            }
            Ok(_) => {
                resolving.set(false);
                account_name.set(String::new());
                error.set(Some("That account number could not be resolved. Check the number and the bank.".into()));
            }
            Err(error_value) => {
                resolving.set(false);
                account_name.set(String::new());
                error.set(Some(error_value.message()));
            }
        }
    });
}

#[component]
pub fn Withdraw() -> Element {
    let mut store = use_context::<Store>();
    let initial = store.withdraw_draft.read().clone();

    let mut banks = use_signal(Vec::<kovapay_client::Bank>::new);
    let mut bank_search = use_signal(String::new);
    let mut bank_open = use_signal(|| false);
    let mut last_checked = use_signal(String::new);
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
    let search = bank_search.read().clone();
    let filtered: Vec<kovapay_client::Bank> = if search.trim().is_empty() {
        list.clone()
    } else {
        let q = search.trim().to_ascii_lowercase();
        list.iter()
            .filter(|b| b.name.to_ascii_lowercase().contains(&q))
            .cloned()
            .collect()
    };
    let chosen_code = bank_code.read().clone();
    let chosen_name = bank_name.read().clone();
    let open = *bank_open.read();
    let account_text = account_name.read().clone();
    let account_no = account_number.read().clone();
    let amount_text = amount.read().clone();
    let stage = *step.read();
    let preview = fee.read().clone();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let checking = *resolving.read();

    let resolve = move |_| {
        let number = account_number.read().trim().to_string();
        let mut code = bank_code.read().clone();
        if code.is_empty() {
            code = manual_bank.read().trim().to_string();
        }
        resolve_account(store, account_name, error, resolving, number, code);
    };

    // Once a bank is chosen and the number is complete, resolve the holder name
    // automatically so the user does not have to press the button.
    use_effect(move || {
        let number = account_number.read().trim().to_string();
        let code = bank_code.read().clone();
        if !validation::account_number_valid(&number) || code.is_empty() {
            last_checked.set(String::new());
            return;
        }
        let key = format!("{code}:{number}");
        if *last_checked.peek() == key {
            return;
        }
        last_checked.set(key);
        resolve_account(store, account_name, error, resolving, number, code);
    });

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
                            span { class: "tiny muted", "Bank list · {list.len()} banks available" }
                            div { class: "bank-select",
                                button {
                                    class: "bank-select-trigger",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let next = !*bank_open.peek();
                                        bank_open.set(next);
                                        bank_search.set(String::new());
                                    },
                                    span { class: if chosen_name.is_empty() { "muted" } else { "" },
                                        if chosen_name.is_empty() { "Select your bank" } else { "{chosen_name}" }
                                    }
                                    Icon { name: "chevron_down", size: 18 }
                                }
                                if open {
                                    div { class: "bank-pop",
                                        input {
                                            class: "bank-search",
                                            r#type: "text",
                                            value: "{search}",
                                            placeholder: "Search bank name",
                                            autocomplete: "off",
                                            autocapitalize: "off",
                                            spellcheck: "false",
                                            oninput: move |e| bank_search.set(e.value()),
                                        }
                                        div { class: "bank-list",
                                            if filtered.is_empty() {
                                                p { class: "small muted", style: "padding:14px", "No bank matches that search." }
                                            }
                                            for bank in filtered.iter().cloned() {
                                                button {
                                                    class: if bank.code == chosen_code { "bank-item bank-item--active" } else { "bank-item" },
                                                    r#type: "button",
                                                    onclick: {
                                                        let code = bank.code.clone();
                                                        let name = bank.name.clone();
                                                        move |_| {
                                                            bank_code.set(code.clone());
                                                            bank_name.set(name.clone());
                                                            account_name.set(String::new());
                                                            last_checked.set(String::new());
                                                            bank_open.set(false);
                                                            bank_search.set(String::new());
                                                            platform::tap();
                                                        }
                                                    },
                                                    div { class: "col flex1",
                                                        span { class: "bank-item-name", "{bank.name}" }
                                                    }
                                                    if bank.code == chosen_code {
                                                        span { style: "color:#0A8C4E;display:flex", Icon { name: "check", size: 16 } }
                                                    }
                                                }
                                            }
                                        }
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
                        div { class: "field",
                            label { class: "field-label", "Account number" }
                            input {
                                class: "input input--mono",
                                r#type: "text",
                                inputmode: "numeric",
                                maxlength: "10",
                                autocomplete: "off",
                                value: "{account_no}",
                                placeholder: "0123456789",
                                oninput: move |e| {
                                    let digits: String = e.value().chars().filter(|c| c.is_ascii_digit()).take(10).collect();
                                    account_number.set(digits);
                                    account_name.set(String::new());
                                },
                            }
                            span { class: "field-hint", "10-digit NUBAN account number" }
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
