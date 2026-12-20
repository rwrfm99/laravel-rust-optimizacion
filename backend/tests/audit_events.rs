use app::models::{AuditEvent, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn admin_can_view_recorded_mutations_without_sensitive_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = create!(User { name: "Admin", email: "audit-admin@example.com", password: "StrongPassword123!", role: "admin" }).await?;
    app.get("/api/admin/audit-events").header("Accept", "application/json").await.assert_unauthorized();
    app.get("/api/admin/audit-events").acting_as(&user).await.assert_forbidden();
    app.post("/api/houses?secret=hidden-query").acting_as(&user).json(json!({ "name": "hidden-body" })).await;
    let events = AuditEvent::query().get().await?;
    assert!(!events.is_empty());
    let event = events.iter().find(|event| event.user_id == user.id).expect("mutación registrada");
    assert_eq!(event.method, "POST");
    assert!(!event.route.contains("hidden"));
    app.get("/api/admin/audit-events").acting_as(&admin).await.assert_ok().assert_json_path("events.0.method", "POST");
    Ok(())
}
