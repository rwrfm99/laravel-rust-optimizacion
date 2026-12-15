use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("transactions", |table| {
        table.string("element_key").nullable();
    }).await
}
