use crate::http::handlers::{catalog, currency_settings, houses};
use crate::models::{
    BankAccount, BankingBalanceSnapshot, BankingDevice, BankingSmsEvent, Debt, DebtPayment, Financing,
    FinancingPayment, House, Loan, LoanPayment, Transaction, User,
};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmBankingEvent {
    #[validate(required, one_of("income", "expense"))]
    kind: String,
    #[validate(max_length(80))]
    category: Option<String>,
    #[validate(max_length(80))]
    category_key: Option<String>,
    #[validate(max_length(80))]
    element_key: Option<String>,
    #[validate(max_length(150))]
    description: Option<String>,
    #[validate(min_length(10), max_length(10))]
    occurred_on: Option<String>,
    #[validate(max_length(20))]
    payment_type: Option<String>,
    payment_target_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DismissBankingEvent {
    #[validate(max_length(300))]
    note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfigureFincimexAccount {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, min_length(6), max_length(6))]
    card_first6: String,
    #[validate(required, min_length(4), max_length(4))]
    card_last4: String,
}

pub async fn configure_fincimex_account(
    auth: Authenticated<User>,
    event: BankingSmsEvent,
    Valid(form): Valid<ConfigureFincimexAccount>,
) -> laravel::Result<Json<Value>> {
    let device = authorized_device(&auth, &event).await?;
    let house = House::find_or_fail(device.house_id).await?;
    houses::authorize(&auth, &house).await?;
    if event.bank_code != "FINCIMEX"
        || event.operation != "balance_snapshot"
        || event.available_balance_cents.is_none()
        || event.card_first6.is_some()
        || event.card_last4.is_some()
    {
        invalid!(event => "Este saldo FINCIMEX ya tiene una cuenta o no admite configuración.");
    }
    let name = form.name.trim();
    let first6 = form.card_first6.trim();
    let last4 = form.card_last4.trim();
    if name.is_empty() {
        invalid!(name => "Indica un nombre para la cuenta.");
    }
    if !first6.bytes().all(|digit| digit.is_ascii_digit()) {
        invalid!(card_first6 => "Indica exactamente seis dígitos.");
    }
    if !last4.bytes().all(|digit| digit.is_ascii_digit()) {
        invalid!(card_last4 => "Indica exactamente cuatro dígitos.");
    }

    db::transaction(async |_| {
        let event_id = event.id;
        let mut event = db::query!("SELECT * FROM banking_sms_events WHERE id = {event_id} FOR UPDATE")
            .select_one_as::<BankingSmsEvent>()
            .await?
            .or_abort(404)?;
        if event.bank_code != "FINCIMEX"
            || event.operation != "balance_snapshot"
            || event.card_first6.is_some()
            || event.card_last4.is_some()
        {
            invalid!(event => "Este saldo FINCIMEX ya tiene una cuenta configurada.");
        }
        let account = match BankAccount::first_where(
            BankAccount::owner_user_id.eq(auth.id)
                & BankAccount::house_id.eq(house.id)
                & BankAccount::bank_code.eq("FINCIMEX")
                & BankAccount::card_first6.eq(first6)
                & BankAccount::card_last4.eq(last4),
        )
        .await?
        {
            Some(account) => account,
            None => {
                create!(BankAccount {
                    owner_user_id: auth.id,
                    house_id: house.id,
                    name: name,
                    bank_code: "FINCIMEX",
                    card_first6: first6,
                    card_last4: last4,
                })
                .await?
            }
        };
        update!(event {
            card_first6: Some(first6),
            card_last4: Some(last4)
        })
        .await?;
        let snapshots = BankingBalanceSnapshot::query()
            .filter(BankingBalanceSnapshot::event_id.eq(Some(event.id)))
            .get()
            .await?;
        for mut snapshot in snapshots {
            update!(snapshot {
                card_first6: Some(first6),
                card_last4: Some(last4)
            })
            .await?;
        }
        Ok(Json(json!({ "account": json!(account), "event": json!(event) })))
    })
    .await
}

