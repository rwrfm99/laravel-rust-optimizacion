use crate::models::User;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn show(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let user = auth.user().await?;
    if user.as_ref().is_some_and(|user| !user.active) {
        auth.logout().await?;
        return Ok(Json(json!({ "user": null, "csrf_token": laravel::session::csrf_token()? })));
    }
    Ok(Json(json!({
        "user": user,
        "csrf_token": laravel::session::csrf_token()?,
    })))
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Json<Value>> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());
    rate_limit::check(&key, limit).await??;
    let user = match auth.attempt(&login.email, &login.password).await {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };
    if !user.active {
        auth.logout().await?;
        rate_limit::hit(&key, limit).await?;
        laravel::validation::invalid!(email => "Las credenciales no son válidas o la cuenta aún está pendiente de activación.");
    }
    rate_limit::clear(&key).await?;
    Ok(Json(json!({
        "user": user,
        "csrf_token": laravel::session::csrf_token()?,
    })))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout().await?;
    Ok(Json(json!({
        "ok": true,
        "csrf_token": laravel::session::csrf_token()?,
    })))
}
