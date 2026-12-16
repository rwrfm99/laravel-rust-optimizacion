use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("loan_payments", |table| {
            // Links each payment to its generated income transaction.
            // Nullable so existing payments and manual deletions of the
            // transaction don't break the payment record.
            table.big_integer("transaction_id").nullable();
        })
        .await
}
