use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("loans", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.foreign_id("transaction_id").constrained().restrict_on_delete();
        table.unique(["transaction_id"]);
        table.string("borrower");
        table.string("due_on").nullable();
        table.string("notes").nullable();
        table.big_integer("amount_cents");
        table.string("currency");
        table.string("occurred_on");
        table.timestamps();
    }).await?;
    tx.schema().create("loan_payments", |table| {
        table.id();
        table.foreign_id("loan_id").constrained().restrict_on_delete();
        table.big_integer("amount_cents");
        table.string("paid_on");
        table.string("notes").nullable();
        table.timestamps();
    }).await
}
