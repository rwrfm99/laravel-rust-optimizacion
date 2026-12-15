use crate::models::{Country, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct CountryName {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn index(_auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let countries = Country::query().order_by(Country::name.asc()).get().await?;
    Ok(Json(json!({ "countries": countries })))
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<CountryName>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let mut country: Country = form.request().model("country").await?;
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Introduce un nombre.");
    }
    update!(country { name: name }).await?;
    Ok(Json(json!({ "country": country })))
}
