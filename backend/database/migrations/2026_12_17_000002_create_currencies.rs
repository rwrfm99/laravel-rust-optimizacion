use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("currencies", |table| {
        table.id();
        table.string("code").unique();
        table.string("name");
    }).await?;
    let currencies = [
        ("AUD", "Dólar australiano"),
        ("ARS", "Peso argentino"),
        ("BRL", "Real brasileño"),
        ("CAD", "Dólar canadiense"),
        ("CHF", "Franco suizo"),
        ("CLP", "Peso chileno"),
        ("CNY", "Yuan chino"),
        ("COP", "Peso colombiano"),
        ("CUP", "Peso cubano"),
        ("DOP", "Peso dominicano"),
        ("EUR", "Euro"),
        ("GBP", "Libra esterlina"),
        ("JPY", "Yen japonés"),
        ("MXN", "Peso mexicano"),
        ("PEN", "Sol peruano"),
        ("USD", "Dólar estadounidense"),
        ("UYU", "Peso uruguayo"),
        ("VES", "Bolívar Soberano"),
    ];
    for (code, name) in currencies {
        db::table("currencies").insert(values! { code: code, name: name }).await?;
    }
    Ok(())
}
