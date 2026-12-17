use app::models::{House, HouseMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn frankfurter_suggestion_uses_secondary_to_base_and_respects_house_access(
    app: Application,
) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "fx-suggest@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let outsider = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    let settings = format!("/api/houses/{}/currency-settings", house.id);
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":true,"currencies":["EUR","USD"]}))
        .await
        .assert_ok();
    let http = laravel::http::client::fake().with(
        "api.frankfurter.dev/v2/rate/USD/EUR",
        json!({"date":"2026-12-17","base":"USD","quote":"EUR","rate":0.9}),
    );
    let path = format!("/api/houses/{}/exchange-rate-suggestions/USD", house.id);
    app.get(&path).acting_as(&outsider).await.assert_not_found();
    app.get(&path).acting_as(&admin).await.assert_ok().assert_json(json!({"suggestion":{"currency":"USD","base":"EUR","rate_scaled":90000000,"effective_on":"2026-12-17","source":"Frankfurter"}}));
    drop(http);
    Ok(())
}

#[laravel::test]
async fn currency_settings_only_accept_registered_currencies(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "fx-reg@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    let settings = format!("/api/houses/{}/currency-settings", house.id);
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":true,"currencies":["EUR","GBP","XYZ"]}))
        .await
        .assert_unprocessable();
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":true,"currencies":["EUR","GBP"]}))
        .await
        .assert_ok();
    let rates = format!("/api/houses/{}/exchange-rates", house.id);
    app.post(&rates)
        .acting_as(&admin)
        .json(json!({"currency":"XYZ","effective_on":"2026-12-01","rate_scaled":90000000}))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn eltoque_suggestion_reads_the_ecu_key(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "fx-cu@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let house = create!(House {
        name: "Casa Cuba",
        currency: "CUP",
        country_code: Some("CU")
    })
    .await?;
    let settings = format!("/api/houses/{}/currency-settings", house.id);
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":true,"currencies":["CUP","USD","EUR"]}))
        .await
        .assert_ok();
    let path = format!("/api/houses/{}/exchange-rate-suggestions/EUR", house.id);
    let http = laravel::http::client::fake().with(
        "tasas.eltoque.com/v1/trmi",
        json!({"date":"2026-12-17","hour":10,"minutes":30,"seconds":0,"tasas":{"USD":442.0,"ECU":500.0}}),
    );
    app.get(&path).acting_as(&admin).await.assert_ok().assert_json(json!({"suggestion":{"currency":"EUR","base":"CUP","rate_scaled":50000000000i64,"effective_on":"2026-12-17","source":"elTOQUE"}}));
    drop(http);
    Ok(())
}

#[laravel::test]
async fn snapshots_preserve_original_and_historical_conversions(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "fx-admin@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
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
    let root = format!("/api/houses/{}", house.id);
    let settings = format!("{root}/currency-settings");
    app.put(&settings)
        .acting_as(&member)
        .json(json!({"multicurrency":true,"currencies":["EUR","USD","CUP"]}))
        .await
        .assert_forbidden();
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":true,"currencies":["EUR","USD","CUP"]}))
        .await
        .assert_ok();
    let rates = format!("{root}/exchange-rates");
    for (currency, value) in [("USD", 90_000_000), ("CUP", 300_000)] {
        app.post(&rates)
            .acting_as(&admin)
            .json(json!({"currency":currency,"effective_on":"2024-01-01","rate_scaled":value}))
            .await
            .assert_ok();
    }
    app.get(&rates).acting_as(&outsider).await.assert_not_found();
    let movements = format!("{root}/transactions");
    let input = json!({"kind":"expense","description":"Compra","category_key":"utilities","element_key":"electricity","amount_cents":10000,"occurred_on":"2024-02-01","currency":"USD"});
    let created = app.post(&movements).acting_as(&member).json(input.clone()).await;
    created.assert_ok().assert_json(json!({"transaction":{"amount_cents":9000,"original_currency":"USD","original_amount_cents":10000,"exchange_rate_scaled":90000000}}));
    let id = created.json()["transaction"]["id"].as_u64().unwrap();
    let item = format!("{movements}/{id}");
    created.assert_json_fragment(json!({"currency":"CUP","amount_cents":3000000}));
    app.post(&rates)
        .acting_as(&admin)
        .json(json!({"currency":"USD","effective_on":"2024-01-01","rate_scaled":80000000}))
        .await
        .assert_ok();
    app.get(&movements)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"original_currency":"USD","amount_cents":9000}))
        .assert_json_fragment(json!({"currency":"CUP","amount_cents":3000000}));
    let mut changed = input.clone();
    changed["amount_cents"] = json!(11000);
    app.put(&item)
        .acting_as(&member)
        .json(changed.clone())
        .await
        .assert_unprocessable();
    changed["recalculate_exchange"] = json!(true);
    app.put(&item)
        .acting_as(&member)
        .json(changed)
        .await
        .assert_ok()
        .assert_json(json!({"transaction":{"amount_cents":8800}}));
    app.put(&settings)
        .acting_as(&admin)
        .json(json!({"multicurrency":false,"currencies":["EUR"]}))
        .await
        .assert_ok();
    let retained = app.get(&movements).acting_as(&member).await;
    retained
        .assert_ok()
        .assert_json_fragment(json!({"original_currency":"USD","amount_cents":8800}));
    Ok(())
}