pub async fn confirm(
    auth: Authenticated<User>,
    event: BankingSmsEvent,
    Valid(form): Valid<ConfirmBankingEvent>,
) -> laravel::Result<Json<Value>> {
    let device = authorized_device(&auth, &event).await?;
    let house = House::find_or_fail(device.house_id).await?;
    houses::authorize(&auth, &house).await?;
    if event.status != "pending_review" {
        invalid!(event => "Este evento ya fue revisado.");
    }
    let Some(amount_cents) = event.amount_cents.filter(|amount| *amount > 0) else {
        invalid!(event => "El evento no tiene un importe valido para confirmar.");
    };
    let target = match (form.payment_type.as_deref(), form.payment_target_id) {
        (None, None) => None,
        (Some(target @ ("loan" | "debt" | "financing")), Some(id)) => Some((target, id)),
        _ => invalid!(payment_target_id => "Selecciona un destino de pago válido."),
    };
    let category = if target.is_none() {
        Some(resolve_category(&form, auth.id).await?)
    } else {
        None
    };
    let description = form
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_description(&event));
    let occurred_on = form.occurred_on.clone().unwrap_or_else(|| {
        event
            .operation_date
            .clone()
            .unwrap_or_else(|| event.occurred_at.unwrap_or(event.sms_received_at).format("%Y-%m-%d"))
    });
    validate_occurred_on(&occurred_on)?;
    if let Some((target_type, _)) = target {
        validate_payment_kind(&form.kind, target_type)?;
        validate_payment_date(&occurred_on)?;
    }
    db::transaction(async |_| {
        let event_id = event.id;
        let mut event = db::query!("SELECT * FROM banking_sms_events WHERE id = {event_id} FOR UPDATE")
            .select_one_as::<BankingSmsEvent>()
            .await?
            .or_abort(404)?;
        if event.status != "pending_review" {
            invalid!(event => "Este evento ya fue revisado.");
        }
        let (house, transaction, payment) = if let Some((target_type, target_id)) = target {
            let (house, transaction, payment) =
                register_bank_payment(auth.id, house.id, target_type, target_id, &event, &occurred_on).await?;
            (house, transaction, Some(payment))
        } else {
            let house = currency_settings::lock_house(house.id).await?;
            let quote = currency_settings::quote(&house, &event.currency, amount_cents, &occurred_on, true).await?;
            let transaction = create!(Transaction {
                house_id: house.id,
                user_id: auth.id,
                kind: &form.kind,
                description: &description,
                category: category.as_deref().unwrap_or_default(),
                element_key: form.element_key.as_deref(),
                amount_cents: quote.base_amount,
                original_currency: Some(quote.original_currency.as_str()),
                original_amount_cents: Some(quote.original_amount),
                exchange_rate_scaled: Some(quote.rate),
                exchange_rate_on: Some(quote.rate_on.as_str()),
                occurred_on: &occurred_on,
            })
            .await?;
            currency_settings::save_equivalents(&transaction, &quote).await?;
            (house, transaction, None)
        };
        let mut movement = currency_settings::movement_json(&transaction, &house).await?;
        if let Some((target_type, target_id)) = target {
            match target_type {
                "loan" => movement["loan_id"] = json!(target_id),
                "debt" => movement["debt_id"] = json!(target_id),
                "financing" => movement["financing_id"] = json!(target_id),
                _ => unreachable!(),
            }
        }
        update!(event {
            status: "accepted",
            transaction_id: Some(transaction.id),
            reviewed_by: Some(auth.id),
            reviewed_at: laravel::now()
        })
        .await?;
        Ok(Json(json!({
            "event": json!(event),
            "transaction": movement,
            "payment": payment,
            "payment_type": target.map(|(target_type, _)| target_type)
        })))
    })
    .await
}

pub async fn dismiss(
    auth: Authenticated<User>,
    event: BankingSmsEvent,
    Valid(form): Valid<DismissBankingEvent>,
) -> laravel::Result<Json<Value>> {
    let device = authorized_device(&auth, &event).await?;
    let house = House::find_or_fail(device.house_id).await?;
    houses::authorize(&auth, &house).await?;
    if event.status != "pending_review" {
        invalid!(event => "Este evento ya fue revisado.");
    }
    db::transaction(async |_| {
        let event_id = event.id;
        let mut event = db::query!("SELECT * FROM banking_sms_events WHERE id = {event_id} FOR UPDATE")
            .select_one_as::<BankingSmsEvent>()
            .await?
            .or_abort(404)?;
        if event.status != "pending_review" {
            invalid!(event => "Este evento ya fue revisado.");
        }
        update!(event {
            status: "rejected",
            reviewed_by: Some(auth.id),
            reviewed_at: laravel::now(),
            review_note: form.note.as_deref().map(str::trim).filter(|value| !value.is_empty())
        })
        .await?;
        Ok(Json(json!({ "event": json!(event) })))
    })
    .await
}

