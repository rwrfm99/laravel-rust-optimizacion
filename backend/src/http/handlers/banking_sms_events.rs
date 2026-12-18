use crate::http::handlers::currency_settings;
use crate::models::{BankingBalanceSnapshot, BankingDevice, BankingSmsEvent, House, HouseMembership, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Only recognized SMS from the allow-listed providers are ever ingested.
pub const PROVIDERS: [&str; 2] = ["PAGOXMOVIL", "FINCIMEX"];

/// Operations the API accepts. New operations require real anonymized samples
/// and a template version validated against them.
pub const OPERATIONS: [&str; 7] = [
    "balance_snapshot",
    "transfer_received",
    "transfer_sent",
    "service_payment",
    "mobile_plan_payment",
    "atm_withdrawal",
    "refund",
];

/// Template versions accepted at ingestion. Add a version only after validating
/// real bank samples; ingestion never turns a template into automatic bookings.
pub const TEMPLATE_VERSIONS: [&str; 3] = ["demo-1", "metropolitano-1", "fincimex-1"];

#[laravel::input]
#[validate(anyone)]
pub struct IngestBankingEvent {
    #[validate(required)]
    event_id: Uuid,
    #[validate(required, max_length(30))]
    provider: String,
    #[validate(required, one_of("android_sms", "android_sms_history"))]
    source: String,
    #[validate(required, max_length(20))]
    bank_code: String,
    #[validate(max_length(4))]
    card_last4: Option<String>,
    #[validate(max_length(6))]
    card_first6: Option<String>,
    #[validate(max_length(100))]
    account_name: Option<String>,
    #[validate(required, max_length(3))]
    currency: String,
    #[validate(required, max_length(30))]
    operation: String,
    amount: Option<String>,
    available_balance: Option<String>,
    #[validate(max_length(100))]
    external_reference: Option<String>,
    #[validate(max_length(160))]
    sms_detail: Option<String>,
    #[validate(max_length(10))]
    operation_date: Option<String>,
    occurred_at: Option<Timestamp>,
    #[validate(required)]
    sms_received_at: Timestamp,
    #[validate(required, max_length(20))]
    template_version: String,
}

pub async fn store(form: ValidRequest<IngestBankingEvent>) -> laravel::Result<Response> {
    let Some(token) = form.request().bearer_token() else {
        return Err(laravel::abort(401));
    };
    let Some(mut device) = BankingDevice::for_token(token).await? else {
        return Err(laravel::abort(401));
    };
    let owner = User::find_or_fail(device.user_id).await?;
    if owner.role != "admin" && !HouseMembership::query().filter(HouseMembership::house_id.eq(device.house_id) & HouseMembership::user_id.eq(owner.id)).exists().await? {
        return Err(laravel::abort(403));
    }

    let provider = form.provider.trim().to_ascii_uppercase();
    if !PROVIDERS.contains(&provider.as_str()) {
        invalid!(provider => "Proveedor no admitido.");
    }
    let bank_code = form.bank_code.trim().to_ascii_uppercase();
    if bank_code.is_empty()
        || !bank_code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        invalid!(bank_code => "Codigo de banco no valido.");
    }
    let card_last4 = form
        .card_last4
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(last4) = card_last4
        && (last4.len() != 4 || !last4.bytes().all(|b| b.is_ascii_digit()))
    {
        invalid!(card_last4 => "Indica solo los ultimos cuatro digitos de la tarjeta.");
    }
    let card_first6 = form.card_first6.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let account_name = form.account_name.as_deref().map(str::trim).filter(|value| !value.is_empty());
    if account_name.is_some_and(|name| !name.chars().all(|c| c.is_alphabetic() || c.is_whitespace() || matches!(c, '.' | '-' | '_'))) {
        invalid!(account_name => "Nombre de cuenta no válido.");
    }
    if account_name.is_some() != card_first6.is_some() {
        invalid!(account_name => "La consulta debe incluir nombre y número parcial de cuenta.");
    }
    if card_first6.is_some_and(|v| v.len() != 6 || !v.bytes().all(|b| b.is_ascii_digit())) {
        invalid!(card_first6 => "Indica exactamente seis dígitos.");
    }
    if card_first6.is_some() && (card_last4.is_none() || form.available_balance.is_none() || form.operation != "balance_snapshot" || form.template_version != "metropolitano-1" || bank_code != "BANMET") {
        invalid!(card_first6 => "La identidad solo se admite en consultas de saldo reconocidas.");
    }
    let currency = form.currency.trim().to_ascii_uppercase();
    if currency.len() != 3
        || !currency.bytes().all(|b| b.is_ascii_uppercase())
        || !currency_settings::currency_registered(&currency).await?
    {
        invalid!(currency => "La moneda del mensaje no esta registrada en Nomencladores.");
    }
    if !OPERATIONS.contains(&form.operation.as_str()) {
        invalid!(operation => "Operacion no admitida.");
    }
    if !TEMPLATE_VERSIONS.contains(&form.template_version.as_str()) {
        invalid!(template_version => "Version de plantilla no reconocida.");
    }
    if form.sms_received_at > laravel::now().timestamp().plus(5.minutes()) {
        invalid!(sms_received_at => "La fecha de recepcion del SMS no puede estar en el futuro.");
    }

    let amount_cents = match (form.operation == "balance_snapshot", form.amount.as_deref()) {
        (true, Some(_)) => invalid!(amount => "Una consulta de saldo no lleva importe."),
        (true, None) => None,
        (false, None) => invalid!(amount => "El evento debe indicar un importe."),
        (false, Some(value)) => match parse_decimal_cents(value, false) {
            Some(cents) => Some(cents),
            None => invalid!(amount => "Introduce un importe valido, por ejemplo 5000.00."),
        },
    };
    let available_balance_cents = match form.available_balance.as_deref() {
        Some(value) => match parse_decimal_cents(value, true) {
            Some(cents) => Some(cents),
            None => invalid!(available_balance => "El saldo informado no es valido."),
        },
        None => None,
    };
    let external_reference = form
        .external_reference
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let sms_detail = form.sms_detail.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if let Some(detail) = sms_detail {
        let uppercase = detail.to_uppercase();
        if detail.chars().any(|c| c.is_control()) || detail.split(|c: char| !c.is_ascii_digit()).any(|part| part.len() >= 8)
            || ["CONTRASEÑA", "CONTRASENA", "CLAVE", "TOKEN", "OTP", "PIN", "CVV"].iter().any(|word| uppercase.contains(word)) {
            invalid!(sms_detail => "Detalle de operación no válido.");
        }
    }
    let operation_date = form.operation_date.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if let Some(date) = operation_date { super::banking_event_reviews::validate_occurred_on(date)?; }

    // The hash covers every ingested field, so the same event id with different
    // content is rejected instead of silently replacing the stored event.
    let mut payload = json!({
        "event_id": form.event_id.to_string(),
        "provider": &provider,
        "source": form.source,
        "bank_code": bank_code,
        "card_last4": card_last4,
        "currency": currency,
        "operation": form.operation,
        "amount_cents": amount_cents,
        "available_balance_cents": available_balance_cents,
        "external_reference": external_reference,
        "occurred_at": form.occurred_at.map(|value| value.to_string()),
        "sms_received_at": form.sms_received_at.to_string(),
        "template_version": form.template_version,
    });
    if card_first6.is_some() || account_name.is_some() {
        payload["card_first6"] = json!(card_first6);
        payload["account_name"] = json!(account_name);
    }
    if sms_detail.is_some() { payload["sms_detail"] = json!(sms_detail); }
    if operation_date.is_some() { payload["operation_date"] = json!(operation_date); }
    let payload_hash = hex::encode(Sha256::digest(payload.to_string()));

    if let Some(existing) = BankingSmsEvent::first_where(
        BankingSmsEvent::device_id.eq(device.id) & BankingSmsEvent::event_id.eq(form.event_id),
    )
    .await?
    {
        // A live broadcast and a later history import can represent the same SMS.
        // Keep their source for provenance while accepting either ingestion order.
        let other_source = if form.source == "android_sms" { "android_sms_history" } else { "android_sms" };
        payload["source"] = json!(other_source);
        let alternate_hash = hex::encode(Sha256::digest(payload.to_string()));
        if existing.payload_hash == payload_hash || existing.payload_hash == alternate_hash {
            return Ok(Json(json!({ "event_id": existing.event_id, "status": "duplicate" })).into_response());
        }
        invalid!(event_id => "El identificador de evento ya fue usado con contenido diferente.");
    }

    let status = if form.operation == "balance_snapshot" {
        "accepted"
    } else {
        "pending_review"
    };
    // Two real operations can share amount, currency, and bank, so matches are
    // only review candidates: the event is never merged or auto-dismissed.
    let review_note = if amount_cents.is_some() {
        let from = form.sms_received_at.minus(48.hours());
        let to = form.sms_received_at.plus(48.hours());
        let similar = BankingSmsEvent::query()
            .filter(BankingSmsEvent::device_id.eq(device.id))
            .filter(BankingSmsEvent::operation.eq(&form.operation))
            .filter(BankingSmsEvent::currency.eq(&currency))
            .filter(BankingSmsEvent::bank_code.eq(&bank_code))
            .filter(BankingSmsEvent::amount_cents.eq(amount_cents.unwrap()))
            .filter(BankingSmsEvent::sms_received_at.ge(from))
            .filter(BankingSmsEvent::sms_received_at.le(to))
            .filter(BankingSmsEvent::status.eq("pending_review"))
            .exists()
            .await?;
        if similar {
            Some("Posible operación duplicada; revísala antes de confirmar.".to_string())
        } else {
            None
        }
    } else {
        None
    };
    db::transaction(async |_| {
        if let (Some(first6), Some(last4), Some(name)) = (card_first6, card_last4, account_name) {
            use laravel::db::values;
            db::table("bank_accounts").insert_or_ignore([values! {
                owner_user_id: device.user_id,
                house_id: device.house_id,
                name: name,
                bank_code: &bank_code,
                card_first6: first6,
                card_last4: last4,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            }]).await?;
        }
        let event = create!(BankingSmsEvent {
            device_id: device.id,
            event_id: form.event_id,
            provider: &provider,
            source: &form.source,
            bank_code: &bank_code,
            card_first6: card_first6,
            card_last4: card_last4,
            currency: &currency,
            operation: &form.operation,
            amount_cents: amount_cents,
            available_balance_cents: available_balance_cents,
            external_reference: external_reference,
            sms_detail: sms_detail,
            operation_date: operation_date,
            occurred_at: form.occurred_at,
            sms_received_at: form.sms_received_at,
            template_version: &form.template_version,
            status: status,
            payload_hash: &payload_hash,
            review_note: review_note.as_deref(),
            transaction_id: Option::<u64>::None,
            reviewed_by: Option::<u64>::None,
            reviewed_at: Option::<Timestamp>::None,
        })
        .await?;
        if let Some(balance) = available_balance_cents {
            create!(BankingBalanceSnapshot {
                device_id: device.id,
                event_id: Some(event.id),
                bank_code: &bank_code,
                card_first6: card_first6,
                card_last4: card_last4,
                currency: &currency,
                available_balance_cents: balance,
                occurred_at: form.occurred_at,
                sms_received_at: form.sms_received_at,
            })
            .await?;
        }
        update!(device {
            last_seen_at: laravel::now()
        })
        .await?;
        Ok(Json(json!({ "event_id": event.event_id, "status": status })).with_status(StatusCode::ACCEPTED))
    })
    .await
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let devices = BankingDevice::query()
        .filter(BankingDevice::user_id.eq(auth.id))
        .get()
        .await?;
    let mut items = Vec::new();
    for device in devices {
        if auth.role != "admin" && !HouseMembership::query().filter(HouseMembership::house_id.eq(device.house_id) & HouseMembership::user_id.eq(auth.id)).exists().await? { continue; }
        let house = House::find_or_fail(device.house_id).await?;
        let events = BankingSmsEvent::query()
            .filter(BankingSmsEvent::device_id.eq(device.id))
            .order_by(BankingSmsEvent::sms_received_at.desc())
            .order_by(BankingSmsEvent::id.desc())
            .limit(200)
            .get()
            .await?;
        for event in events {
            let mut item = json!(event);
            item["house_name"] = json!(house.name);
            item["house_id"] = json!(house.id);
            item["device_name"] = json!(device.name);
            items.push(item);
        }
    }
    items.sort_by(|a, b| {
        b["sms_received_at"]
            .as_str()
            .unwrap_or_default()
            .cmp(a["sms_received_at"].as_str().unwrap_or_default())
            .then(
                b["id"]
                    .as_u64()
                    .unwrap_or_default()
                    .cmp(&a["id"].as_u64().unwrap_or_default()),
            )
    });
    items.truncate(200);
    Ok(Json(json!({ "events": items })))
}

/// Parses a decimal amount string ("5000.00") into integer cents without using
/// floating point. Rejects signs, exponents, thousands separators, and more
/// than two decimal places.
fn parse_decimal_cents(value: &str, allow_zero: bool) -> Option<i64> {
    let mut integer = String::new();
    let mut fraction = String::new();
    let mut seen_dot = false;
    for b in value.bytes() {
        match b {
            b'.' if !seen_dot => seen_dot = true,
            b'0'..=b'9' if seen_dot => fraction.push(b as char),
            b'0'..=b'9' => integer.push(b as char),
            _ => return None,
        }
    }
    if seen_dot && fraction.is_empty() {
        return None;
    }
    if fraction.len() > 2 || integer.len() > 12 {
        return None;
    }
    let cents: i64 = format!("{integer}{fraction:0<2}").parse().ok()?;
    if (cents == 0 && !allow_zero) || cents > 100_000_000_000 {
        return None;
    }
    Some(cents)
}
