use app::models::{House, HouseMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn administrator_can_update_and_clear_house_profile(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "profile-admin@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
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
    let path = format!("/api/houses/{}/profile", house.id);
    let profile = json!({"occupants": 4, "location_label": "Caracas", "country_code": "ve", "latitude": 10.5, "longitude": -66.9});

    app.put(&path).json(profile.clone()).await.assert_unauthorized();
    app.put(&path)
        .acting_as(&member)
        .json(profile.clone())
        .await
        .assert_forbidden();
    app.put(&path).acting_as(&admin).json(profile).await.assert_ok()
        .assert_json_fragment(json!({"occupants": 4, "location_label": "Caracas", "country_code": "VE", "latitude": 10.5, "longitude": -66.9}));
    app.get("/api/houses")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_fragment(json!({"occupants": 4, "location_label": "Caracas", "country_code": "VE"}));
    let saved = House::find_or_fail(house.id).await?;
    assert_eq!(saved.occupants, Some(4));
    assert_eq!(saved.country_code.as_deref(), Some("VE"));
    app.put(&path).acting_as(&admin).json(json!({"occupants": null, "location_label": null, "country_code": null, "latitude": null, "longitude": null})).await.assert_ok();
    let cleared = House::find_or_fail(house.id).await?;
    assert!(
        cleared.occupants.is_none()
            && cleared.location_label.is_none()
            && cleared.country_code.is_none()
            && cleared.latitude.is_none()
            && cleared.longitude.is_none()
    );
    Ok(())
}

#[laravel::test]
async fn house_profile_validates_country_population_and_coordinates(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "profile-validation@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    let member = User::factory().create().await?;
    let house = create!(House {
        name: "Casa",
        currency: "USD"
    })
    .await?;
    let path = format!("/api/houses/{}/profile", house.id);
    for invalid in [
        json!({"occupants": 0}),
        json!({"occupants": 101}),
        json!({"latitude": 10.0}),
        json!({"latitude": 91.0, "longitude": 0.0}),
        json!({"latitude": 0.0, "longitude": -181.0}),
        json!({"country_code": "ZZ"}),
        json!({"location_label": "x".repeat(201)}),
    ] {
        app.put(&path)
            .acting_as(&admin)
            .json(invalid)
            .await
            .assert_unprocessable();
    }
    app.put("/api/houses/999999999/profile")
        .acting_as(&member)
        .json(json!({}))
        .await
        .assert_forbidden();
    let saved = House::find_or_fail(house.id).await?;
    assert!(saved.occupants.is_none() && saved.latitude.is_none() && saved.country_code.is_none());
    Ok(())
}
