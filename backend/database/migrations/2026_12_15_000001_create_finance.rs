use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("houses", |table| {
        table.id();
        table.string("name");
        table.string("currency");
        table.timestamps();
    }).await?;
    tx.schema().create("house_memberships", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.foreign_id("user_id").constrained().cascade_on_delete();
        table.timestamps();
        table.unique(["house_id", "user_id"]);
    }).await?;
    tx.schema().create("transactions", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.foreign_id("user_id").constrained();
        table.string("kind");
        table.string("description");
        table.string("category");
        table.big_integer("amount_cents");
        table.string("occurred_on");
        table.timestamps();
        table.index(["house_id", "occurred_on"]);
    }).await?;
    tx.schema().create("budgets", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("category");
        table.string("month");
        table.big_integer("amount_cents");
        table.timestamps();
        table.unique(["house_id", "category", "month"]);
    }).await
}
