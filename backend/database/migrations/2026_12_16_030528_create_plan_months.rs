use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("plan_months", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("month");
        table.unique(["house_id", "month"]);
    }).await
}
