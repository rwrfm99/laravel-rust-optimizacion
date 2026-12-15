use app::models::{House, HouseMembership, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn catalog_is_authenticated_and_lists_both_kinds(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/api/catalog")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/catalog")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"key": "electricity", "name": "Electricidad", "icon": "bolt"}))
        .assert_json_fragment(json!({"key": "salary", "name": "Salario", "icon": "payments"}));
    Ok(())
}

#[laravel::test]
async fn catalog_transactions_use_canonical_category_and_reject_invalid_pairs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "USD"
    })
    .await?;
    let other = create!(House {
        name: "Otra casa",
        currency: "USD"
    })
    .await?;
    create!(HouseMembership {
        house_id: house.id,
        user_id: user.id
    })
    .await?;
    let input = json!({"kind": "expense", "description": "Factura", "category": "texto manipulado", "category_key": "utilities", "element_key": "electricity", "amount_cents": 1250, "occurred_on": "2026-12-15"});
    app.post(format!("/api/houses/{}/transactions", other.id))
        .acting_as(&user)
        .json(input.clone())
        .await
        .assert_not_found();
    app.post(format!("/api/houses/{}/transactions", house.id))
        .acting_as(&user)
        .json(input)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"category": "Servicios del hogar", "element_key": "electricity"}));
    let transaction = Transaction::query()
        .filter(Transaction::house_id.eq(house.id))
        .first_or_fail()
        .await?;
    assert_eq!(transaction.category, "Servicios del hogar");
    assert_eq!(transaction.element_key.as_deref(), Some("electricity"));
    for (kind, category, element) in [
        ("income", "utilities", "electricity"),
        ("expense", "food", "electricity"),
        ("expense", "utilities", "unknown"),
    ] {
        app.post(format!("/api/houses/{}/transactions", house.id)).acting_as(&user)
            .json(json!({"kind":kind,"description":"Prueba","category_key":category,"element_key":element,"amount_cents":100,"occurred_on":"2026-12-15"}))
            .await.assert_unprocessable();
    }
    app.post(format!("/api/houses/{}/transactions", house.id)).acting_as(&user)
        .json(json!({"kind":"expense","description":"Prueba","category_key":"utilities","amount_cents":100,"occurred_on":"2026-12-15"}))
        .await.assert_unprocessable();
    Ok(())
}
