use app::models::{House, HouseMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn member_and_house() -> laravel::Result<(User, House)> {
    let member = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    create!(HouseMembership {
        house_id: house.id,
        user_id: member.id
    })
    .await?;
    Ok((member, house))
}

#[laravel::test]
async fn existing_debt_has_no_income_and_each_payment_creates_one_expense(app: Application) -> laravel::Result<()> {
    let (member, house) = member_and_house().await?;
    let url = format!("/api/houses/{}/debts", house.id);
    let created = app
        .post(&url)
        .acting_as(&member)
        .json(json!({
            "creditor": "Clínica", "amount_cents": 10001, "occurred_on": "2024-02-29"
        }))
        .await;
    created.assert_ok().assert_json(json!({"transaction": null}));
    let id = created.json()["debt"]["id"].as_u64().unwrap();
    let item = format!("{url}/{id}");
    let payments = format!("{item}/payments");
    app.assert_database_count("transactions", 0).await;

    app.put(&item)
        .acting_as(&member)
        .json(json!({"creditor": "Clínica Norte", "due_on": "2024-04-01", "notes": "Consulta"}))
        .await
        .assert_ok();
    app.put(&item)
        .acting_as(&member)
        .json(json!({"creditor": "Nombre inválido", "due_on": "2024-02-28"}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["due_on"]);
    app.post(&payments)
        .acting_as(&member)
        .json(json!({"amount_cents": 7500, "paid_on": "2024-03-15", "notes": "Primer pago"}))
        .await
        .assert_ok()
        .assert_json(json!({"transaction": {
            "debt_id": id, "house_id": house.id, "user_id": member.id, "kind": "expense",
            "category": "Finanzas y obligaciones", "element_key": "debt_payment",
            "amount_cents": 7500, "occurred_on": "2024-03-15"
        }}));

    for (field, amount, date) in [
        ("amount_cents", 0, "2024-03-16"),
        ("amount_cents", 2502, "2024-03-16"),
        ("paid_on", 1, "2024-02-28"),
        ("paid_on", 1, "2024-02-30"),
        ("paid_on", 1, "9999-12-31"),
    ] {
        app.post(&payments)
            .acting_as(&member)
            .json(json!({"amount_cents": amount, "paid_on": date}))
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.get(&url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("debts", 1)
        .assert_json_count_at("debts.0.payments", 1)
        .assert_json(json!({"debts": [{
            "id": id, "transaction_id": null, "creditor": "Clínica Norte", "currency": "EUR",
            "amount_cents": 10001, "paid_cents": 7500, "remaining_cents": 2501,
            "due_on": "2024-04-01", "notes": "Consulta",
            "payments": [{"amount_cents": 7500, "paid_on": "2024-03-15", "notes": "Primer pago"}]
        }]}));
    app.assert_database_count("transactions", 1).await;

    let final_payment = json!({"amount_cents": 2501, "paid_on": "2024-04-02"});
    app.post(&payments)
        .acting_as(&member)
        .json(final_payment.clone())
        .await
        .assert_ok();
    app.post(&payments)
        .acting_as(&member)
        .json(final_payment)
        .await
        .assert_unprocessable();
    app.get(&url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("debts.0.payments", 2)
        .assert_json_fragment(json!({"paid_cents": 10001, "remaining_cents": 0}));
    app.assert_database_count("transactions", 2).await;
    Ok(())
}

#[laravel::test]
async fn linked_income_and_expense_are_protected_until_tracking_is_removed(app: Application) -> laravel::Result<()> {
    let (member, house) = member_and_house().await?;
    let url = format!("/api/houses/{}/debts", house.id);
    let transactions = format!("/api/houses/{}/transactions", house.id);
    let created = app
        .post(&url)
        .acting_as(&member)
        .json(json!({
            "kind": "income", "description": "Préstamo recibido", "category_key": "other_income",
            "element_key": "loan_received", "creditor": "Ana", "amount_cents": 4000,
            "occurred_on": "2025-06-01", "due_on": null, "notes": null
        }))
        .await;
    created.assert_ok();
    let id = created.json()["debt"]["id"].as_u64().unwrap();
    let income = created.json()["transaction"]["id"].as_u64().unwrap();
    created.assert_json(json!({
        "debt": {"transaction_id": income},
        "transaction": {
            "kind": "income", "debt_id": id, "amount_cents": 4000, "description": "Préstamo recibido",
            "category": "Otros ingresos", "element_key": "loan_received"
        }
    }));
    let item = format!("{url}/{id}");
    let paid = app
        .post(format!("{item}/payments"))
        .acting_as(&member)
        .json(json!({"amount_cents": 101, "paid_on": "2025-06-01"}))
        .await;
    paid.assert_ok();
    let expense = paid.json()["transaction"]["id"].as_u64().unwrap();
    let history = app.get(&transactions).acting_as(&member).await;
    history.assert_ok().assert_json_count_at("transactions", 2);
    for movement in [income, expense] {
        history.assert_json_fragment(json!({"id": movement, "debt_id": id}));
        let path = format!("{transactions}/{movement}");
        app.put(&path)
            .acting_as(&member)
            .json(json!({
                "kind": "expense", "description": "Cambio", "category_key": "utilities",
                "element_key": "water", "amount_cents": 5, "occurred_on": "2025-06-02"
            }))
            .await
            .assert_unprocessable();
        app.delete(&path)
            .acting_as(&member)
            .header("Accept", "application/json")
            .await
            .assert_unprocessable();
    }

    app.delete(&item).acting_as(&member).await.assert_ok();
    app.get(&url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("debts", 0);
    app.assert_database_count("debt_payments", 0).await;
    let retained = app.get(&transactions).acting_as(&member).await;
    retained
        .assert_ok()
        .assert_json_count_at("transactions", 2)
        .assert_json_missing(json!({"debt_id": id}))
        .assert_json_fragment(json!({"id": income, "kind": "income", "amount_cents": 4000}))
        .assert_json_fragment(json!({"id": expense, "kind": "expense", "amount_cents": 101}));
    Ok(())
}

#[laravel::test]
async fn invalid_debts_leave_no_movements_or_balances(app: Application) -> laravel::Result<()> {
    let (member, house) = member_and_house().await?;
    let url = format!("/api/houses/{}/debts", house.id);
    for (field, value) in [
        ("creditor", json!(" ")),
        ("amount_cents", json!(0)),
        ("amount_cents", json!(100_000_000_001_i64)),
        ("occurred_on", json!("2025-02-29")),
        ("occurred_on", json!("9999-12-31")),
        ("due_on", json!("2025-02-30")),
        ("due_on", json!("2025-01-31")),
        ("kind", json!("expense")),
        ("element_key", json!("electricity")),
    ] {
        let mut input = json!({
            "creditor": "Ana", "amount_cents": 1000, "occurred_on": "2025-02-01",
            "kind": "income", "description": "Préstamo", "category_key": "other_income",
            "element_key": "loan_received"
        });
        input[field] = value;
        app.post(&url)
            .acting_as(&member)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.assert_database_count("transactions", 0).await;
    app.assert_database_count("debts", 0).await;
    Ok(())
}

#[laravel::test]
async fn debts_and_payments_require_authentication_and_the_correct_house(app: Application) -> laravel::Result<()> {
    let (member, own) = member_and_house().await?;
    let (owner, other) = member_and_house().await?;
    let own_url = format!("/api/houses/{}/debts", own.id);
    let other_url = format!("/api/houses/{}/debts", other.id);
    let input = json!({"creditor": "Ana", "amount_cents": 5000, "occurred_on": "2025-06-01"});
    let created = app.post(&other_url).acting_as(&owner).json(input.clone()).await;
    created.assert_ok();
    let id = created.json()["debt"]["id"].as_u64().unwrap();
    let item = format!("{other_url}/{id}");
    let update = json!({"creditor": "Cambio"});
    let payment = json!({"paid_on": "2025-06-01", "amount_cents": 1});
    app.get(&other_url)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post(&other_url).json(input).await.assert_unauthorized();
    app.put(&item).json(update.clone()).await.assert_unauthorized();
    app.delete(&item)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post(format!("{item}/payments"))
        .json(payment.clone())
        .await
        .assert_unauthorized();

    app.get(&other_url).acting_as(&member).await.assert_not_found();
    app.post(&other_url)
        .acting_as(&member)
        .json(json!({}))
        .await
        .assert_not_found();
    app.get(&own_url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("debts", 0);
    for path in [item, format!("{own_url}/{id}")] {
        app.put(&path)
            .acting_as(&member)
            .json(update.clone())
            .await
            .assert_not_found();
        app.post(format!("{path}/payments"))
            .acting_as(&member)
            .json(payment.clone())
            .await
            .assert_not_found();
        app.delete(&path).acting_as(&member).await.assert_not_found();
    }
    app.get(&other_url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"id": id, "creditor": "Ana", "remaining_cents": 5000}));
    app.assert_database_count("transactions", 0).await;
    Ok(())
}
