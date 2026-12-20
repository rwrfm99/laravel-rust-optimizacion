use crate::models::User;
use laravel::auth::Auth;
use laravel::db::{self, values};
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn audit(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user_id = auth.user().await?.map(|user| user.id);
    let method = request.method().to_string();
    let submitted_fields = safe_fields(&method, request.path(), request.content().map(|bytes| &**bytes));
    let action = request.path().split('/').filter(|part| matches!(*part,
        "api" | "houses" | "transactions" | "budgets" | "loans" | "debts" | "financings" | "payments" | "banking" | "devices" | "sms" | "events" | "balances" | "account" | "confirm" | "dismiss" | "categories" | "elements" | "users" | "invitations" | "memberships" | "plan-lines" | "admin" | "backups" | "restore" | "download" | "profile" | "currency-settings" | "exchange-rates" | "countries" | "currencies" | "status" | "session" | "bank-accounts"
    )).collect::<Vec<_>>().join("/");
    let response = next.run(request).await;
    if let Some(user_id) = user_id && matches!(method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE") {
        let status = i32::from(response.status().as_u16());
        let now = laravel::now();
        if let Err(error) = db::table("audit_events").insert(values! { user_id: user_id, method: &method, route: &action, status: status, submitted_fields: submitted_fields.as_deref(), created_at: &now, updated_at: &now }).await {
            tracing::error!(error = %error, "No se pudo guardar auditoría");
        }
    }
    Ok(response)
}

fn safe_fields(method: &str, path: &str, body: Option<&[u8]>) -> Option<String> {
    if !matches!(method, "POST" | "PUT" | "PATCH") { return None; }
    let parts: Vec<_> = path.trim_matches('/').split('/').collect();
    let allowed: &[&str] = match parts.as_slice() {
        ["api", "houses", id, "transactions"] | ["api", "houses", id, "transactions", _] if id.parse::<u64>().is_ok() => &["kind", "category", "element_key", "amount_cents", "occurred_on"],
        ["api", "houses", id, "budgets"] | ["api", "houses", id, "budgets", _] if id.parse::<u64>().is_ok() => &["category", "month", "limit_cents"],
        _ => return None,
    };
    let object: serde_json::Value = serde_json::from_slice(body?).ok()?;
    let object = object.as_object()?;
    let fields: Vec<_> = allowed.iter().copied().filter(|name| object.contains_key(*name)).collect();
    if fields.is_empty() { None } else { Some(fields.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::safe_fields;

    #[test]
    fn captures_only_allowlisted_field_names_without_values() {
        let body = br#"{"kind":"secret-value","amount_cents":42,"password":"secret"}"#;
        assert_eq!(safe_fields("POST", "/api/houses/1/transactions", Some(body)).as_deref(), Some("kind, amount_cents"));
        assert_eq!(safe_fields("POST", "/api/admin/backups/restore", Some(body)), None);
        assert_eq!(safe_fields("POST", "/api/houses/1/transactions/2/payments", Some(body)), None);
        assert_eq!(safe_fields("DELETE", "/api/houses/1/transactions/2", Some(body)), None);
    }
}
