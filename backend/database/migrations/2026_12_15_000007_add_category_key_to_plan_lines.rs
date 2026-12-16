use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("plan_lines", |table| {
            table.string("category_key").nullable();
            table.foreign(["category_key"]).references("categories", ["key"]);
        })
        .await
}
