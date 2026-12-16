use crate::http::handlers::{
    budgets, catalog, categories, countries, elements, house_memberships, houses, plan_lines, roles, sessions,
    transactions, users, loans, loan_payments,
};
use laravel::auth::Authenticate;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/api/session", sessions::show);
    route.post("/api/session", sessions::store);
    route.middleware(Authenticate).group(|route| {
        route.delete("/api/session", sessions::destroy);
        route.get("/api/catalog", catalog::index);
        route.post("/api/categories", categories::store);
        route.post("/api/categories/{category}/elements", elements::store);
        route.get("/api/countries", countries::index);
        route.put("/api/countries/{country}", countries::update);
        route.get("/api/houses", houses::index);
        route.post("/api/houses", houses::store);
        route.put("/api/houses/{house}/profile", houses::update);
        route.get("/api/houses/{house}/memberships", house_memberships::index);
        route.post("/api/houses/{house}/memberships", house_memberships::store);
        route.delete(
            "/api/houses/{house}/memberships/{house_membership}",
            house_memberships::destroy,
        );
        route.get("/api/houses/{house}/transactions", transactions::index);
        route.post("/api/houses/{house}/transactions", transactions::store);
        route.put("/api/houses/{house}/transactions/{transaction}", transactions::update);
        route.delete("/api/houses/{house}/transactions/{transaction}", transactions::destroy);
        route.get("/api/houses/{house}/loans", loans::index);
        route.post("/api/houses/{house}/loans", loans::store);
        route.put("/api/houses/{house}/loans/{loan}", loans::update);
        route.delete("/api/houses/{house}/loans/{loan}", loans::destroy);
        route.post("/api/houses/{house}/loans/{loan}/payments", loan_payments::store);
        route.get("/api/houses/{house}/budgets", budgets::index);
        route.post("/api/houses/{house}/budgets", budgets::store);
        route.get("/api/houses/{house}/plan-lines", plan_lines::index);
        route.post("/api/houses/{house}/plan-lines", plan_lines::store);
        route.put("/api/houses/{house}/plan-lines/{plan_line}", plan_lines::update);
        route.delete("/api/houses/{house}/plan-lines/{plan_line}", plan_lines::destroy);
        route.get("/api/users", users::index);
        route.post("/api/users", users::store);
        route.put("/api/users/{user}/role", users::update);
        route.get("/api/roles", roles::index);
        route.post("/api/roles", roles::store);
    });
    route.fallback(async || laravel::abort(404));
}
