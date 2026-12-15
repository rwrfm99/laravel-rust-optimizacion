use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn administration_requires_an_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/api/users")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/users")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.post("/api/roles")
        .acting_as(&user)
        .json(json!({"name": "editor"}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn administrator_can_create_users_and_assign_roles(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
        role: "admin"
    })
    .await?;
    create!(Role { name: "usuario" }).await?;
    app.post("/api/roles")
        .acting_as(&admin)
        .json(json!({"name": "editor"}))
        .await
        .assert_ok();
    app.post("/api/users")
        .acting_as(&admin)
        .json(json!({"name": "Ana", "email": "ana@example.com", "password": "StrongPassword123!", "role": "editor"}))
        .await
        .assert_ok()
        .assert_json_missing_path("user.password");
    let created = User::query()
        .filter(User::email.eq("ana@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(created.role, "editor");
    app.put(format!("/api/users/{}/role", created.id))
        .acting_as(&admin)
        .json(json!({"role": "usuario"}))
        .await
        .assert_ok();
    assert_eq!(User::find_or_fail(created.id).await?.role, "usuario");
    app.put(format!("/api/users/{}/role", admin.id))
        .acting_as(&admin)
        .json(json!({"role": "usuario"}))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn login_checks_credentials_and_keeps_password_private(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/api/session")
        .json(json!({"email": user.email, "password": "wrong"}))
        .await
        .assert_unprocessable();
    app.post("/api/session")
        .json(json!({"email": user.email, "password": "password"}))
        .await
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_json_missing_path("user.password");
    Ok(())
}
