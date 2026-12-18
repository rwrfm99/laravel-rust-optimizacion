use crate::http::handlers::{catalog, currency_settings, houses};
use crate::models::{BankAccount, BankingBalanceSnapshot, BankingDevice, BankingSmsEvent, Category, House, Transaction, User};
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
    if name.is_empty() { invalid!(name => "Indica un nombre para la cuenta."); }
    if !first6.bytes().all(|digit| digit.is_ascii_digit()) { invalid!(card_first6 => "Indica exactamente seis dígitos."); }
    if !last4.bytes().all(|digit| digit.is_ascii_digit()) { invalid!(card_last4 => "Indica exactamente cuatro dígitos."); }

    db::transaction(async |_| {
        let event_id = event.id;
        let mut event = db::query!("SELECT * FROM banking_sms_events WHERE id = {event_id} FOR UPDATE")
            .select_one_as::<BankingSmsEvent>()
            .await?
            .or_abort(404)?;
        if event.bank_code != "FINCIMEX" || event.operation != "balance_snapshot"
            || event.card_first6.is_some() || event.card_last4.is_some()
        {
            invalid!(event => "Este saldo FINCIMEX ya tiene una cuenta configurada.");
        }
        let account = match BankAccount::first_where(
            BankAccount::house_id.eq(house.id)
                & BankAccount::bank_code.eq("FINCIMEX")
                & BankAccount::card_first6.eq(first6)
                & BankAccount::card_last4.eq(last4),
        ).await? {
            Some(account) => account,
            None => create!(BankAccount {
                house_id: house.id,
                name: name,
                bank_code: "FINCIMEX",
                card_first6: first6,
                card_last4: last4,
            }).await?,
        };
        update!(event {
            card_first6: Some(first6),
            card_last4: Some(last4)
        }).await?;
        let snapshots = BankingBalanceSnapshot::query()
            .filter(BankingBalanceSnapshot::event_id.eq(Some(event.id)))
            .get()
            .await?;
        for mut snapshot in snapshots {
            update!(snapshot {
                card_first6: Some(first6),
                card_last4: Some(last4)
            }).await?;
        }
        Ok(Json(json!({ "account": json!(account), "event": json!(event) })))
    }).await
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
    let category = resolve_category(&form).await?;
    let description = form
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_description(&event));
    let occurred_on = form
        .occurred_on
        .clone()
        .unwrap_or_else(|| event.operation_date.clone().unwrap_or_else(|| event.occurred_at.unwrap_or(event.sms_received_at).format("%Y-%m-%d")));
    validate_occurred_on(&occurred_on)?;
    db::transaction(async |_| {
        let event_id = event.id;
        let mut event = db::query!("SELECT * FROM banking_sms_events WHERE id = {event_id} FOR UPDATE")
            .select_one_as::<BankingSmsEvent>()
            .await?
            .or_abort(404)?;
        if event.status != "pending_review" {
            invalid!(event => "Este evento ya fue revisado.");
        }
        let house = currency_settings::lock_house(house.id).await?;
        let quote = currency_settings::quote(&house, &event.currency, amount_cents, &occurred_on, true).await?;
        let transaction = create!(Transaction {
            house_id: house.id,
            user_id: auth.id,
            kind: &form.kind,
            description: &description,
            category: &category,
            element_key: form.element_key.as_deref(),
            amount_cents: quote.base_amount,
            original_currency: Some(quote.original_currency.as_str()),
            original_amount_cents: Some(quote.original_amount),
            exchange_rate_scaled: Some(quote.rate),
            exchange_rate_on: Some(quote.rate_on.as_str()),
            occurred_on: &occurred_on
        })
        .await?;
        currency_settings::save_equivalents(&transaction, &quote).await?;
        update!(event {
            status: "accepted",
            transaction_id: Some(transaction.id),
            reviewed_by: Some(auth.id),
            reviewed_at: laravel::now()
        })
        .await?;
        Ok(Json(json!({
            "event": json!(event),
            "transaction": currency_settings::movement_json(&transaction, &house).await?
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

async fn authorized_device(auth: &User, event: &BankingSmsEvent) -> laravel::Result<BankingDevice> {
    let device = BankingDevice::find_or_fail(event.device_id).await?;
    if device.user_id != auth.id {
        return Err(laravel::abort(404));
    }
    Ok(device)
}

async fn resolve_category(form: &ConfirmBankingEvent) -> laravel::Result<String> {
    match (form.category_key.as_deref(), form.element_key.as_deref()) {
        (Some(category_key), Some(element_key)) => {
            let Some((category, _)) = catalog::resolve(&form.kind, category_key, element_key).await? else {
                invalid!(element_key => "El elemento no pertenece a la categoria y tipo seleccionados.");
            };
            Ok(category.name)
        }
        (None, None) => {
            let Some(category) = form.category.as_deref().filter(|value| !value.trim().is_empty()) else {
                invalid!(category => "Selecciona una categoria.");
            };
            if !Category::query()
                .filter(Category::kind.eq(&form.kind) & Category::name.eq(category))
                .exists()
                .await?
            {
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
