use app::models::{House, HouseMembership, LoanPayment, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn member_and_house() -> laravel::Result<(User, House)> {
    let member = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "USD"
    })
    .await?;
    create!(HouseMembership {
        house_id: house.id,
        user_id: member.id
    })
    .await?;
    Ok((member, house))
}

async fn create_parent(app: &Application, user: &User, house: &House, resource: &str) -> (u64, u64) {
    let (name, input) = match resource {
        "debts" => (
            "debt",
            json!({
                "creditor": "Ana", "kind": "income", "description": "Préstamo recibido",
                "category_key": "other_income", "element_key": "loan_received",
                "amount_cents": 10000, "occurred_on": "2025-01-15"
            }),
        ),
        "loans" => (
            "loan",
            json!({
                "borrower": "Luis", "kind": "expense", "description": "Préstamo realizado",
                "category_key": "other_expense", "element_key": "other_expense_item",
                "amount_cents": 10000, "occurred_on": "2025-01-15"
            }),
        ),
        _ => unreachable!(),
    };
    let response = app
        .post(format!("/api/houses/{}/{resource}", house.id))
        .acting_as(user)
        .json(input)
        .await;
    response.assert_ok();
    let data = response.json();
    (
        data[name]["id"].as_u64().unwrap(),
        data["transaction"]["id"].as_u64().unwrap(),
    )
}

async fn pay(app: &Application, user: &User, url: &str, cents: i64) -> (u64, u64) {
    let response = app
        .post(url)
        .acting_as(user)
        .json(json!({"amount_cents": cents, "paid_on": "2025-01-31"}))
        .await;
    response.assert_ok();
    let data = response.json();
    (
        data["payment"]["id"].as_u64().unwrap(),
        data["transaction"]["id"].as_u64().unwrap(),
    )
}

#[laravel::test]
async fn debt_payment_changes_update_the_linked_expense(app: Application) -> laravel::Result<()> {
    check_payment_changes(&app, "debts", "debt_id", "expense").await
}

#[laravel::test]
async fn loan_payment_changes_update_the_linked_income(app: Application) -> laravel::Result<()> {
    check_payment_changes(&app, "loans", "loan_id", "income").await
}

async fn check_payment_changes(app: &Application, resource: &str, link: &str, kind: &str) -> laravel::Result<()> {
    let (author, house) = member_and_house().await?;
    let editor = User::factory().create().await?;
    create!(HouseMembership {
        house_id: house.id,
        user_id: editor.id
    })
    .await?;
    let (id, original) = create_parent(app, &author, &house, resource).await;
    let list = format!("/api/houses/{}/{resource}", house.id);
    let payments = format!("{list}/{id}/payments");
    let (first, first_movement) = pay(app, &author, &payments, 2500).await;
    let (second, movement) = pay(app, &author, &payments, 7500).await;
    let item = format!("{payments}/{second}");
    let transactions = format!("/api/houses/{}/transactions", house.id);
    let movement_url = format!("{transactions}/{movement}");

    app.get(&list)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"id": id, "remaining_cents": 0}));
    for (field, amount, date) in [
        ("amount_cents", 7501, "2025-02-01"),
        ("amount_cents", 0, "2025-02-01"),
        ("paid_on", 5000, "2025-01-14"),
        ("paid_on", 5000, "2025-02-29"),
        ("paid_on", 5000, "9999-01-01"),
    ] {
        app.put(&item)
            .acting_as(&editor)
            .json(json!({"amount_cents": amount, "paid_on": date}))
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.put(&movement_url)
        .acting_as(&editor)
        .json(json!({
            "kind": "income", "description": "Cambio", "category_key": "employment", "element_key": "salary",
            "amount_cents": 1, "occurred_on": "2025-02-01"
        }))
        .await
        .assert_unprocessable();
    app.delete(&movement_url)
        .acting_as(&editor)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable();
    app.assert_database_has(
        "transactions",
        json!({"id": movement, "amount_cents": 7500, "occurred_on": "2025-01-31"}),
    )
    .await;

    let expected = json!({
        "id": movement, (link): id, "house_id": house.id, "user_id": author.id,
        "kind": kind, "amount_cents": 5001, "occurred_on": "2025-02-01"
    });
    let correction = json!({"amount_cents": 5001, "paid_on": "2025-02-01", "notes": "Corregido"});
    app.put(&item)
        .acting_as(&editor)
        .json(correction.clone())
        .await
        .assert_ok()
        .assert_json(json!({"transaction": expected, "payment": correction}));
    app.get(&transactions)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_count_at("transactions", 3)
        .assert_json_fragment(expected);
    app.get(&list)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"id": id, "paid_cents": 7501, "remaining_cents": 2499}))
        .assert_json_fragment(json!({
            "id": second, "transaction_id": movement, "amount_cents": 5001,
            "paid_on": "2025-02-01", "notes": "Corregido"
        }));

    app.delete(&item)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_json(json!({"deleted": true, "transaction_id": movement}));
    app.delete(&item).acting_as(&editor).await.assert_not_found();
    app.get(&list)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_count_at(&format!("{resource}.0.payments"), 1)
        .assert_json_fragment(json!({"id": id, "paid_cents": 2500, "remaining_cents": 7500}))
        .assert_json_fragment(json!({"id": first, "transaction_id": first_movement}));
    app.assert_database_missing("transactions", json!({"id": movement}))
        .await;
    app.assert_database_has("transactions", json!({"id": original, "amount_cents": 10000}))
        .await;
    app.assert_database_has("transactions", json!({"id": first_movement, "amount_cents": 2500}))
        .await;
    Ok(())
}