async fn register_bank_payment(
    user_id: u64,
    house_id: u64,
    target_type: &str,
    target_id: u64,
    event: &BankingSmsEvent,
    paid_on: &str,
) -> laravel::Result<(House, Transaction, Value)> {
    match target_type {
        "loan" => {
            let loan = db::query!("SELECT * FROM loans WHERE house_id = {house_id} AND id = {target_id} FOR UPDATE")
                .select_one_as::<Loan>()
                .await?
                .or_abort(404)?;
            let house = currency_settings::lock_house(house_id).await?;
            if loan.currency != house.currency {
                invalid!(payment_target_id => "La moneda del préstamo no coincide con la moneda base de la casa.");
            }
            if paid_on < loan.occurred_on.as_str() {
                invalid!(occurred_on => "El abono no puede ser anterior al préstamo.");
            }
            let quote = currency_settings::quote(
                &house,
                &event.currency,
                event.amount_cents.unwrap_or_default(),
                paid_on,
                true,
            )
            .await?;
            let paid: Option<i64> = LoanPayment::query()
                .filter(LoanPayment::loan_id.eq(loan.id))
                .sum(LoanPayment::amount_cents)
                .await?;
            if quote.base_amount > (loan.amount_cents - paid.unwrap_or(0)).max(0) {
                invalid!(payment_target_id => "El importe del SMS supera el saldo pendiente del préstamo.");
            }
            let Some((category, element)) = catalog::resolve("income", "other_income", "refund", user_id).await? else {
                invalid!(element_key => "Falta el elemento de ingreso requerido para registrar el abono del préstamo.");
            };
            let description = format!("Cobro préstamo — {}", loan.borrower);
            let transaction = create!(Transaction {
                house_id,
                user_id,
                kind: "income",
                description: &description,
                category: &category.name,
                element_key: Some(element.key.as_str()),
                amount_cents: quote.base_amount,
                original_currency: Some(quote.original_currency.as_str()),
                original_amount_cents: Some(quote.original_amount),
                exchange_rate_scaled: Some(quote.rate),
                exchange_rate_on: Some(quote.rate_on.as_str()),
                occurred_on: paid_on,
            })
            .await?;
            currency_settings::save_equivalents(&transaction, &quote).await?;
            let payment = create!(LoanPayment {
                loan_id: loan.id,
                amount_cents: quote.base_amount,
                paid_on,
                notes: None::<&str>,
                transaction_id: transaction.id,
            })
            .await?;
            Ok((house, transaction, json!(payment)))
        }
        "debt" => {
            let debt = db::query!("SELECT * FROM debts WHERE house_id = {house_id} AND id = {target_id} FOR UPDATE")
                .select_one_as::<Debt>()
                .await?
                .or_abort(404)?;
            let house = currency_settings::lock_house(house_id).await?;
            if debt.currency != house.currency {
                invalid!(payment_target_id => "La moneda de la deuda no coincide con la moneda base de la casa.");
            }
            if paid_on < debt.occurred_on.as_str() {
                invalid!(occurred_on => "El abono no puede ser anterior al inicio de la deuda.");
            }
            let quote = currency_settings::quote(
                &house,
                &event.currency,
                event.amount_cents.unwrap_or_default(),
                paid_on,
                true,
            )
            .await?;
            let paid: Option<i64> = DebtPayment::query()
                .filter(DebtPayment::debt_id.eq(debt.id))
                .sum(DebtPayment::amount_cents)
                .await?;
            if quote.base_amount > (debt.amount_cents - paid.unwrap_or(0)).max(0) {
                invalid!(payment_target_id => "El importe del SMS supera el saldo pendiente de la deuda.");
            }
            let Some((category, element)) = catalog::resolve("expense", "financial_expense", "debt_payment", user_id).await?
            else {
                invalid!(element_key => "Falta el elemento Pago de deudas en el catálogo de gastos.");
            };
            let description = format!("Pago de deuda — {}", debt.creditor);
            let transaction = create!(Transaction {
                house_id,
                user_id,
                kind: "expense",
                description: &description,
                category: &category.name,
                element_key: Some(element.key.as_str()),
                amount_cents: quote.base_amount,
                original_currency: Some(quote.original_currency.as_str()),
                original_amount_cents: Some(quote.original_amount),
                exchange_rate_scaled: Some(quote.rate),
                exchange_rate_on: Some(quote.rate_on.as_str()),
                occurred_on: paid_on,
            })
            .await?;
            currency_settings::save_equivalents(&transaction, &quote).await?;
            let payment = create!(DebtPayment {
                debt_id: debt.id,
                transaction_id: transaction.id,
                amount_cents: quote.base_amount,
                paid_on,
                notes: None::<&str>,
            })
            .await?;
            Ok((house, transaction, json!(payment)))
        }
        "financing" => {
            let financing =
                db::query!("SELECT * FROM financings WHERE house_id = {house_id} AND id = {target_id} FOR UPDATE")
                    .select_one_as::<Financing>()
                    .await?
                    .or_abort(404)?;
            let house = currency_settings::lock_house(house_id).await?;
            if financing.currency != house.currency {
                invalid!(payment_target_id => "La moneda del financiamiento no coincide con la moneda base de la casa.");
            }
            if paid_on < financing.occurred_on.as_str() {
                invalid!(occurred_on => "El pago no puede ser anterior al inicio del financiamiento.");
            }
            let quote = currency_settings::quote(
                &house,
                &event.currency,
                event.amount_cents.unwrap_or_default(),
                paid_on,
                true,
            )
            .await?;
            let paid: Option<i64> = FinancingPayment::query()
                .filter(FinancingPayment::financing_id.eq(financing.id))
                .sum(FinancingPayment::amount_cents)
                .await?;
            if quote.base_amount > (financing.amount_cents - paid.unwrap_or(0)).max(0) {
                invalid!(payment_target_id => "El importe del SMS supera el saldo pendiente del financiamiento.");
            }
            let Some((category, element)) =
                catalog::resolve("expense", &financing.category_key, &financing.element_key, user_id).await?
            else {
                invalid!(element_key => "La categoría o elemento del financiamiento ya no está disponible.");
            };
            let description = format!("Cuota de financiación — {}", financing.description);
            let transaction = create!(Transaction {
                house_id,
                user_id,
                kind: "expense",
                description: &description,
                category: &category.name,
                element_key: Some(element.key.as_str()),
                amount_cents: quote.base_amount,
                original_currency: Some(quote.original_currency.as_str()),
                original_amount_cents: Some(quote.original_amount),
                exchange_rate_scaled: Some(quote.rate),
                exchange_rate_on: Some(quote.rate_on.as_str()),
                occurred_on: paid_on,
            })
            .await?;
            currency_settings::save_equivalents(&transaction, &quote).await?;
            let payment = create!(FinancingPayment {
                financing_id: financing.id,
                transaction_id: transaction.id,
                amount_cents: quote.base_amount,
                paid_on,
                notes: None::<&str>,
            })
            .await?;
            Ok((house, transaction, json!(payment)))
        }
        _ => invalid!(payment_type => "Selecciona un destino de pago válido."),
    }
}

