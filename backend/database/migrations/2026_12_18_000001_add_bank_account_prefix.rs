use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("banking_sms_events", |table| {
        table.string("card_first6").length(6).nullable();
    }).await?;
    tx.schema().alter("banking_balance_snapshots", |table| {
        table.string("card_first6").length(6).nullable();
    }).await
}
