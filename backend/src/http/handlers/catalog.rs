use crate::models::{Category, Element, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    ensure_user_catalog(auth.id).await?;
    let categories = Category::query()
        .filter(Category::owner_user_id.eq(Some(auth.id)))
        .order_by(Category::id.asc())
        .get()
        .await?;
    let elements = Element::query().order_by(Element::id.asc()).get().await?;
    let catalog: Vec<_> = categories
        .iter()
        .map(|category| {
            json!({
                "id": category.id, "key": category.key, "name": category.name,
                "kind": category.kind, "icon": category.icon,
                "elements": elements.iter().filter(|element| element.category_id == category.id).collect::<Vec<_>>()
            })
        })
        .collect();
    Ok(Json(json!({ "categories": catalog })))
}

pub async fn ensure_user_catalog(owner_user_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let initialized = db::query!("SELECT catalog_initialized FROM users WHERE id = {owner_user_id}")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if initialized {
            return Ok(());
        }
        db::query!("INSERT INTO categories (key, name, kind, icon, owner_user_id)
            SELECT 'u' || {owner_user_id} || '_' || key, name, kind, icon, {owner_user_id}
            FROM categories WHERE owner_user_id IS NULL
            ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        db::query!("INSERT INTO elements (category_id, key, name, icon)
            SELECT own.id, source_element.key, source_element.name, source_element.icon
            FROM categories own JOIN categories default_category ON own.key = 'u' || {owner_user_id} || '_' || default_category.key
            JOIN elements source_element ON source_element.category_id = default_category.id
            WHERE own.owner_user_id = {owner_user_id} AND default_category.owner_user_id IS NULL
            ON CONFLICT DO NOTHING")
            .statement()
            .await?;
        db::query!("UPDATE users SET catalog_initialized = true WHERE id = {owner_user_id}")
            .statement()
            .await?;
        Ok(())
    })
    .await
}

pub async fn resolve(
    kind: &str,
    category_key: &str,
    element_key: &str,
    owner_user_id: u64,
) -> laravel::Result<Option<(Category, Element)>> {
    ensure_user_catalog(owner_user_id).await?;
    let owned_key = if category_key.starts_with(&format!("u{owner_user_id}_")) {
        category_key.to_string()
    } else {
        format!("u{owner_user_id}_{category_key}")
    };
    let Some(category) = Category::query()
        .filter(
            Category::kind.eq(kind)
                & Category::key.eq(&owned_key)
                & Category::owner_user_id.eq(Some(owner_user_id)),
        )
        .first()
        .await?
    else {
        return Ok(None);
    };
    let Some(element) = Element::query()
        .filter(Element::category_id.eq(category.id) & Element::key.eq(element_key))
        .first()
        .await?
    else {
        return Ok(None);
    };
    Ok(Some((category, element)))
}

pub async fn category_exists(owner_user_id: u64, kind: &str, name: &str) -> laravel::Result<bool> {
    Ok(Category::query()
        .filter(Category::kind.eq(kind) & Category::name.eq(name) & Category::owner_user_id.eq(Some(owner_user_id)))
        .exists()
        .await?)
}

pub fn valid_key(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}
