use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("houses", |table| { table.boolean("multicurrency").nullable(); }).await?;
    tx.schema().alter("transactions", |table| {
        table.string("original_currency").nullable();
        table.big_integer("original_amount_cents").nullable();
        table.big_integer("exchange_rate_scaled").nullable();
        table.string("exchange_rate_on").nullable();
    }).await?;
    tx.schema().create("house_currencies", |table| {
        table.id(); table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("currency"); table.timestamps(); table.unique(["house_id", "currency"]);
    }).await?;
    tx.schema().create("house_exchange_rates", |table| {
        table.id(); table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("currency"); table.string("effective_on"); table.big_integer("rate_scaled");
        table.timestamps(); table.unique(["house_id", "currency", "effective_on"]);
    }).await?;
    tx.schema().create("transaction_equivalents", |table| {
        table.id(); table.foreign_id("transaction_id").constrained().cascade_on_delete();
        table.string("currency"); table.big_integer("amount_cents"); table.big_integer("rate_scaled");
        table.string("effective_on"); table.timestamps(); table.unique(["transaction_id", "currency"]);
    }).await?;
    db::query!("UPDATE transactions t SET original_currency = h.currency, original_amount_cents = t.amount_cents, exchange_rate_scaled = 100000000, exchange_rate_on = t.occurred_on FROM houses h WHERE t.house_id = h.id").statement().await?;
    Ok(())
}
