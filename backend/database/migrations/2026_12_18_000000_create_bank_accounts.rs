use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("bank_accounts", |table| {
        table.id();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("name").length(100);
        table.string("bank_code").length(20);
        table.string("card_first6").length(6);
        table.string("card_last4").length(4);
        table.timestamps();
        table.unique(["house_id", "bank_code", "card_first6", "card_last4"]);
    }).await
}
