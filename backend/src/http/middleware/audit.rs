use crate::models::User;
use laravel::auth::Auth;
use laravel::db::{self, values};
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn audit(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user_id = auth.user().await?.map(|user| user.id);
    let method = request.method().to_string();
    let action = request.path().split('/').filter(|part| matches!(*part,
        "api" | "houses" | "transactions" | "budgets" | "loans" | "debts" | "financings" | "payments" | "banking" | "devices" | "sms" | "events" | "balances" | "account" | "confirm" | "dismiss" | "categories" | "elements" | "users" | "invitations" | "memberships" | "plan-lines" | "admin" | "backups" | "restore" | "download" | "profile" | "currency-settings" | "exchange-rates" | "countries" | "currencies" | "status" | "session" | "bank-accounts"
    )).collect::<Vec<_>>().join("/");
    let response = next.run(request).await;
    if let Some(user_id) = user_id && matches!(method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE") {
        let status = i32::from(response.status().as_u16());
        let now = laravel::now();
        if let Err(error) = db::table("audit_events").insert(values! { user_id: user_id, method: &method, route: &action, status: status, created_at: &now, updated_at: &now }).await {
            tracing::error!(error = %error, "No se pudo guardar auditoría");
        }
    }
    Ok(response)
}
