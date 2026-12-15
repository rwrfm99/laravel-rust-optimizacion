use crate::http::handlers::catalog;
use crate::models::{Category, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewCategory {
    #[validate(required, max_length(60))]
    key: String,
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(10))]
    kind: String,
    #[validate(required, max_length(60))]
    icon: String,
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewCategory>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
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
    if Category::query().filter(Category::key.eq(&form.key)).exists().await? {
        laravel::validation::invalid!(key => "La clave ya existe.");
    }
    if Category::query()
        .filter(Category::kind.eq(&form.kind) & Category::name.eq(name))
        .exists()
        .await?
    {
        laravel::validation::invalid!(name => "La categoría ya existe.");
    }
    let category = create!(Category {
        key: &form.key,
        name: name,
        kind: &form.kind,
        icon: &form.icon
    })
    .await?;
    Ok(Json(json!({ "category": category })))
}
