use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("houses", |table| {
        table.integer("occupants").nullable();
        table.string("location_label").nullable();
        table.string("country_code").nullable();
        table.double("latitude").nullable();
        table.double("longitude").nullable();
    }).await
}
