use crate::models::{Category, Element, User};
use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn index(_auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let categories = Category::query().order_by(Category::id.asc()).get().await?;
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

pub async fn resolve(
    kind: &str,
    category_key: &str,
    element_key: &str,
) -> laravel::Result<Option<(Category, Element)>> {
    let Some(category) = Category::query()
        .filter(Category::kind.eq(kind) & Category::key.eq(category_key))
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

pub fn valid_key(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}
