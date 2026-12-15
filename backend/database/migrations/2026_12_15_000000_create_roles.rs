use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("roles", |table| {
        table.id();
        table.string("name").unique();
        table.timestamps();
    }).await?;
    tx.schema().alter("users", |table| {
        table.string("role").default("usuario");
    }).await
}
