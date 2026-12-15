use crate::models::{House, HouseMembership, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct MembershipInput {
    #[validate(required, exists(User::id))]
    user_id: u64,
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let memberships = HouseMembership::query()
        .filter(HouseMembership::house_id.eq(house.id))
        .get()
        .await?;
    Ok(Json(json!({ "memberships": memberships })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<MembershipInput>,
) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    if HouseMembership::query()
        .filter(HouseMembership::house_id.eq(house.id) & HouseMembership::user_id.eq(form.user_id))
        .exists()
        .await?
    {
        laravel::validation::invalid!(user_id => "El usuario ya está asignado a esta casa.");
    }
    let membership = create!(HouseMembership {
        house_id: house.id,
        user_id: form.user_id
    })
    .await?;
    Ok(Json(json!({ "membership": membership })))
}

pub async fn destroy(
    auth: Authenticated<User>,
    house: House,
    membership: HouseMembership,
) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    if membership.house_id != house.id {
        return Err(laravel::abort(404));
    }
    membership.delete().await?;
    Ok(Json(json!({ "deleted": true })))
}
