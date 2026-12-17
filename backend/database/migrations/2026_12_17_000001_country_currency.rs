use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("countries", |table| { table.string("local_currency").nullable(); }).await?;
    db::query!("UPDATE countries SET local_currency = 'EUR' WHERE code = 'ES'").statement().await?;
    db::query!("UPDATE countries SET local_currency = 'CUP' WHERE code = 'CU'").statement().await?;
    Ok(())
}
