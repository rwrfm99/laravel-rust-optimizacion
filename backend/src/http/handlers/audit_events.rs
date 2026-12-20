use crate::models::{AuditEvent, User, UserPolicy};
use laravel::auth::{Authenticated, Authorizable};
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let users = User::query().get().await?;
    let events = AuditEvent::query().order_by(AuditEvent::id.desc()).limit(500).get().await?
        .into_iter().map(|event| {
            let name = users.iter().find(|user| user.id == event.user_id).map(|user| user.name.as_str());
            let mut value = json!(event);
            value["user_name"] = json!(name);
            value
        }).collect::<Vec<_>>();
    Ok(Json(json!({ "events": events })))
}
