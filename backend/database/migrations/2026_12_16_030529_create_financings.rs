use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("financings", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("description");
        table.string("creditor");
        table.string("item_kind");
        table.string("category_key");
        table.string("element_key");
        table.string("occurred_on");
        table.string("due_on").nullable();
        table.text("notes").nullable();
        table.big_integer("amount_cents");
        table.big_integer("monthly_payment_cents").nullable();
        table.string("currency");
        table.timestamps();
        table.index(["house_id", "occurred_on"]);
    }).await?;
    tx.schema().create("financing_payments", |table| {
        table.id();
        table.foreign_id("financing_id").constrained().cascade_on_delete();
        table.foreign_id("transaction_id").constrained().restrict_on_delete();
        table.unique(["transaction_id"]);
        table.big_integer("amount_cents");
        table.string("paid_on");
        table.text("notes").nullable();
        table.timestamps();
        table.index(["financing_id", "paid_on"]);
    }).await
}