fn validate_payment_kind(kind: &str, target_type: &str) -> laravel::Result<()> {
    let expected = if target_type == "loan" { "income" } else { "expense" };
    if kind != expected {
        invalid!(kind => "El tipo de movimiento no coincide con el módulo de pago seleccionado.");
    }
    Ok(())
}

fn validate_payment_date(value: &str) -> laravel::Result<()> {
    let today = laravel::now().format("%Y-%m-%d");
    if value > today.as_str() {
        invalid!(occurred_on => "La fecha del pago no puede ser futura.");
    }
    Ok(())
}

async fn authorized_device(auth: &User, event: &BankingSmsEvent) -> laravel::Result<BankingDevice> {
    let device = BankingDevice::find_or_fail(event.device_id).await?;
    if device.user_id != auth.id {
        return Err(laravel::abort(404));
    }
    Ok(device)
}

async fn resolve_category(form: &ConfirmBankingEvent, owner_user_id: u64) -> laravel::Result<String> {
    match (form.category_key.as_deref(), form.element_key.as_deref()) {
        (Some(category_key), Some(element_key)) => {
            let Some((category, _)) = catalog::resolve(&form.kind, category_key, element_key, owner_user_id).await? else {
                invalid!(element_key => "El elemento no pertenece a la categoria y tipo seleccionados.");
            };
            Ok(category.name)
        }
        (None, None) => {
            let Some(category) = form.category.as_deref().filter(|value| !value.trim().is_empty()) else {
                invalid!(category => "Selecciona una categoria.");
            };
            if !catalog::category_exists(owner_user_id, &form.kind, category).await? {
                invalid!(category => "Selecciona una categoria del nomenclador.");
            }
            Ok(category.to_string())
        }
        _ => invalid!(element_key => "Selecciona una categoria y un elemento."),
    }
}

fn default_description(event: &BankingSmsEvent) -> String {
    let label = match event.operation.as_str() {
        "transfer_received" => "Transferencia recibida",
        "transfer_sent" => "Transferencia enviada",
        "service_payment" => "Pago de servicio o compra",
        "mobile_plan_payment" => "Compra de plan móvil",
        "atm_withdrawal" => "Extraccion de efectivo",
        "refund" => "Devolucion o reverso",
        _ => "Operacion bancaria",
    };
    format!("{label} · {} ({})", event.bank_code, event.currency)
}

pub(super) fn validate_occurred_on(value: &str) -> laravel::Result<()> {
    let d = value.as_bytes();
    if d.len() != 10
        || d[4] != b'-'
        || d[7] != b'-'
        || !d
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        invalid!(occurred_on => "Usa una fecha con formato AAAA-MM-DD.");
    }
    let year: u32 = value[0..4].parse().unwrap_or(0);
    let month: usize = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        0,
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if year == 0 || month == 0 || month > 12 || day == 0 || day > days[month] {
        invalid!(occurred_on => "Introduce una fecha valida.");
    }
    Ok(())
}
