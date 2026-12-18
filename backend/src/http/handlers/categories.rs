use crate::http::handlers::catalog;
use crate::models::{Category, Financing, PlanLine, User};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCategory {
    #[validate(required, max_length(38))]
    key: String,
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(10))]
    kind: String,
    #[validate(required, max_length(60))]
    icon: String,
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewCategory>) -> laravel::Result<Json<Value>> {
    catalog::ensure_user_catalog(auth.id).await?;
    if !catalog::valid_key(&form.key) {
        laravel::validation::invalid!(key => "Usa letras minúsculas, números y guiones bajos.");
    }
    if !catalog::valid_key(&form.icon) {
        laravel::validation::invalid!(icon => "Introduce un icono Material válido.");
    }
    if form.kind != "income" && form.kind != "expense" {
        laravel::validation::invalid!(kind => "Selecciona ingreso o gasto.");
    }
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Introduce un nombre.");
    }
    if Category::query().filter(Category::owner_user_id.eq(Some(auth.id)) & Category::key.eq(format!("u{}_{}", auth.id, form.key))).exists().await? {
        laravel::validation::invalid!(key => "La clave ya existe.");
    }
    if Category::query()
        .filter(Category::owner_user_id.eq(Some(auth.id)) & Category::kind.eq(&form.kind) & Category::name.eq(name))
        .exists()
        .await?
    {
        laravel::validation::invalid!(name => "La categoría ya existe.");
    }
    let category = create!(Category {
        owner_user_id: Some(auth.id),
        key: &format!("u{}_{}", auth.id, form.key),
        name: name,
        kind: &form.kind,
        icon: &form.icon
    })
    .await?;
    Ok(Json(json!({ "category": category })))
}

pub async fn destroy(auth: Authenticated<User>, category: Category) -> laravel::Result<Json<Value>> {
    if category.owner_user_id != Some(auth.id) {
        return Err(laravel::abort(404));
    }
    let original_key = category.key.strip_prefix(&format!("u{}_", auth.id)).unwrap_or(&category.key);
    if PlanLine::query().filter(PlanLine::category_key.eq(category.key.as_str()) | PlanLine::category_key.eq(original_key)).exists().await?
        || Financing::query().filter(Financing::category_key.eq(&category.key) | Financing::category_key.eq(original_key)).exists().await?
    {
        laravel::validation::invalid!(category => "Esta categoría está vinculada a un presupuesto o financiamiento y no se puede eliminar.");
    }
    let elements = crate::models::Element::query().filter(crate::models::Element::category_id.eq(category.id)).get().await?;
    for element in elements { element.delete().await?; }
    category.delete().await?;
    Ok(Json(json!({ "deleted": true })))
}
