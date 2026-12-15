use crate::models::{Role, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
    #[validate(required, exists(Role::name))]
    role: String,
}

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct ChangeRole {
    #[validate(required, exists(Role::name))]
    role: String,
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let users = User::query().order_by(User::id.asc()).get().await?;
    Ok(Json(json!({ "users": users })))
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewUser>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role: &form.role
    })
    .await?;
    Ok(Json(json!({ "user": user })))
}

pub async fn update(
    auth: Authenticated<User>,
    mut user: User,
    Valid(form): Valid<ChangeRole>,
) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    if auth.id == user.id && form.role != "admin" {
        invalid!(role => "No puedes retirar tu propio acceso de administrador.");
    }
    update!(user { role: &form.role }).await?;
    Ok(Json(json!({ "user": user })))
}
