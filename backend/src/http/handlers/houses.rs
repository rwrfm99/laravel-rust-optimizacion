use crate::models::{House, HouseMembership, User, UserPolicy};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct NewHouse {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, min_length(3), max_length(3))]
    currency: String,
}

#[laravel::input]
#[validate(authorize(UserPolicy::administer))]
pub struct HouseProfile {
    occupants: Option<i32>,
    #[validate(max_length(200))]
    location_label: Option<String>,
    country_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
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

pub async fn update(auth: Authenticated<User>, form: ValidRequest<HouseProfile>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let mut house: House = form.request().model("house").await?;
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
    if country_code.as_deref().is_some_and(|code| !valid_country_code(code)) {
        laravel::validation::invalid!(country_code => "Usa un código de país ISO 3166-1 alfa-2 válido.");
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
    Ok(Json(json!({ "house": house })))
}

fn valid_country_code(code: &str) -> bool {
    const CODES: &str = "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW";
    CODES.split_ascii_whitespace().any(|candidate| candidate == code)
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
