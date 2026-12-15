use crate::http::handlers::catalog;
use crate::models::{Category, Element, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewElement {
    #[validate(required, max_length(60))]
    key: String,
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(60))]
    icon: String,
}

pub async fn store(auth: Authenticated<User>, form: ValidRequest<NewElement>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let category: Category = form.request().model("category").await?;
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
