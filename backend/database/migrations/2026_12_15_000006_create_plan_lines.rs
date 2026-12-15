use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("plan_lines", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("month");
        table.string("group");
        table.string("name");
        table.big_integer("amount_cents");
        table.timestamps();
        table.index(["house_id", "month"]);
    }).await
}
