use super::currency_settings;
use crate::models::{Country, House, HouseMembership, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct NewHouse {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, min_length(3), max_length(3))]
    currency: String,
    country_code: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct HouseProfile {
    occupants: Option<i32>,
    #[validate(max_length(200))]
    location_label: Option<String>,
    country_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let memberships = HouseMembership::query()
        .filter(HouseMembership::user_id.eq(auth.id))
        .get()
        .await?;
    let ids: Vec<u64> = memberships.iter().map(|m| m.house_id).collect();
    let houses = House::query()
        .filter(House::id.is_in(ids))
        .order_by(House::name.asc())
        .get()
        .await?;
    let mut items = Vec::with_capacity(houses.len());
    for house in houses {
        let mut item = currency_settings::house_json(&house).await?;
        item["is_owner"] = json!(house.owner_user_id == Some(auth.id));
        items.push(item);
    }
    Ok(Json(json!({ "houses": items })))
}

pub async fn store(auth: Authenticated<User>, Valid(form): Valid<NewHouse>) -> laravel::Result<Json<Value>> {
    let country_code = form
        .country_code
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_ascii_uppercase);
    let currency = if let Some(code) = &country_code {
        let country = Country::query()
            .filter(Country::code.eq(code))
            .first()
            .await?
            .or_abort(422)?;
        country.local_currency.unwrap_or_else(|| form.currency.to_uppercase())
    } else {
        form.currency.to_uppercase()
    };
    if !currency.bytes().all(|c| c.is_ascii_uppercase()) {
        laravel::validation::invalid!(currency => "Usa un código de moneda de tres letras.");
    }
    if !currency_settings::currency_registered(&currency).await? {
        laravel::validation::invalid!(currency => "La moneda no está registrada en Nomencladores → Monedas.");
    }
    laravel::db::transaction(async |_| {
        let house = create!(House {
            name: &form.name,
            owner_user_id: Some(auth.id),
            currency: &currency,
            country_code: country_code.as_deref()
        })
        .await?;
        create!(HouseMembership { house_id: house.id, user_id: auth.id }).await?;
        Ok(Json(json!({ "house": currency_settings::house_json(&house).await? })))
    }).await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<HouseProfile>) -> laravel::Result<Json<Value>> {
    let mut house: House = form.request().model("house").await?;
    authorize(&auth, &house).await?;
    if form.occupants.is_some_and(|count| !(1..=100).contains(&count)) {
        laravel::validation::invalid!(occupants => "Introduce entre 1 y 100 habitantes, o deja el campo vacío.");
    }
    if form.latitude.is_some() != form.longitude.is_some() {
        laravel::validation::invalid!(latitude => "Indica latitud y longitud juntas.");
    }
    if form
        .latitude
        .is_some_and(|value| !value.is_finite() || !(-90.0..=90.0).contains(&value))
    {
        laravel::validation::invalid!(latitude => "Introduce una latitud entre -90 y 90.");
    }
    if form
        .longitude
        .is_some_and(|value| !value.is_finite() || !(-180.0..=180.0).contains(&value))
    {
        laravel::validation::invalid!(longitude => "Introduce una longitud entre -180 y 180.");
    }
    let country_code = form
        .country_code
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_uppercase);
    if let Some(code) = country_code.as_deref() {
        if !Country::query().filter(Country::code.eq(code)).exists().await? {
            laravel::validation::invalid!(country_code => "Selecciona un país válido.");
        }
    }
    let location_label = form
        .location_label
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    update!(house {
        occupants: form.occupants,
        location_label,
        country_code,
        latitude: form.latitude,
        longitude: form.longitude
    })
    .await?;
    Ok(Json(json!({ "house": currency_settings::house_json(&house).await? })))
}

pub async fn destroy(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    authorize_owner(&auth, &house).await?;
    let house_id = house.id;
    laravel::db::transaction(async |_| {
        // Remove restrictive payment links before deleting their parent records.
        laravel::db::query!("DELETE FROM loan_payments WHERE loan_id IN (SELECT id FROM loans WHERE house_id={house_id})").statement().await?;
        laravel::db::query!("DELETE FROM debt_payments WHERE debt_id IN (SELECT id FROM debts WHERE house_id={house_id})").statement().await?;
        laravel::db::query!("DELETE FROM financing_payments WHERE financing_id IN (SELECT id FROM financings WHERE house_id={house_id})").statement().await?;
        laravel::db::query!("DELETE FROM loans WHERE house_id={house_id}").statement().await?;
        laravel::db::query!("DELETE FROM debts WHERE house_id={house_id}").statement().await?;
        laravel::db::query!("DELETE FROM financings WHERE house_id={house_id}").statement().await?;
        House::find_or_fail(house_id).await?.delete().await?;
        Ok(Json(json!({ "deleted": true, "house_id": house_id })))
    }).await
}

pub async fn authorize(user: &User, house: &House) -> laravel::Result<()> {
    if !HouseMembership::query()
            .filter(HouseMembership::house_id.eq(house.id) & HouseMembership::user_id.eq(user.id))
            .exists()
            .await?
    {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn authorize_owner(user: &User, house: &House) -> laravel::Result<()> {
    if house.owner_user_id != Some(user.id) {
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
