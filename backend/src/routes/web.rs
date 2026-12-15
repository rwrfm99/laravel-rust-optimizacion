use crate::http::handlers::{budgets, catalog, house_memberships, houses, roles, sessions, transactions, users};
use laravel::auth::Authenticate;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/api/session", sessions::show);
    route.post("/api/session", sessions::store);
    route.middleware(Authenticate).group(|route| {
        route.delete("/api/session", sessions::destroy);
        route.get("/api/catalog", catalog::index);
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
        route.get("/api/houses/{house}/budgets", budgets::index);
        route.post("/api/houses/{house}/budgets", budgets::store);
        route.get("/api/users", users::index);
        route.post("/api/users", users::store);
        route.put("/api/users/{user}/role", users::update);
        route.get("/api/roles", roles::index);
        route.post("/api/roles", roles::store);
    });
    route.fallback(async || laravel::abort(404));
}
