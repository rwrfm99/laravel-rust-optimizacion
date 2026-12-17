use crate::http::handlers::houses;
use crate::models::{
    Currency, House, HouseCurrency, HouseExchangeRate, Transaction, TransactionEquivalent, User, UserPolicy,
};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

pub const SCALE: i64 = 100_000_000;

pub async fn suggestion(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let house: House = request.model("house").await?;
    houses::authorize(&auth, &house).await?;
    let currency = request.route("currency").unwrap_or_default().to_ascii_uppercase();
    if !currency_registered(&currency).await?
        || currency == house.currency
        || !currencies(&house).await?.contains(&currency)
    {
        laravel::validation::invalid!(currency => "Selecciona una moneda secundaria habilitada.");
    }
    if house.country_code.as_deref() == Some("CU") {
        if house.currency != "CUP" || !["USD", "EUR"].contains(&currency.as_str()) {
            laravel::validation::invalid!(currency => "elTOQUE requiere CUP como moneda base y USD o EUR como secundaria.");
        }
        let app_config = laravel::config();
        let config = app_config.section::<crate::config::services::ElToque>();
        let token = config
            .api_key
            .as_deref()
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| laravel::abort(503))?;
        let response = laravel::http::client::get("https://tasas.eltoque.com/v1/trmi")
            .token(token.trim())
            .await
            .map_err(|_| laravel::abort(502))?;
        if response.status() == 401 {
            laravel::validation::invalid!(currency => "elTOQUE rechazó la credencial configurada en el servidor.");
        }
        if !response.successful() {
            return Err(laravel::abort(502));
        }
        let data: Value = response.json().map_err(|_| laravel::abort(502))?;
        // elTOQUE devuelve el euro bajo la clave "ECU".
        let eltoque_key = if currency == "EUR" { "ECU" } else { &currency };
        let rate = data["tasas"][eltoque_key]
            .as_f64()
            .filter(|v| v.is_finite() && *v > 0.0)
            .ok_or_else(|| laravel::abort(502))?;
        let scaled = (rate * SCALE as f64).round();
        if !(1.0..=100_000_000_000_000.0).contains(&scaled) {
            return Err(laravel::abort(502));
        }
        let date = data["date"]
            .as_str()
            .filter(|v| v.len() == 10 && v.as_bytes()[4] == b'-' && v.as_bytes()[7] == b'-')
            .ok_or_else(|| laravel::abort(502))?;
        return Ok(Json(
            json!({ "suggestion": { "currency": currency, "base": "CUP", "rate_scaled": scaled as i64, "effective_on": date, "source": "elTOQUE" } }),
        ));
    }
    if currency == "CUP" || house.currency == "CUP" {
        laravel::validation::invalid!(currency => "Para esta ubicación no hay un proveedor configurado para CUP.");
    }
    let url = format!("https://api.frankfurter.dev/v2/rate/{currency}/{}", house.currency);
    let response = laravel::http::client::get(&url)
        .await
        .map_err(|_| laravel::abort(502))?;
    if !response.successful() {
        return Err(laravel::abort(502));
    }
    let data: Value = response.json().map_err(|_| laravel::abort(502))?;
    let rate = data["rate"]
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or_else(|| laravel::abort(502))?;
    let scaled = (rate * SCALE as f64).round();
    if data["base"].as_str() != Some(currency.as_str())
        || data["quote"].as_str() != Some(house.currency.as_str())
        || !(1.0..=100_000_000_000_000.0).contains(&scaled)
    {
        return Err(laravel::abort(502));
    }
    let date = data["date"]
        .as_str()
        .filter(|v| v.len() == 10)
        .ok_or_else(|| laravel::abort(502))?;
    Ok(Json(
        json!({ "suggestion": { "currency": currency, "base": house.currency, "rate_scaled": scaled as i64, "effective_on": date, "source": "Frankfurter" } }),
    ))
}

#[laravel::input]
pub struct SettingsInput {
    multicurrency: bool,
    currencies: Vec<String>,
}
impl ValidatesRequest for SettingsInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

#[laravel::input]
pub struct RateInput {
    #[validate(required, min_length(3), max_length(3))]
    currency: String,
    #[validate(required, date, today_or_before)]
    effective_on: String,
    rate_scaled: i64,
}
impl ValidatesRequest for RateInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn currencies(house: &House) -> laravel::Result<Vec<String>> {
    let entries = HouseCurrency::query()
        .filter(HouseCurrency::house_id.eq(house.id))
        .order_by(HouseCurrency::currency.asc())
        .get()
        .await?;
    let mut result: Vec<_> = entries.into_iter().map(|e| e.currency).collect();
    if !result.contains(&house.currency) {
        result.push(house.currency.clone());
    }
    result.sort();
    Ok(result)
}

