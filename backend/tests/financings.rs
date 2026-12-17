use app::models::{House, HouseMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn financing_only_records_expenses_when_installments_are_paid(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    create!(HouseMembership {
        house_id: house.id,
        user_id: user.id
    })
    .await?;
    let base = format!("/api/houses/{}/financings", house.id);
    let input = json!({"description":"Servicio eléctrico", "creditor":"Tienda", "item_kind":"service", "category_key":"utilities", "element_key":"electricity", "occurred_on":"2024-01-01", "amount_cents":120000, "monthly_payment_cents":10000});
    app.post(&base)
        .acting_as(&outsider)
        .json(input.clone())
        .await
        .assert_not_found();
    let created = app.post(&base).acting_as(&user).json(input).await;
    created.assert_ok().assert_json(json!({"transaction":null}));
    let id = created.json()["financing"]["id"].as_u64().unwrap();
    app.assert_database_count("transactions", 0).await;
    let payments = format!("{base}/{id}/payments");
    let result = app
        .post(&payments)
        .acting_as(&user)
        .json(json!({"amount_cents":10000,"paid_on":"2024-02-01"}))
        .await;
    result.assert_ok().assert_json(json!({"transaction":{"financing_id":id,"kind":"expense","category":"Servicios del hogar","element_key":"electricity","amount_cents":10000}}));
    let payment_id = result.json()["payment"]["id"].as_u64().unwrap();
    let transaction_id = result.json()["transaction"]["id"].as_u64().unwrap();
    app.post(&payments)
        .acting_as(&user)
        .json(json!({"amount_cents":110001,"paid_on":"2024-02-01"}))
        .await
        .assert_unprocessable();
    app.post(&payments)
        .acting_as(&outsider)
        .json(json!({"amount_cents":1000,"paid_on":"2024-02-01"}))
        .await
        .assert_not_found();
    app.get(&base)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({"financings":[{"id":id,"paid_cents":10000,"remaining_cents":110000}]}));
    let transaction_url = format!("/api/houses/{}/transactions/{transaction_id}", house.id);
    app.delete(&transaction_url)
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable();
    let payment_url = format!("{payments}/{payment_id}");
    let financing_url = format!("{base}/{id}");
    app.delete(&financing_url)
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable();
    app.put(&payment_url)
        .acting_as(&user)
        .json(json!({"amount_cents":15000,"paid_on":"2024-02-02"}))
        .await
        .assert_ok()
        .assert_json(json!({"transaction":{"amount_cents":15000}}));
    app.delete(&payment_url).acting_as(&user).await.assert_ok();
    app.assert_database_count("transactions", 0).await;
    app.delete(&financing_url).acting_as(&user).await.assert_ok();
    Ok(())
}
