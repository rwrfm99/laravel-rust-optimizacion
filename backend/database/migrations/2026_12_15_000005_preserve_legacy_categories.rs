use laravel::db::{self, Transaction};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!("INSERT INTO categories (key, name, kind, icon)
        SELECT 'legacy_' || md5(legacy.kind || ':' || legacy.name), legacy.name, legacy.kind, 'category'
        FROM (
            SELECT kind, category AS name FROM transactions WHERE kind IN ('expense', 'income') AND category <> ''
            UNION
            SELECT 'expense' AS kind, category AS name FROM budgets WHERE category <> ''
        ) AS legacy
        WHERE NOT EXISTS (SELECT 1 FROM categories c WHERE c.kind = legacy.kind AND c.name = legacy.name)
        ON CONFLICT DO NOTHING").statement().await?;
    Ok(())
}
