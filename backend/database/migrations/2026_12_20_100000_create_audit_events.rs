use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("audit_events", |table| {
        table.id();
        table.big_integer("user_id");
        table.string("method");
        table.string("route");
        table.integer("status");
        table.timestamps();
    }).await?;
    Ok(())
}
