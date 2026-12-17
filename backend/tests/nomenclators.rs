use app::models::{House, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn nomenclators_are_persisted_and_writable_only_by_administrators(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "catalog-admin@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let member = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    let unknown = json!({"kind":"expense", "description":"Prueba", "category":"No registrada", "amount_cents":100, "occurred_on":"2026-12-15"});
    app.post(format!("/api/houses/{}/transactions", house.id))
        .acting_as(&admin)
        .json(unknown)
        .await
        .assert_unprocessable();
    app.post(format!("/api/houses/{}/budgets", house.id))
        .acting_as(&admin)
        .json(json!({"category":"No registrada", "month":"2026-12", "amount_cents":100}))
        .await
        .assert_unprocessable();
    app.get("/api/countries")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/countries")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("countries", 249)
        .assert_json_fragment(json!({"code": "ES", "name": "España"}));
    let category = json!({"key":"garden","name":"Jardín","kind":"expense","icon":"category"});
    app.post("/api/categories")
        .acting_as(&member)
        .json(category.clone())
        .await
        .assert_forbidden();
    app.post("/api/categories")
        .acting_as(&admin)
        .json(category.clone())
        .await
        .assert_ok();
    app.post("/api/categories")
        .acting_as(&admin)
        .json(category)
        .await
        .assert_unprocessable();
    let saved = app::models::Category::query()
        .filter(app::models::Category::key.eq("garden"))
        .first_or_fail()
        .await?;
    let element = json!({"key":"plants","name":"Plantas","icon":"category"});
    app.post(format!("/api/categories/{}/elements", saved.id))
        .acting_as(&admin)
        .json(element)
        .await
        .assert_ok();
    app.post("/api/categories/999999999/elements")
        .acting_as(&member)
        .json(json!({"key":"test","name":"Prueba","icon":"category"}))
        .await
        .assert_forbidden();
    app.get("/api/catalog")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"key":"plants","name":"Plantas"}));
    let spain = app::models::Country::query()
        .filter(app::models::Country::code.eq("ES"))
        .first_or_fail()
        .await?;
    app.put(format!("/api/countries/{}", spain.id))
        .acting_as(&member)
        .json(json!({"name":"Prueba"}))
        .await
        .assert_forbidden();
    app.put("/api/countries/999999999")
        .acting_as(&member)
        .json(json!({"name":"Prueba"}))
        .await
        .assert_forbidden();
    app.put(format!("/api/countries/{}", spain.id))
        .acting_as(&admin)
        .json(json!({"name":"España de prueba"}))
        .await
        .assert_ok();
    assert_eq!(app::models::Country::find_or_fail(spain.id).await?.code, "ES");
    Ok(())
}

#[laravel::test]
async fn currency_nomenclator_is_seeded_and_writable_only_by_administrators(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "currency-admin@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let member = User::factory().create().await?;
    app.get("/api/currencies")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/currencies")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"code": "EUR", "name": "Euro"}))
        .assert_json_fragment(json!({"code": "CUP", "name": "Peso cubano"}));
    app.post("/api/currencies")
        .acting_as(&member)
        .json(json!({"code": "INR", "name": "Rupia india"}))
        .await
        .assert_forbidden();
    app.post("/api/currencies")
        .acting_as(&admin)
        .json(json!({"code": "inr", "name": "Rupia india"}))
        .await
        .assert_ok()
        .assert_json(json!({"currency": {"code": "INR", "name": "Rupia india"}}));
    app.post("/api/currencies")
        .acting_as(&admin)
        .json(json!({"code": "inr", "name": "Otra"}))
        .await
        .assert_unprocessable();
    app.post("/api/currencies")
        .acting_as(&admin)
        .json(json!({"code": "AB", "name": "Corta"}))
        .await
        .assert_unprocessable();
    let inr = app::models::Currency::query()
        .filter(app::models::Currency::code.eq("INR"))
        .first_or_fail()
        .await?;
    app.put(format!("/api/currencies/{}", inr.id))
        .acting_as(&member)
        .json(json!({"name": "Prueba"}))
        .await
        .assert_forbidden();
    app.put(format!("/api/currencies/{}", inr.id))
        .acting_as(&admin)
        .json(json!({"name": "Rupia india corregida"}))
        .await
        .assert_ok();
    assert_eq!(app::models::Currency::find_or_fail(inr.id).await?.code, "INR");
    Ok(())
}
