use crate::models::{Currency, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewCurrency {
    #[validate(required, min_length(3), max_length(3))]
    code: String,
    #[validate(required, max_length(60))]
    name: String,
}

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct CurrencyName {
    #[validate(required, max_length(60))]
    name: String,
}

pub async fn index(_auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let currencies = Currency::query().order_by(Currency::code.asc()).get().await?;
    Ok(Json(json!({ "currencies": currencies })))
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewCurrency>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let code = form.code.trim().to_ascii_uppercase();
    if !code.bytes().all(|c| c.is_ascii_alphabetic()) {
        laravel::validation::invalid!(code => "Usa un código de moneda de tres letras.");
    }
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Introduce un nombre.");
    }
    if Currency::query().filter(Currency::code.eq(&code)).exists().await? {
        laravel::validation::invalid!(code => "La moneda ya existe.");
    }
    let currency = create!(Currency {
        code: &code,
        name: name
    })
    .await?;
    Ok(Json(json!({ "currency": currency })))
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<CurrencyName>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let mut currency: Currency = form.request().model("currency").await?;
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Introduce un nombre.");
    }
    update!(currency { name: name }).await?;
    Ok(Json(json!({ "currency": currency })))
}
