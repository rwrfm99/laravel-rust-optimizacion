use app::models::{House, HouseMembership, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn house_currency_follows_configured_country_or_manual_fallback(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin de casas",
        email: "houses-currency@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"España", "country_code":"ES", "currency":"USD"}))
        .await
        .assert_ok()
        .assert_json(json!({"house":{"country_code":"ES", "currency":"EUR"}}));
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"Cuba", "country_code":"CU", "currency":"USD"}))
        .await
        .assert_ok()
        .assert_json(json!({"house":{"country_code":"CU", "currency":"CUP"}}));
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"Reino Unido", "country_code":"GB", "currency":"GBP"}))
        .await
        .assert_ok()
        .assert_json(json!({"house":{"country_code":"GB", "currency":"GBP"}}));
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"Incompatible", "country_code":"GB", "currency":"12!"}))
        .await
        .assert_unprocessable();
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"Manual", "currency":"MXN"}))
        .await
        .assert_ok()
        .assert_json(json!({"house":{"country_code":null,"currency":"MXN"}}));
    app.post("/api/houses")
        .acting_as(&admin)
        .json(json!({"name":"Exótica", "currency":"XYZ"}))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn house_access_is_enforced_on_reads_and_writes(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "admin-finance@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let user = User::factory().create().await?;
    let allowed = create!(House {
        name: "Casa A",
        currency: "USD"
    })
    .await?;
    let other = create!(House {
        name: "Casa B",
        currency: "USD"
    })
    .await?;
    create!(HouseMembership {
        house_id: allowed.id,
        user_id: user.id
    })
    .await?;

    app.get("/api/houses")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/houses")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"name": "Casa A"}))
        .assert_json_missing(json!({"name": "Casa B"}));
    app.get(format!("/api/houses/{}/transactions", other.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    let input = json!({"kind": "expense", "description": "Compra", "category": "Servicios del hogar", "amount_cents": 1250, "occurred_on": "2026-12-15"});
    app.post(format!("/api/houses/{}/transactions", other.id))
        .acting_as(&user)
        .json(input.clone())
        .await
        .assert_not_found();
    app.post(format!("/api/houses/{}/transactions", allowed.id))
        .acting_as(&user)
        .json(input)
        .await
        .assert_ok();
    app.get(format!("/api/houses/{}/transactions", allowed.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"description": "Compra", "amount_cents": 1250}));
    assert_eq!(
        Transaction::query()
            .filter(Transaction::house_id.eq(allowed.id))
            .count()
            .await?,
        1
    );
    app.get(format!("/api/houses/{}/transactions", other.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.post("/api/houses")
        .acting_as(&user)
        .json(json!({"name": "Nueva", "currency": "USD"}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn assignments_and_transaction_validation_are_enforced(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "admin-members@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let user = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "USD"
    })
    .await?;
    let memberships = format!("/api/houses/{}/memberships", house.id);
    app.post(&memberships)
        .acting_as(&user)
        .json(json!({"user_id": user.id}))
        .await
        .assert_forbidden();
    app.post(&memberships)
        .acting_as(&admin)
        .json(json!({"user_id": user.id}))
        .await
        .assert_ok();
    app.post(&memberships)
        .acting_as(&admin)
        .json(json!({"user_id": user.id}))
        .await
        .assert_unprocessable();
    let movements = format!("/api/houses/{}/transactions", house.id);
    app.post(&movements).acting_as(&user).json(json!({"kind": "expense", "description": "Prueba", "category": "Servicios del hogar", "amount_cents": -1, "occurred_on": "2026-12-15"})).await.assert_unprocessable();
    app.post(&movements).acting_as(&user).json(json!({"kind": "expense", "description": "Prueba", "category": "Servicios del hogar", "amount_cents": 100, "occurred_on": "2026-02-30"})).await.assert_unprocessable();
    let budgets = format!("/api/houses/{}/budgets", house.id);
    app.post(&budgets)
        .acting_as(&user)
        .json(json!({"category": "Servicios del hogar", "month": "2026-12", "amount_cents": 10000}))
        .await
        .assert_ok();
    app.post(&budgets)
        .acting_as(&user)
        .json(json!({"category": "Servicios del hogar", "month": "2026-12", "amount_cents": 12000}))
        .await
        .assert_ok();
    app.get(&budgets)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("budgets", 1)
        .assert_json_fragment(json!({"amount_cents": 12000}));
    let membership = HouseMembership::query()
        .filter(HouseMembership::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    app.delete(format!("{memberships}/{}", membership.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get(&movements).acting_as(&user).await.assert_not_found();
    app.get(&budgets).acting_as(&user).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn inaccessible_houses_are_hidden_before_input_validation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let allowed = create!(House {
        name: "Casa asignada",
        currency: "USD"
    })
    .await?;
    let other = create!(House {
        name: "Casa ajena",
        currency: "USD"
    })
    .await?;
    create!(HouseMembership {
        house_id: allowed.id,
        user_id: user.id
    })
    .await?;

    for resource in ["transactions", "budgets"] {
        let allowed_url = format!("/api/houses/{}/{resource}", allowed.id);
        let other_url = format!("/api/houses/{}/{resource}", other.id);
        let nonexistent_url = format!("/api/houses/999999999/{resource}");
        app.post(&allowed_url)
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_unprocessable();
        app.post(&other_url)
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_not_found();
        app.post(&nonexistent_url)
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_not_found();
        app.post(&other_url)
            .header("Accept", "application/json")
            .json(json!({}))
            .await
            .assert_unauthorized();
    }
    Ok(())
}

#[laravel::test]
async fn members_can_correct_and_delete_a_saved_transaction(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let editor = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "USD"
    })
    .await?;
    for user in [&author, &editor] {
        create!(HouseMembership {
            house_id: house.id,
            user_id: user.id
        })
        .await?;
    }
    let url = format!("/api/houses/{}/transactions", house.id);
    app.post(&url)
        .acting_as(&author)
        .json(json!({
            "kind": "income", "category_key": "employment", "element_key": "salary",
            "description": "Salario", "amount_cents": 9000, "occurred_on": "2026-12-15"
        }))
        .await
        .assert_ok();
    let transaction = Transaction::query()
        .filter(Transaction::house_id.eq(house.id))
        .first_or_fail()
        .await?;
    let item = format!("{url}/{}", transaction.id);
    let corrected = json!({
        "kind": "expense", "category_key": "utilities", "element_key": "electricity",
        "description": "Factura de diciembre", "amount_cents": 1251, "occurred_on": "2027-01-02"
    });

    for (field, value) in [
        ("amount_cents", json!(0)),
        ("occurred_on", json!("2026-02-30")),
        ("element_key", json!("salary")),
        ("description", json!("")),
    ] {
        let mut invalid = corrected.clone();
        invalid[field] = value;
        app.put(&item)
            .acting_as(&editor)
            .json(invalid)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    assert_eq!(Transaction::find_or_fail(transaction.id).await?.description, "Salario");

    app.put(&item)
        .acting_as(&editor)
        .json(corrected)
        .await
        .assert_ok()
        .assert_json(json!({"transaction": {"id": transaction.id, "description": "Factura de diciembre"}}));
    app.get(&url)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_count_at("transactions", 1)
        .assert_json_fragment(json!({
            "id": transaction.id, "user_id": author.id, "house_id": house.id,
            "kind": "expense", "category": "Servicios del hogar", "element_key": "electricity",
            "description": "Factura de diciembre", "amount_cents": 1251, "occurred_on": "2027-01-02"
        }));
    app.delete(&item)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_json(json!({"deleted": true}));
    app.assert_model_missing(&transaction).await;
    Ok(())
}

#[laravel::test]
async fn transaction_changes_require_access_and_a_matching_house(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let own = create!(House {
        name: "Casa propia",
        currency: "USD"
    })
    .await?;
    let other = create!(House {
        name: "Casa ajena",
        currency: "USD"
    })
    .await?;
    create!(HouseMembership {
        house_id: own.id,
        user_id: member.id
    })
    .await?;
    let transaction = create!(Transaction {
        house_id: other.id,
        user_id: member.id,
        kind: "expense",
        category: "Servicios del hogar",
        description: "Factura original",
        amount_cents: 1250,
        occurred_on: "2026-12-15"
    })
    .await?;
    let update = json!({
        "kind": "expense", "category_key": "utilities", "element_key": "electricity",
        "description": "Cambio", "amount_cents": 1251, "occurred_on": "2026-12-16"
    });
    let actual = format!("/api/houses/{}/transactions/{}", other.id, transaction.id);
    let mismatched = format!("/api/houses/{}/transactions/{}", own.id, transaction.id);

    app.put(&actual).json(update.clone()).await.assert_unauthorized();
    app.delete(&actual)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    for url in [&actual, &mismatched] {
        app.put(url)
            .acting_as(&member)
            .json(update.clone())
            .await
            .assert_not_found();
        app.delete(url).acting_as(&member).await.assert_not_found();
    }
    assert_eq!(
        Transaction::find_or_fail(transaction.id).await?.description,
        "Factura original"
    );
    Ok(())
}
