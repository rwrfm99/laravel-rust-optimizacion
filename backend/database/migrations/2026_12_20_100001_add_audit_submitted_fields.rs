use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("audit_events", |table| { table.text("submitted_fields").nullable(); }).await?;
    Ok(())
}
