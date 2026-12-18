use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.foreign_id("owner_user_id").nullable().references("users").cascade_on_delete();
        })
        .await?;
    db::query!("ALTER TABLE categories DROP CONSTRAINT IF EXISTS categories_name_kind_unique")
        .statement()
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.unique(["owner_user_id", "name", "kind"]);
            table.index(["owner_user_id"]);
        })
        .await?;
    Ok(())
}
