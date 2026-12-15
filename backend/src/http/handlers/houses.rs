use crate::models::{House, HouseMembership, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewHouse {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, min_length(3), max_length(3))]
    currency: String,
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let houses = if auth.role == "admin" {
        House::query().order_by(House::name.asc()).get().await?
    } else {
        let memberships = HouseMembership::query()
            .filter(HouseMembership::user_id.eq(auth.id))
            .get()
            .await?;
        let ids: Vec<u64> = memberships.iter().map(|m| m.house_id).collect();
        House::query()
            .filter(House::id.is_in(ids))
            .order_by(House::name.asc())
            .get()
            .await?
    };
    Ok(Json(json!({ "houses": houses })))
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewHouse>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let currency = form.currency.to_uppercase();
    if !currency.bytes().all(|c| c.is_ascii_uppercase()) {
        laravel::validation::invalid!(currency => "Usa un código de moneda de tres letras.");
    }
    let house = create!(House {
        name: &form.name,
        currency: &currency
    })
    .await?;
    Ok(Json(json!({ "house": house })))
}

pub async fn authorize(user: &User, house: &House) -> laravel::Result<()> {
    if user.role != "admin"
        && !HouseMembership::query()
            .filter(HouseMembership::house_id.eq(house.id) & HouseMembership::user_id.eq(user.id))
            .exists()
            .await?
    {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn authorize_request(request: &Request) -> laravel::Result<bool> {
    let Some(user) = request.user::<User>().await? else {
        return Ok(false);
    };
    let house: House = request.model("house").await?;
    authorize(&user, &house).await?;
    Ok(true)
}
