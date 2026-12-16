use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("debts", |table| {
        table.big_integer("monthly_payment_cents").nullable();
    }).await
}
