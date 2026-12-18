use crate::http::handlers::{catalog, houses};
use crate::models::{Financing, FinancingPayment, House, Transaction, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};
use std::collections::HashMap;

#[laravel::input]
pub struct NewFinancing {
    #[validate(required, max_length(150))]
    description: String,
    #[validate(required, max_length(150))]
    creditor: String,
    #[validate(required, max_length(10))]
    item_kind: String,
    #[validate(required, max_length(80))]
    category_key: String,
    #[validate(required, max_length(80))]
    element_key: String,
    #[validate(required, date, today_or_before)]
    occurred_on: String,
    #[validate(date)]
    due_on: Option<String>,
    #[validate(max_length(500))]
    notes: Option<String>,
    amount_cents: i64,
    monthly_payment_cents: Option<i64>,
}

impl ValidatesRequest for NewFinancing {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let items = Financing::query()
        .filter(Financing::house_id.eq(house.id))
        .order_by(Financing::occurred_on.desc())
        .order_by(Financing::id.desc())
        .get()
        .await?;
    let ids: Vec<_> = items.iter().map(|item| item.id).collect();
    let payments = FinancingPayment::query()
        .filter(FinancingPayment::financing_id.is_in(ids))
        .order_by(FinancingPayment::paid_on.asc())
        .order_by(FinancingPayment::id.asc())
        .get()
        .await?;
    let mut grouped: HashMap<u64, Vec<FinancingPayment>> = HashMap::new();
    for payment in payments {
        grouped.entry(payment.financing_id).or_default().push(payment);
    }
    let result: Vec<_> = items
        .into_iter()
        .map(|item| {
            let payments = grouped.remove(&item.id).unwrap_or_default();
            let paid: i64 = payments.iter().map(|payment| payment.amount_cents).sum();
            let mut value = json!(item);
            value["paid_cents"] = json!(paid);
            value["remaining_cents"] = json!(item.amount_cents - paid);
            value["payments"] = json!(payments);
            value
        })
        .collect();
    Ok(Json(json!({ "financings": result })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<NewFinancing>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    validate(&form, auth.id).await?;
    let financing = create!(Financing {
        house_id: house.id,
        description: form.description.trim(),
        creditor: form.creditor.trim(),
        item_kind: &form.item_kind,
        category_key: &form.category_key,
        element_key: &form.element_key,
        occurred_on: &form.occurred_on,
        due_on: form.due_on.as_deref(),
        notes: form.notes.as_deref(),
        amount_cents: form.amount_cents,
        monthly_payment_cents: form.monthly_payment_cents,
        currency: &house.currency,
    })
    .await?;
    Ok(Json(json!({ "financing": financing, "transaction": null })))
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<NewFinancing>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let mut financing = lock(&auth, form.request()).await?;
        ensure_no_payments(financing.id).await?;
        validate(&form, auth.id).await?;
        update!(financing {
            description: form.description.trim(),
            creditor: form.creditor.trim(),
            item_kind: &form.item_kind,
            category_key: &form.category_key,
            element_key: &form.element_key,
            occurred_on: &form.occurred_on,
            due_on: form.due_on.as_deref(),
            notes: form.notes.as_deref(),
            amount_cents: form.amount_cents,
            monthly_payment_cents: form.monthly_payment_cents,
        })
        .await?;
        Ok(Json(json!({ "financing": financing })))
    })
    .await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let financing = lock(&auth, &request).await?;
        ensure_no_payments(financing.id).await?;
        financing.delete().await?;
        Ok(Json(json!({ "deleted": true })))
    })
    .await
}

async fn ensure_no_payments(id: u64) -> laravel::Result<()> {
    if FinancingPayment::query()
        .filter(FinancingPayment::financing_id.eq(id))
        .exists()
        .await?
    {
        laravel::validation::invalid!(financing => "Primero corrige o elimina los pagos asociados a este financiamiento.");
    }
    Ok(())
}

async fn validate(form: &NewFinancing, owner_user_id: u64) -> laravel::Result<()> {
    if form.description.trim().is_empty() {
        laravel::validation::invalid!(description => "Describe el producto o servicio.");
    }
    if form.creditor.trim().is_empty() {
        laravel::validation::invalid!(creditor => "Introduce el proveedor o entidad.");
    }
    if !["product", "service"].contains(&form.item_kind.as_str()) {
        laravel::validation::invalid!(item_kind => "Selecciona producto o servicio.");
    }
    if catalog::resolve("expense", &form.category_key, &form.element_key, owner_user_id)
        .await?
        .is_none()
    {
        laravel::validation::invalid!(element_key => "Selecciona una categoría y elemento de gasto válidos.");
    }
    if !(1..=100_000_000_000).contains(&form.amount_cents) {
        laravel::validation::invalid!(amount_cents => "Introduce un importe válido.");
    }
    if form
        .monthly_payment_cents
        .is_some_and(|amount| !(1..=100_000_000_000).contains(&amount))
    {
        laravel::validation::invalid!(monthly_payment_cents => "Introduce una cuota válida.");
    }
    if form.occurred_on.starts_with("0000")
        || form
            .due_on
            .as_deref()
            .is_some_and(|date| date < form.occurred_on.as_str())
    {
        laravel::validation::invalid!(due_on => "El vencimiento no puede ser anterior al inicio.");
    }
    Ok(())
}

pub async fn lock(user: &User, request: &Request) -> laravel::Result<Financing> {
    let house: House = request.model("house").await?;
    houses::authorize(user, &house).await?;
    let house_id = house.id;
    let id: u64 = request
        .route("financing")
        .and_then(|id| id.parse().ok())
        .or_abort(404)?;
    db::query!("SELECT * FROM financings WHERE house_id = {house_id} AND id = {id} FOR UPDATE")
        .select_one_as::<Financing>()
        .await?
        .or_abort(404)
}

pub fn linked_transaction(transaction: &Transaction, id: u64) -> Value {
    let mut value = json!(transaction);
    value["financing_id"] = json!(id);
    value
}