#[laravel::test]
async fn payment_changes_require_access_and_the_correct_parent(app: Application) -> laravel::Result<()> {
    let (owner, house) = member_and_house().await?;
    let (outsider, other_house) = member_and_house().await?;
    for resource in ["debts", "loans"] {
        let (parent, _) = create_parent(&app, &owner, &house, resource).await;
        let (other, _) = create_parent(&app, &owner, &house, resource).await;
        let collection = format!("/api/houses/{}/{resource}", house.id);
        let url = format!("{collection}/{parent}/payments");
        let (payment, movement) = pay(&app, &owner, &url, 4000).await;
        let path = format!("{url}/{payment}");
        let update = json!({"amount_cents": 8000, "paid_on": "2025-02-15"});
        app.put(&path).json(update.clone()).await.assert_unauthorized();
        app.delete(&path)
            .header("Accept", "application/json")
            .await
            .assert_unauthorized();
        for (user, target) in [
            (&outsider, path),
            (
                &outsider,
                format!("/api/houses/{}/{resource}/{parent}/payments/{payment}", other_house.id),
            ),
            (&owner, format!("{collection}/{other}/payments/{payment}")),
        ] {
            app.put(&target)
                .acting_as(user)
                .json(update.clone())
                .await
                .assert_not_found();
            app.delete(&target).acting_as(user).await.assert_not_found();
        }
        app.get(&collection)
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_json_fragment(json!({"id": parent, "remaining_cents": 6000}));
        app.assert_database_has("transactions", json!({"id": movement, "amount_cents": 4000}))
            .await;
    }
    Ok(())
}

#[laravel::test]
async fn historical_loan_payments_without_a_link_only_change_the_balance(app: Application) -> laravel::Result<()> {
    let (member, house) = member_and_house().await?;
    let (loan, original) = create_parent(&app, &member, &house, "loans").await;
    let legacy = create!(LoanPayment {
        loan_id: loan,
        amount_cents: 1000,
        paid_on: "2025-02-01"
    })
    .await?;
    let list = format!("/api/houses/{}/loans", house.id);
    let path = format!("{list}/{loan}/payments/{}", legacy.id);
    app.put(&path)
        .acting_as(&member)
        .json(json!({"paid_on": "2025-02-02", "amount_cents": 1250}))
        .await
        .assert_ok()
        .assert_json(json!({"transaction": null}));
    app.get(&list)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"id": loan, "remaining_cents": 8750}));
    app.assert_database_count("transactions", 1).await;
    app.delete(&path)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json(json!({"deleted": true, "transaction_id": null}));
    app.get(&list)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"id": loan, "remaining_cents": 10000}));
    app.assert_database_count("transactions", 1).await;
    app.assert_database_has("transactions", json!({"id": original, "amount_cents": 10000}))
        .await;
    Ok(())
}
