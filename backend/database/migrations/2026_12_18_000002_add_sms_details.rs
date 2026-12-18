use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("banking_sms_events", |table| {
        table.string("sms_detail").length(160).nullable();
        table.string("operation_date").length(10).nullable();
    }).await
}