pub async fn house_json(house: &House) -> laravel::Result<Value> {
    let mut result = json!(house);
    result["multicurrency"] = json!(house.multicurrency.unwrap_or(false));
    result["currencies"] = json!(currencies(house).await?);
    Ok(result)
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<SettingsInput>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let house: House = form.request().model("house").await?;
    houses::authorize(&auth, &house).await?;
    let mut selected: Vec<String> = form.currencies.iter().map(|v| v.trim().to_ascii_uppercase()).collect();
    selected.sort();
    selected.dedup();
    let mut unregistered = false;
    for item in &selected {
        if item != &house.currency && !currency_registered(item).await? {
            unregistered = true;
        }
    }
    if selected.len() > 4 || unregistered || !selected.contains(&house.currency) {
        laravel::validation::invalid!(currencies => "Incluye la moneda base y selecciona monedas registradas en el nomenclador de monedas.");
    }
    if form.multicurrency && selected.len() < 2 {
        laravel::validation::invalid!(currencies => "Selecciona al menos dos monedas.");
    }
    if form.multicurrency && !currency_registered(&house.currency).await? {
        laravel::validation::invalid!(currencies => "El modo multimoneda requiere una moneda base registrada en el nomenclador de monedas.");
    }
    let id = house.id;
    let multicurrency = form.multicurrency;
    db::transaction(async |_| {
        lock_house(id).await?;
        db::query!("UPDATE houses SET multicurrency = {multicurrency} WHERE id = {id}")
            .statement()
            .await?;
        for item in HouseCurrency::query()
            .filter(HouseCurrency::house_id.eq(id))
            .get()
            .await?
        {
            item.delete().await?;
        }
        for currency in &selected {
            create!(HouseCurrency { house_id: id, currency }).await?;
        }
        let house = House::query().filter(House::id.eq(id)).first().await?.or_abort(404)?;
        Ok(Json(json!({ "house": house_json(&house).await? })))
    })
    .await
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let rates = HouseExchangeRate::query()
        .filter(HouseExchangeRate::house_id.eq(house.id))
        .order_by(HouseExchangeRate::effective_on.desc())
        .get()
        .await?;
    Ok(Json(json!({ "rates": rates })))
}

pub async fn store(auth: Authenticated<User>, form: ValidRequest<RateInput>) -> laravel::Result<Json<Value>> {
    auth.authorize(UserPolicy::administer, ()).await?;
    let house: House = form.request().model("house").await?;
    houses::authorize(&auth, &house).await?;
    let currency = form.currency.trim().to_ascii_uppercase();
    if !currency_registered(&currency).await?
        || currency == house.currency
        || !currencies(&house).await?.contains(&currency)
    {
        laravel::validation::invalid!(currency => "Selecciona una moneda secundaria habilitada para esta casa.");
    }
    if !(1..=100_000_000_000_000i64).contains(&form.rate_scaled) {
        laravel::validation::invalid!(rate_scaled => "Introduce una tasa positiva válida.");
    }
    let house_id = house.id;
    let effective_on = &form.effective_on;
    db::transaction(async |_| {
        let current = lock_house(house_id).await?;
        if !currencies(&current).await?.contains(&currency) {
            laravel::validation::invalid!(currency => "La moneda ya no está habilitada.");
        }
        let existing = HouseExchangeRate::query()
            .filter(
                HouseExchangeRate::house_id.eq(house_id)
                    & HouseExchangeRate::currency.eq(&currency)
                    & HouseExchangeRate::effective_on.eq(effective_on),
            )
            .first()
            .await?;
        let rate = if let Some(mut rate) = existing {
            update!(rate {
                rate_scaled: form.rate_scaled
            })
            .await?;
            rate
        } else {
            create!(HouseExchangeRate {
                house_id,
                currency: &currency,
                effective_on,
                rate_scaled: form.rate_scaled
            })
            .await?
        };
        Ok(Json(json!({ "rate": rate })))
    })
    .await
}

pub async fn currency_registered(value: &str) -> laravel::Result<bool> {
    Currency::query().filter(Currency::code.eq(value)).exists().await
}

pub async fn lock_house(id: u64) -> laravel::Result<House> {
    db::query!("SELECT * FROM houses WHERE id = {id} FOR UPDATE")
        .select_one_as::<House>()
        .await?
        .or_abort(404)
}

pub async fn effective_rate(house: &House, currency: &str, date: &str) -> laravel::Result<Option<(i64, String)>> {
    if currency == house.currency {
        return Ok(Some((SCALE, date.to_string())));
    }
    let result = HouseExchangeRate::query()
        .filter(
            HouseExchangeRate::house_id.eq(house.id)
                & HouseExchangeRate::currency.eq(currency)
                & HouseExchangeRate::effective_on.le(date),
        )
        .order_by(HouseExchangeRate::effective_on.desc())
        .first()
        .await?;
    Ok(result.map(|rate| (rate.rate_scaled, rate.effective_on)))
}

