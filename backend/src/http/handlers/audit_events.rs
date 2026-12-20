use crate::models::{AuditEvent, User, UserPolicy};
use laravel::auth::{Authenticated, Authorizable};
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let events = AuditEvent::query().order_by(AuditEvent::id.desc()).limit(500).get().await?;
    Ok(Json(json!({ "events": events })))
}
