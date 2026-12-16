use app::models::{House, HouseMembership, PlanLine, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn plans_are_scoped_to_the_house_and_do_not_create_movements(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let own = create!(House {
        name: "Casa propia",
        currency: "EUR"
    })
    .await?;
    let other = create!(House {
        name: "Casa ajena",
        currency: "EUR"
    })
    .await?;
    create!(HouseMembership {
        house_id: own.id,
        user_id: member.id
    })
    .await?;
    let other_line = create!(PlanLine {
        house_id: other.id,
        month: "2026-12",
        group: "income",
        name: "Privado",
        amount_cents: 150_000
    })
    .await?;
    let own_url = format!("/api/houses/{}/plan-lines", own.id);
    let other_url = format!("/api/houses/{}/plan-lines", other.id);
    let valid = json!({"month":"2026-12", "group":"savings", "name":"Ahorro", "amount_cents":0});

    app.get(&own_url)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get(&other_url).acting_as(&member).await.assert_not_found();
    app.post(&other_url)
        .acting_as(&member)
        .json(json!({}))
        .await
        .assert_not_found();
    app.put(format!("{other_url}/{}", other_line.id))
        .acting_as(&member)
        .json(valid.clone())
        .await
        .assert_not_found();
    app.delete(format!("{other_url}/{}", other_line.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.put(format!("{own_url}/{}", other_line.id))
        .acting_as(&member)
        .json(valid.clone())
        .await
        .assert_not_found();
    app.delete(format!("{own_url}/{}", other_line.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.post(&own_url).acting_as(&member).json(valid).await.assert_ok();
    let line = PlanLine::query()
        .filter(PlanLine::house_id.eq(own.id))
        .first_or_fail()
        .await?;
    app.get(&own_url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("plan_lines", 1)
        .assert_json_missing(json!({"name":"Privado"}));
    app.put(format!("{own_url}/{}", line.id))
        .acting_as(&member)
        .json(json!({"month":"2027-01", "group":"living", "name":"Alquiler", "amount_cents":75000}))
        .await
        .assert_ok()
        .assert_json_fragment(json!({"month":"2027-01", "name":"Alquiler", "amount_cents":75000}));
    assert_eq!(
        Transaction::query()
            .filter(Transaction::house_id.eq(own.id))
            .count()
            .await?,
        0
    );
    app.delete(format!("{own_url}/{}", line.id))
        .acting_as(&member)
        .await
        .assert_ok();
    app.get(&own_url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_count_at("plan_lines", 0);
    assert_eq!(PlanLine::find_or_fail(other_line.id).await?.name, "Privado");
    Ok(())
}

#[laravel::test]
async fn plan_categories_follow_the_group_and_can_be_cleared(app: Application) -> laravel::Result<()> {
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
    let url = format!("/api/houses/{}/plan-lines", house.id);
    let mut input = json!({
        "month": "2026-12", "group": "living", "name": "Alquiler",
        "amount_cents": 75000, "category_key": "housing"
    });
    app.post(&url)
        .acting_as(&member)
        .json(input.clone())
        .await
        .assert_ok()
        .assert_json_fragment(json!({"category_key": "housing"}));
    let line = PlanLine::query()
        .filter(PlanLine::house_id.eq(house.id))
        .first_or_fail()
        .await?;
    assert_eq!(line.category_key.as_deref(), Some("housing"));
    let item_url = format!("{url}/{}", line.id);

    for (group, key) in [
        ("income", "housing"),
        ("debt", "employment"),
        ("savings", "food"),
        ("living", "unknown"),
    ] {
        input["group"] = json!(group);
        input["category_key"] = json!(key);
        app.put(&item_url)
            .acting_as(&member)
            .json(input.clone())
            .await
            .assert_unprocessable()
            .assert_invalid(&["category_key"]);
    }
    assert_eq!(
        PlanLine::find_or_fail(line.id).await?.category_key.as_deref(),
        Some("housing")
    );

    input["group"] = json!("income");
    input["name"] = json!("Salario");
    input["category_key"] = json!("employment");
    app.put(&item_url)
        .acting_as(&member)
        .json(input.clone())
        .await
        .assert_ok();
    input.as_object_mut().unwrap().remove("category_key");
    app.put(&item_url)
        .acting_as(&member)
        .json(input.clone())
        .await
        .assert_ok();
    app.get(&url)
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"category_key": "employment", "name": "Salario"}));
    input["category_key"] = json!(null);
    app.put(&item_url).acting_as(&member).json(input).await.assert_ok();
    assert_eq!(PlanLine::find_or_fail(line.id).await?.category_key, None);
    Ok(())
}

#[laravel::test]
async fn plan_line_input_requires_valid_period_group_and_amount(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "plan-test@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let house = create!(House {
        name: "Casa",
        currency: "EUR"
    })
    .await?;
    let url = format!("/api/houses/{}/plan-lines", house.id);
    for invalid in [
        json!({"month":"0000-01","group":"income","name":"Salario","amount_cents":1}),
        json!({"month":"2026-13","group":"income","name":"Salario","amount_cents":1}),
        json!({"month":"2026-12","group":"unknown","name":"Salario","amount_cents":1}),
        json!({"month":"2026-12","group":"income","name":" ","amount_cents":1}),
        json!({"month":"2026-12","group":"income","name":"Salario","amount_cents":-1}),
        json!({"month":"2026-12","group":"income","name":"Salario","amount_cents":100_000_000_001_i64}),
    ] {
        app.post(&url)
            .acting_as(&admin)
            .json(invalid)
            .await
            .assert_unprocessable();
    }
    assert_eq!(
        PlanLine::query()
            .filter(PlanLine::house_id.eq(house.id))
            .count()
            .await?,
        0
    );
    Ok(())
}
