use crate::http::handlers::catalog;
use crate::models::{Category, Element, Financing, User};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct NewElement {
    #[validate(required, max_length(60))]
    key: String,
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(60))]
    icon: String,
}

pub async fn store(auth: Authenticated<User>, form: ValidRequest<NewElement>) -> laravel::Result<Json<Value>> {
    let category: Category = form.request().model("category").await?;
    if category.owner_user_id != Some(auth.id) {
        return Err(laravel::abort(404));
    }
    super::catalog::ensure_user_catalog(auth.id).await?;
    if !catalog::valid_key(&form.key) {
        laravel::validation::invalid!(key => "Usa letras minúsculas, números y guiones bajos.");
    }
    if !catalog::valid_key(&form.icon) {
        laravel::validation::invalid!(icon => "Introduce un icono Material válido.");
    }
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Introduce un nombre.");
    }
    if Element::query()
        .filter(Element::category_id.eq(category.id) & Element::key.eq(&form.key))
        .exists()
        .await?
    {
        laravel::validation::invalid!(key => "La clave ya existe en esta categoría.");
    }
    let element = create!(Element {
        category_id: category.id,
        key: &form.key,
        name: name,
        icon: &form.icon
    })
    .await?;
    Ok(Json(json!({ "element": element })))
}

pub async fn destroy(auth: Authenticated<User>, category: Category, element: Element) -> laravel::Result<Json<Value>> {
    if category.owner_user_id != Some(auth.id) || element.category_id != category.id {
        return Err(laravel::abort(404));
    }
    let original_key = category.key.strip_prefix(&format!("u{}_", auth.id)).unwrap_or(&category.key);
    if Financing::query()
        .filter((Financing::category_key.eq(&category.key) | Financing::category_key.eq(original_key)) & Financing::element_key.eq(&element.key))
        .exists()
        .await?
    {
        laravel::validation::invalid!(element => "Este elemento está vinculado a un financiamiento y no se puede eliminar.");
    }
    element.delete().await?;
    Ok(Json(json!({ "deleted": true })))
}
