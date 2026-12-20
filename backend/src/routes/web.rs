use crate::http::guards::BankingDeviceTokens;
use crate::http::handlers::{
    bank_accounts, banking_balances, banking_devices, banking_event_reviews, banking_sms_events, budgets, catalog, categories,
    countries, currencies, currency_settings, database_backups, database_restores, debt_payments, debts, elements, financing_payments, financings,
    house_memberships, houses, loan_payments, loans, plan_lines, sessions, transactions, users,
};
use laravel::auth::Authenticate;
use crate::http::middleware::audit::audit;
use laravel::http::middleware::{LimitBody, PreventRequestForgery, Throttle, Timeout};
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/api/session", sessions::show);
    route.post("/api/session", sessions::store);
    route
        .post("/api/register", users::register)
        .middleware(Throttle::per_minute(5).bucket("registration"));
    route
        .post("/api/banking/sms/events", banking_sms_events::store)
        .middleware(Authenticate::via::<BankingDeviceTokens>())
        .middleware(Throttle::per_minute(60).bucket("banking-ingest"))
        .without_middleware::<PreventRequestForgery>();
    route.middleware((Authenticate, audit)).group(|route| {
        route.get("/api/admin/audit-events", crate::http::handlers::audit_events::index);
        route.get("/api/admin/backups/download", database_backups::index)
            .middleware(Throttle::per_minute(2).bucket("database-backup"));
        route.post("/api/admin/backups/restore", database_restores::store)
            .middleware((LimitBody::megabytes(256), Timeout::none(), Throttle::per_minute(2).bucket("database-restore")));
        route.get("/api/houses/{house}/bank-accounts", bank_accounts::index);
        route.post("/api/houses/{house}/bank-accounts", bank_accounts::store);
        route.put("/api/houses/{house}/bank-accounts/{bank_account}", bank_accounts::update);
        route.delete("/api/houses/{house}/bank-accounts/{bank_account}", bank_accounts::destroy);
        route.get("/api/banking/devices", banking_devices::index);
        route.post("/api/banking/devices", banking_devices::store);
        route.delete("/api/banking/devices/{banking_device}", banking_devices::destroy);
        route.get("/api/banking/sms/events", banking_sms_events::index);
        route.get("/api/banking/sms/balances", banking_balances::index);
        route.post(
            "/api/banking/sms/events/{banking_sms_event}/confirm",
            banking_event_reviews::confirm,
        );
        route.post(
            "/api/banking/sms/events/{banking_sms_event}/account",
            banking_event_reviews::configure_fincimex_account,
        );
        route.post(
            "/api/banking/sms/events/{banking_sms_event}/dismiss",
            banking_event_reviews::dismiss,
        );
        route.delete("/api/session", sessions::destroy);
        route.get("/api/catalog", catalog::index);
        route.post("/api/categories", categories::store);
        route.delete("/api/categories/{category}", categories::destroy);
        route.post("/api/categories/{category}/elements", elements::store);
        route.delete("/api/categories/{category}/elements/{element}", elements::destroy);
        route.get("/api/countries", countries::index);
        route.get("/api/currencies", currencies::index);
        route.get("/api/houses", houses::index);
        route.post("/api/houses", houses::store);
        route.put("/api/houses/{house}/profile", houses::update);
        route.delete("/api/houses/{house}", houses::destroy);
        route.get("/api/houses/{house}/memberships", house_memberships::index);
        route.post("/api/houses/{house}/invitations/validate", house_memberships::validate_invitee);
        route
            .post("/api/houses/{house}/invitations", house_memberships::store)
            .middleware(Throttle::per_minute(5).bucket("house-invitations"));
        route.delete(
            "/api/houses/{house}/memberships/{membership}",
            house_memberships::destroy,
        );
        route.get("/api/invitations", house_memberships::invitations);
        route.post("/api/invitations/{house_invitation}/accept", house_memberships::accept);
        route.post("/api/invitations/{house_invitation}/decline", house_memberships::decline);
        route.get("/api/houses/{house}/transactions", transactions::index);
        route.put("/api/houses/{house}/currency-settings", currency_settings::update);
        route.get("/api/houses/{house}/exchange-rates", currency_settings::index);
        route.get(
            "/api/houses/{house}/exchange-rate-suggestions/{currency}",
            currency_settings::suggestion,
        );
        route.post("/api/houses/{house}/exchange-rates", currency_settings::store);
        route.post("/api/houses/{house}/transactions", transactions::store);
        route.put("/api/houses/{house}/transactions/{transaction}", transactions::update);
        route.delete("/api/houses/{house}/transactions/{transaction}", transactions::destroy);
        route.get("/api/houses/{house}/financings", financings::index);
        route.post("/api/houses/{house}/financings", financings::store);
        route.put("/api/houses/{house}/financings/{financing}", financings::update);
        route.delete("/api/houses/{house}/financings/{financing}", financings::destroy);
        route.post(
            "/api/houses/{house}/financings/{financing}/payments",
            financing_payments::store,
        );
        route.put(
            "/api/houses/{house}/financings/{financing}/payments/{payment}",
            financing_payments::update,
        );
        route.delete(
            "/api/houses/{house}/financings/{financing}/payments/{payment}",
            financing_payments::destroy,
        );
        route.get("/api/houses/{house}/loans", loans::index);
        route.post("/api/houses/{house}/loans", loans::store);
        route.put("/api/houses/{house}/loans/{loan}", loans::update);
        route.delete("/api/houses/{house}/loans/{loan}", loans::destroy);
        route.post("/api/houses/{house}/loans/{loan}/payments", loan_payments::store);
        route.put(
            "/api/houses/{house}/loans/{loan}/payments/{payment}",
            loan_payments::update,
        );
        route.delete(
            "/api/houses/{house}/loans/{loan}/payments/{payment}",
            loan_payments::destroy,
        );
        route.get("/api/houses/{house}/debts", debts::index);
        route.post("/api/houses/{house}/debts", debts::store);
        route.put("/api/houses/{house}/debts/{debt}", debts::update);
        route.delete("/api/houses/{house}/debts/{debt}", debts::destroy);
        route.post("/api/houses/{house}/debts/{debt}/payments", debt_payments::store);
        route.put(
            "/api/houses/{house}/debts/{debt}/payments/{payment}",
            debt_payments::update,
        );
        route.delete(
            "/api/houses/{house}/debts/{debt}/payments/{payment}",
            debt_payments::destroy,
        );
        route.get("/api/houses/{house}/budgets", budgets::index);
        route.post("/api/houses/{house}/budgets", budgets::store);
        route.get("/api/houses/{house}/plan-lines", plan_lines::index);
        route.post("/api/houses/{house}/plan-lines", plan_lines::store);
        route.post("/api/houses/{house}/plan-lines/copy", plan_lines::copy);
        route.put("/api/houses/{house}/plan-lines/{plan_line}", plan_lines::update);
        route.delete("/api/houses/{house}/plan-lines/{plan_line}", plan_lines::destroy);
        route.get("/api/users", users::index);
        route.patch("/api/users/{user}/status", users::update_status);
    });
    route.fallback(async || laravel::abort(404));
}
