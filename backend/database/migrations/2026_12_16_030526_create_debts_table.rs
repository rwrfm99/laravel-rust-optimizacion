use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("debts", |table| {
            table.id();
            table.foreign_id("house_id").constrained().cascade_on_delete();
            table
                .foreign_id("transaction_id")
                .nullable()
                .constrained()
                .restrict_on_delete();
            table.unique(["transaction_id"]);
            table.string("creditor");
            table.string("occurred_on");
            table.string("due_on").nullable();
            table.text("notes").nullable();
            table.big_integer("amount_cents");
            table.string("currency");
            table.timestamps();
            table.index(["house_id", "occurred_on"]);
        })
        .await?;
    tx.schema()
        .create("debt_payments", |table| {
            table.id();
            table.foreign_id("debt_id").constrained().cascade_on_delete();
            table.foreign_id("transaction_id").constrained().restrict_on_delete();
            table.unique(["transaction_id"]);
            table.big_integer("amount_cents");
            table.string("paid_on");
            table.text("notes").nullable();
            table.timestamps();
            table.index(["debt_id", "paid_on"]);
        })
        .await?;
    db::query!(
        "INSERT INTO elements (category_id, key, name, icon)
         SELECT c.id, 'loan_received', 'Préstamo recibido', 'account_balance'
         FROM categories c WHERE c.key = 'other_income' AND c.kind = 'income'
         AND NOT EXISTS (
             SELECT 1 FROM elements e WHERE e.category_id = c.id
             AND (e.key = 'loan_received' OR lower(trim(e.name)) = lower('Préstamo recibido'))
         )"
    )
    .statement()
    .await?;
    Ok(())
}