pub struct Quote {
    pub original_currency: String,
    pub original_amount: i64,
    pub base_amount: i64,
    pub rate: i64,
    pub rate_on: String,
    pub equivalents: Vec<(String, i64, i64, String)>,
}

pub async fn quote(
    house: &House,
    currency: &str,
    amount: i64,
    date: &str,
    enforce_enabled: bool,
) -> laravel::Result<Quote> {
    let selected = currencies(house).await?;
    if (currency != house.currency && !currency_registered(currency).await?)
        || (enforce_enabled
            && (!selected.iter().any(|c| c == currency)
                || (currency != house.currency && !house.multicurrency.unwrap_or(false))))
    {
        laravel::validation::invalid!(currency => "Selecciona una moneda habilitada para esta casa.");
    }
    let Some((rate, rate_on)) = effective_rate(house, currency, date).await? else {
        laravel::validation::invalid!(currency => "No hay tasa registrada para esta moneda en la fecha del movimiento.");
    };
    let convert = |numerator: i128, denominator: i128| -> Option<i64> {
        let rounded = numerator.checked_add(denominator / 2)?.checked_div(denominator)?;
        if !(1..=100_000_000_000i128).contains(&rounded) {
            return None;
        }
        i64::try_from(rounded).ok()
    };
    let Some(base_amount) = convert(i128::from(amount) * i128::from(rate), i128::from(SCALE)) else {
        laravel::validation::invalid!(amount_cents => "El importe convertido está fuera del rango permitido.");
    };
    let mut equivalents = Vec::new();
    let available = if house.multicurrency.unwrap_or(false) {
        selected
    } else {
        vec![house.currency.clone()]
    };
    for target in available {
        if let Some((target_rate, target_date)) = effective_rate(house, &target, date).await? {
            if let Some(converted) = convert(i128::from(amount) * i128::from(rate), i128::from(target_rate)) {
                equivalents.push((target, converted, target_rate, target_date));
            }
        }
    }
    if !equivalents.iter().any(|(target, _, _, _)| target == currency) {
        equivalents.push((currency.to_string(), amount, rate, rate_on.clone()));
    }
    Ok(Quote {
        original_currency: currency.to_string(),
        original_amount: amount,
        base_amount,
        rate,
        rate_on,
        equivalents,
    })
}

pub async fn save_equivalents(transaction: &Transaction, quote: &Quote) -> laravel::Result<()> {
    for item in TransactionEquivalent::query()
        .filter(TransactionEquivalent::transaction_id.eq(transaction.id))
        .get()
        .await?
    {
        item.delete().await?;
    }
    for (currency, amount_cents, rate_scaled, effective_on) in &quote.equivalents {
        create!(TransactionEquivalent {
            transaction_id: transaction.id,
            currency,
            amount_cents: *amount_cents,
            rate_scaled: *rate_scaled,
            effective_on
        })
        .await?;
    }
    Ok(())
}

pub async fn capture_base(mut transaction: Transaction) -> laravel::Result<Transaction> {
    let house = lock_house(transaction.house_id).await?;
    let quote = quote(
        &house,
        &house.currency,
        transaction.amount_cents,
        &transaction.occurred_on,
        true,
    )
    .await?;
    let currency = quote.original_currency.as_str();
    let original_amount = quote.original_amount;
    let rate = quote.rate;
    let rate_on = quote.rate_on.as_str();
    update!(transaction {
        original_currency: Some(currency),
        original_amount_cents: Some(original_amount),
        exchange_rate_scaled: Some(rate),
        exchange_rate_on: Some(rate_on)
    })
    .await?;
    save_equivalents(&transaction, &quote).await?;
    Ok(transaction)
}

pub async fn movement_json(transaction: &Transaction, house: &House) -> laravel::Result<Value> {
    let mut value = json!(transaction);
    if transaction.original_currency.is_none() {
        value["original_currency"] = json!(house.currency);
    }
    if transaction.original_amount_cents.is_none() {
        value["original_amount_cents"] = json!(transaction.amount_cents);
    }
    let entries = TransactionEquivalent::query()
        .filter(TransactionEquivalent::transaction_id.eq(transaction.id))
        .get()
        .await?;
    if entries.is_empty() {
        value["equivalents"] = json!([{ "currency": transaction.original_currency.as_deref().unwrap_or(&house.currency), "amount_cents": transaction.original_amount_cents.unwrap_or(transaction.amount_cents), "rate_scaled": transaction.exchange_rate_scaled.unwrap_or(SCALE), "effective_on": transaction.exchange_rate_on.as_deref().unwrap_or(&transaction.occurred_on) }]);
    } else {
        value["equivalents"] = json!(entries);
    }
    Ok(value)
}
