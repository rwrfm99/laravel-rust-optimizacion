use crate::models::{Role, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewRole {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(50), unique(Role::name))]
    name: String,
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let roles = Role::query().order_by(Role::name.asc()).get().await?;
    Ok(Json(json!({ "roles": roles })))
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewRole>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let role = create!(Role { name: &form.name }).await?;
    Ok(Json(json!({ "role": role })))
}
