use app::models::{BankAccount, BankingBalanceSnapshot, BankingDevice, BankingSmsEvent, Category, House, Transaction, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const RECEIVED_AT: &str = "2026-12-17T09:00:00-05:00";

#[laravel::test]
async fn live_sms_and_history_import_share_one_event(app: Application) -> laravel::Result<()> {
    let (_, _, token) = linked_device(&app).await?;
    let id = "a2a13636-53ef-49d0-878f-c36cd4d9626b";
    ingest(&app, &token, event(id, json!({}))).await.assert_accepted();
    ingest(&app, &token, event(id, json!({"source":"android_sms_history"}))).await.assert_ok();
    assert_eq!(BankingSmsEvent::query().get().await?.len(), 1);
    Ok(())
}

#[laravel::test]
async fn preserves_sms_details_and_rejects_sensitive_content(app: Application) -> laravel::Result<()> {
    let (_, _, token) = linked_device(&app).await?;
    let id = "f2a13636-53ef-49d0-878f-c36cd4d9626b";
    let body = event(id, json!({"sms_detail":"Comercio Central", "operation_date":"2026-11-10", "external_reference":"ABC123"}));
    ingest(&app, &token, body.clone()).await.assert_accepted();
    ingest(&app, &token, body).await.assert_ok();
    let saved = BankingSmsEvent::query().first_or_fail().await?;
    assert_eq!(saved.sms_detail.as_deref(), Some("Comercio Central"));
    assert_eq!(saved.operation_date.as_deref(), Some("2026-11-10"));
    let invalid = event("e2a13636-53ef-49d0-878f-c36cd4d9626b", json!({"sms_detail":"Cuenta 1234567890123456"}));
    ingest(&app, &token, invalid).await.assert_unprocessable();
    Ok(())
}

async fn linked_device(app: &Application) -> laravel::Result<(User, House, String)> {
    let user = create!(User {
        name: "Propietario",
        email: "owner-banking@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let house = create!(House {
        name: "Casa Cuba",
        currency: "CUP"
    })
    .await?;
    let response = app
        .post("/api/banking/devices")
        .acting_as(&user)
        .json(json!({ "name": "Teléfono", "house_id": house.id }))
        .await;
    response.assert_ok();
    let token = response.json()["token"].as_str().unwrap_or_default().to_owned();
    assert!(!token.is_empty());
    Ok((user, house, token))
}

fn event(event_id: &str, overrides: Value) -> Value {
    let mut event = json!({
        "event_id": event_id,
        "provider": "PAGOxMOVIL",
        "source": "android_sms",
        "bank_code": "BANDEC",
        "card_last4": "4582",
        "currency": "CUP",
        "operation": "transfer_received",
        "amount": "5000.00",
        "available_balance": null,
        "external_reference": null,
        "occurred_at": null,
        "sms_received_at": RECEIVED_AT,
        "template_version": "demo-1"
    });
    for (key, value) in overrides.as_object().unwrap() {
        event[key] = value.clone();
    }
    event
}

async fn ingest(app: &Application, token: &str, body: Value) -> TestResponse {
    app.post("/api/banking/sms/events")
        .header("Authorization", format!("Bearer {token}"))
        .json(body)
        .await
}

#[laravel::test]
async fn mobile_plan_payment_stays_pending_review(app: Application) -> laravel::Result<()> {
    let (_owner, _house, token) = linked_device(&app).await?;
    let id = "12a13636-53ef-49d0-878f-c36cd4d9626b";
    ingest(&app, &token, event(id, json!({"operation": "mobile_plan_payment", "amount": "25.00", "template_version": "metropolitano-1"}))).await.assert_accepted();
    let events = BankingSmsEvent::query().get().await?;
    let saved = events.iter().find(|event| event.event_id.to_string() == id).expect("evento guardado");
    assert_eq!(saved.status, "pending_review");
    assert!(saved.transaction_id.is_none());
    Ok(())
}

#[laravel::test]
async fn fincimex_balance_can_be_linked_to_a_partially_identified_account(app: Application) -> laravel::Result<()> {
    let (owner, house, token) = linked_device(&app).await?;
    let body = event("52a13636-53ef-49d0-878f-c36cd4d9626b", json!({
        "provider": "FINCIMEX", "bank_code": "FINCIMEX", "operation": "balance_snapshot",
        "card_last4": null, "amount": null, "available_balance": "14.09", "currency": "USD", "template_version": "fincimex-1"
    }));
    ingest(&app, &token, body).await.assert_accepted();
    let event = BankingSmsEvent::query().first_or_fail().await?;
    app.post(format!("/api/banking/sms/events/{}/account", event.id))
        .acting_as(&owner)
        .json(json!({"name":"Mi Clásica", "card_first6":"123456", "card_last4":"7890"}))
        .await
        .assert_ok();
    let configured = BankingSmsEvent::find_or_fail(event.id).await?;
    assert_eq!(configured.card_first6.as_deref(), Some("123456"));
    assert_eq!(configured.card_last4.as_deref(), Some("7890"));
    let account = BankAccount::query().filter(BankAccount::house_id.eq(house.id)).first_or_fail().await?;
    assert_eq!(account.bank_code, "FINCIMEX");
    let snapshot = BankingBalanceSnapshot::query().first_or_fail().await?;
    assert_eq!(snapshot.card_first6.as_deref(), Some("123456"));
    assert_eq!(snapshot.card_last4.as_deref(), Some("7890"));
    Ok(())
}

#[laravel::test]
async fn unified_balance_creates_one_account_scoped_to_the_device_house(app: Application) -> laravel::Result<()> {
    let (_owner, house, token) = linked_device(&app).await?;
    let body = event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({
        "bank_code": "BANMET", "card_first6": "123456", "card_last4": "7890",
        "account_name": "Nomina", "operation": "balance_snapshot", "amount": null,
        "available_balance": "25.00", "template_version": "metropolitano-1"
    }));
    ingest(&app, &token, body.clone()).await.assert_accepted();
    ingest(&app, &token, body.clone()).await.assert_ok();
    let mut second = body;
    second["event_id"] = json!("42a13636-53ef-49d0-878f-c36cd4d9626b");
    ingest(&app, &token, second).await.assert_accepted();
    assert_eq!(BankAccount::query().filter(BankAccount::house_id.eq(house.id)).count().await?, 1);
    let account = BankAccount::query().filter(BankAccount::house_id.eq(house.id)).first_or_fail().await?;
    assert_eq!(account.card_first6, "123456");
    assert_eq!(account.card_last4, "7890");
    let stranger = create!(User { name: "Ajeno", email: "other-bank@example.com", password: "password", role: "usuario" }).await?;
    app.get(format!("/api/houses/{}/bank-accounts", house.id)).acting_as(&stranger).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn linking_requires_house_access_and_never_exposes_the_token_hash(app: Application) -> laravel::Result<()> {
    app.get("/api/banking/devices")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    let stranger = create!(User {
        name: "Ajeno",
        email: "stranger-banking@example.com",
        password: "password",
        role: "usuario"
    })
    .await?;
    let house = create!(House {
        name: "Casa Ajena",
        currency: "CUP"
    })
    .await?;
    app.post("/api/banking/devices")
        .acting_as(&stranger)
        .json(json!({ "name": "Teléfono", "house_id": house.id }))
        .await
        .assert_not_found();

    let (user, _house, token) = linked_device(&app).await?;
    let device = BankingDevice::first_where(BankingDevice::user_id.eq(user.id))
        .await?
        .or_abort(500)?;
    assert_ne!(device.token_hash, token);
    let list = app.get("/api/banking/devices").acting_as(&user).await;
    list.assert_ok();
    list.assert_json_fragment(json!({ "name": "Teléfono", "house_name": "Casa Cuba", "pending_events": 0 }));
    list.assert_json_missing_path("devices.0.token_hash");
    Ok(())
}

#[laravel::test]
async fn ingestion_requires_a_live_device_token(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    app.post("/api/banking/sms/events")
        .json(event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_unauthorized();
    app.post("/api/banking/sms/events")
        .header("Authorization", "Bearer token-invalido")
        .json(event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_unauthorized();
    ingest(
        &app,
        "token-falso",
        event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})),
    )
    .await
    .assert_unauthorized();

    app.post("/api/banking/sms/events")
        .header("Authorization", format!("Bearer {token}"))
        .json(event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_accepted()
        .assert_json(json!({ "status": "pending_review" }));
    let device = BankingDevice::first_where(BankingDevice::user_id.eq(_user.id))
        .await?
        .or_abort(500)?;
    assert!(device.is_active());
    assert!(device.last_seen_at.is_some());

    app.travel(91.days());
    app.post("/api/banking/sms/events")
        .header("Authorization", format!("Bearer {token}"))
        .json(event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn revoked_devices_stop_ingesting(app: Application) -> laravel::Result<()> {
    let (user, _house, token) = linked_device(&app).await?;
    let device = BankingDevice::first_where(BankingDevice::user_id.eq(user.id))
        .await?
        .or_abort(500)?;
    app.delete(format!("/api/banking/devices/{}", device.id))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post("/api/banking/sms/events")
        .header("Authorization", format!("Bearer {token}"))
        .json(event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_unauthorized();
    assert_eq!(BankingSmsEvent::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn valid_events_wait_for_review_and_never_book_themselves(app: Application) -> laravel::Result<()> {
    let (user, house, token) = linked_device(&app).await?;
    ingest(
        &app,
        &token,
        event(
            "32a13636-53ef-49d0-878f-c36cd4d9626b",
            json!({ "operation": "service_payment", "amount": "1500.50" }),
        ),
    )
    .await
    .assert_accepted()
    .assert_json(json!({ "status": "pending_review" }));

    assert_eq!(BankingSmsEvent::query().count().await?, 1);
    assert_eq!(Transaction::query().count().await?, 0);
    assert_eq!(BankingBalanceSnapshot::query().count().await?, 0);
    let device = BankingDevice::first_where(BankingDevice::house_id.eq(house.id))
        .await?
        .or_abort(500)?;
    assert!(device.last_seen_at.is_some());

    let list = app.get("/api/banking/sms/events").acting_as(&user).await;
    list.assert_ok();
    list.assert_json_fragment(json!({
        "event_id": "32a13636-53ef-49d0-878f-c36cd4d9626b",
        "status": "pending_review",
        "house_name": "Casa Cuba",
        "amount_cents": 150050
    }));
    Ok(())
}

#[laravel::test]
async fn repeated_events_are_idempotent_but_reused_ids_are_rejected(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    let body = event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({}));
    ingest(&app, &token, body.clone()).await.assert_accepted();
    ingest(&app, &token, body)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "duplicate" }));
    assert_eq!(BankingSmsEvent::query().count().await?, 1);

    ingest(
        &app,
        &token,
        event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({ "amount": "9999.00" })),
    )
    .await
    .assert_unprocessable();
    assert_eq!(BankingSmsEvent::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn similar_operations_are_flagged_for_review_without_merging(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    ingest(&app, &token, event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_accepted();
    ingest(&app, &token, event("42a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_accepted();
    assert_eq!(BankingSmsEvent::query().count().await?, 2);
    let events = BankingSmsEvent::query()
        .order_by(BankingSmsEvent::id.asc())
        .get()
        .await?;
    let first = &events[0];
    let second = &events[1];
    assert_eq!(first.review_note, None);
    assert_eq!(
        second.review_note.as_deref(),
        Some("Posible operación duplicada; revísala antes de confirmar.")
    );
    Ok(())
}

#[laravel::test]
async fn balance_snapshots_keep_the_most_recent_informed_balance(app: Application) -> laravel::Result<()> {
    let (user, _house, token) = linked_device(&app).await?;
    let snapshot = |id: &str, balance: &str, received: &str| {
        event(
            id,
            json!({
                "operation": "balance_snapshot",
                "amount": null,
                "available_balance": balance,
                "sms_received_at": received
            }),
        )
    };
    ingest(
        &app,
        &token,
        snapshot(
            "12a13636-53ef-49d0-878f-c36cd4d9626b",
            "28500.00",
            "2026-12-17T09:00:00-05:00",
        ),
    )
    .await
    .assert_accepted()
    .assert_json(json!({ "status": "accepted" }));
    ingest(
        &app,
        &token,
        snapshot(
            "13a13636-53ef-49d0-878f-c36cd4d9626b",
            "30000.00",
            "2026-12-17T10:00:00-05:00",
        ),
    )
    .await
    .assert_accepted();
    ingest(
        &app,
        &token,
        snapshot(
            "14a13636-53ef-49d0-878f-c36cd4d9626b",
            "10000.00",
            "2026-12-17T08:00:00-05:00",
        ),
    )
    .await
    .assert_accepted();

    assert_eq!(BankingBalanceSnapshot::query().count().await?, 3);
    assert_eq!(Transaction::query().count().await?, 0);
    let balances = app.get("/api/banking/sms/balances").acting_as(&user).await;
    balances.assert_ok();
    balances.assert_json(json!({ "balances": [ {
        "available_balance_cents": 3000000,
        "currency": "CUP",
        "card_last4": "4582",
        "label": "Ultimo saldo informado"
    } ] }));
    Ok(())
}

#[laravel::test]
async fn unknown_currencies_templates_operations_and_amounts_are_rejected(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    let id = "32a13636-53ef-49d0-878f-c36cd4d9626b";
    ingest(&app, &token, event(id, json!({ "currency": "XYZ" })))
        .await
        .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "template_version": "real-1" })))
        .await
        .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "operation": "otp_code" })))
        .await
        .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "provider": "OTROBANCO" })))
        .await
        .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "amount": "abc" })))
        .await
        .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "amount": "5000.005" })))
        .await
        .assert_unprocessable();
    ingest(
        &app,
        &token,
        event(id, json!({ "operation": "balance_snapshot", "amount": "10.00" })),
    )
    .await
    .assert_unprocessable();
    ingest(&app, &token, event(id, json!({ "card_last4": "45821" })))
        .await
        .assert_unprocessable();
    ingest(
        &app,
        &token,
        event(id, json!({ "sms_received_at": "2027-12-17T09:00:00-05:00" })),
    )
    .await
    .assert_unprocessable();
    assert_eq!(BankingSmsEvent::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn confirming_an_event_books_one_transaction_in_the_device_house(app: Application) -> laravel::Result<()> {
    let (user, house, token) = linked_device(&app).await?;
    let category = Category::query()
        .filter(Category::kind.eq("expense"))
        .first()
        .await?
        .or_abort(500)?;
    ingest(
        &app,
        &token,
        event(
            "32a13636-53ef-49d0-878f-c36cd4d9626b",
            json!({ "operation": "service_payment", "amount": "1500.00" }),
        ),
    )
    .await
    .assert_accepted();
    let event_row = BankingSmsEvent::query().first().await?.or_abort(500)?;

    app.post(format!("/api/banking/sms/events/{}/confirm", event_row.id))
        .acting_as(&user)
        .json(json!({
            "kind": "expense",
            "category": category.name,
            "occurred_on": "2026-12-17"
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "event": { "status": "accepted" },
            "transaction": { "kind": "expense", "amount_cents": 150000, "occurred_on": "2026-12-17", "house_id": house.id }
        }));

    assert_eq!(
        Transaction::query()
            .filter(Transaction::house_id.eq(house.id))
            .count()
            .await?,
        1
    );
    let transaction = Transaction::query().first().await?.or_abort(500)?;
    assert_eq!(transaction.description, "Pago de servicio o compra · BANDEC (CUP)");
    assert_eq!(transaction.user_id, user.id);
    let event_row = BankingSmsEvent::find_or_fail(event_row.id).await?;
    assert_eq!(event_row.status, "accepted");
    assert_eq!(event_row.transaction_id, Some(transaction.id));
    assert_eq!(event_row.reviewed_by, Some(user.id));

    app.post(format!("/api/banking/sms/events/{}/confirm", event_row.id))
        .acting_as(&user)
        .json(json!({ "kind": "expense", "category": "Servicios del hogar" }))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn dismissing_an_event_keeps_the_audit_trail(app: Application) -> laravel::Result<()> {
    let (user, _house, token) = linked_device(&app).await?;
    ingest(&app, &token, event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_accepted();
    let event_row = BankingSmsEvent::query().first().await?.or_abort(500)?;

    app.post(format!("/api/banking/sms/events/{}/dismiss", event_row.id))
        .acting_as(&user)
        .json(json!({ "note": "Operación ya registrada manualmente" }))
        .await
        .assert_ok();
    let event_row = BankingSmsEvent::find_or_fail(event_row.id).await?;
    assert_eq!(event_row.status, "rejected");
    assert_eq!(
        event_row.review_note.as_deref(),
        Some("Operación ya registrada manualmente")
    );
    assert_eq!(event_row.reviewed_by, Some(user.id));

    app.post(format!("/api/banking/sms/events/{}/confirm", event_row.id))
        .acting_as(&user)
        .json(json!({ "kind": "income", "category": "Servicios del hogar" }))
        .await
        .assert_unprocessable();
    assert_eq!(Transaction::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn devices_events_and_balances_stay_scoped_to_the_owner(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    ingest(&app, &token, event("32a13636-53ef-49d0-878f-c36cd4d9626b", json!({})))
        .await
        .assert_accepted();
    let event_row = BankingSmsEvent::query().first().await?.or_abort(500)?;

    let stranger = create!(User {
        name: "Ajeno",
        email: "stranger2-banking@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    app.get("/api/banking/devices")
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_json(json!({ "devices": [] }));
    app.get("/api/banking/sms/events")
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_json(json!({ "events": [] }));
    app.get("/api/banking/sms/balances")
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_json(json!({ "balances": [] }));
    app.post(format!("/api/banking/sms/events/{}/confirm", event_row.id))
        .acting_as(&stranger)
        .json(json!({ "kind": "income", "category": "Servicios del hogar" }))
        .await
        .assert_not_found();
    app.delete(format!("/api/banking/devices/{}", event_row.device_id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    assert_eq!(Transaction::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn ingestion_is_rate_limited_per_device(app: Application) -> laravel::Result<()> {
    let (_user, _house, token) = linked_device(&app).await?;
    // El token bucket permite 60 por minuto y repone capacidad con el tiempo;
    // se envía hasta agotarlo y se verifica que el límite se hace cumplir.
    let mut accepted = 0;
    for index in 0..200 {
        let response = ingest(
            &app,
            &token,
            event(&format!("00000000-0000-4000-8000-{index:012x}"), json!({})),
        )
        .await;
        if response.json().get("event_id").is_none() {
            break;
        }
        accepted += 1;
    }
    assert!(accepted >= 60, "el límite debe permitir al menos la ráfaga inicial");
    assert!(accepted < 200, "la ingestión debe alcanzar el límite");
    Ok(())
}
