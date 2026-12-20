use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn download_requires_an_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/api/admin/backups/download").header("Accept", "application/json").await.assert_unauthorized();
    app.get("/api/admin/backups/download").acting_as(&user).header("Accept", "application/json").await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn restore_requires_an_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/api/admin/backups/restore").header("Accept", "application/json").header("Content-Type", "application/octet-stream").body("invalid archive").await.assert_unauthorized();
    app.post("/api/admin/backups/restore").acting_as(&user).header("Accept", "application/json").header("Content-Type", "application/octet-stream").body("invalid archive").await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn restore_rejects_an_oversized_declared_body(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/backups/restore")
        .header("Accept", "application/json")
        .header("Content-Type", "application/octet-stream")
        .header("Content-Length", "268435457")
        .body("")
        .await
        .assert_status(413);
    Ok(())
}
