use crate::http::handlers::{catalog, houses};
use crate::models::{Debt, DebtPayment, House, Transaction, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest, ValidatesRequest};
use serde_json::{Value, json};
use std::collections::HashMap;

#[laravel::input]
pub struct NewDebt {
    #[validate(required, max_length(150))]
    creditor: String,
    #[validate(required, date, today_or_before)]
    occurred_on: String,
    #[validate(date)]
    due_on: Option<String>,
    #[validate(max_length(500))]
    notes: Option<String>,
    amount_cents: i64,
    monthly_payment_cents: Option<i64>,
    #[validate(max_length(10))]
    kind: Option<String>,
    #[validate(max_length(150))]
    description: Option<String>,
    #[validate(max_length(80))]
    category_key: Option<String>,
    #[validate(max_length(80))]
    element_key: Option<String>,
}

impl ValidatesRequest for NewDebt {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

#[laravel::input]
pub struct DebtDetails {
    #[validate(required, max_length(150))]
    creditor: String,
    #[validate(date)]
    due_on: Option<String>,
    #[validate(max_length(500))]
    notes: Option<String>,
    monthly_payment_cents: Sometimes<Option<i64>>,
}

impl ValidatesRequest for DebtDetails {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let debts = Debt::query()
        .filter(Debt::house_id.eq(house.id))
        .order_by(Debt::occurred_on.desc())
        .order_by(Debt::id.desc())
        .get()
        .await?;
    let ids: Vec<_> = debts.iter().map(|debt| debt.id).collect();
    let payments = DebtPayment::query()
        .filter(DebtPayment::debt_id.is_in(ids))
        .order_by(DebtPayment::paid_on.asc())
        .order_by(DebtPayment::id.asc())
        .get()
        .await?;
    let mut by_debt: HashMap<u64, Vec<DebtPayment>> = HashMap::new();
    for payment in payments {
        by_debt.entry(payment.debt_id).or_default().push(payment);
    }
    let mut result = Vec::with_capacity(debts.len());
    for debt in debts {
        let payments = by_debt.remove(&debt.id).unwrap_or_default();
        let paid: i64 = payments.iter().map(|p| p.amount_cents).sum();
        let mut item = json!(debt);
        item["paid_cents"] = json!(paid);
        item["remaining_cents"] = json!(debt.amount_cents - paid);
        item["payments"] = json!(payments);
        result.push(item);
    }
    Ok(Json(json!({ "debts": result })))
}

pub async fn store(
    auth: Authenticated<User>,
    house: House,
    Valid(form): Valid<NewDebt>,
) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    validate_details(&form.creditor, &form.occurred_on, form.due_on.as_deref())?;
    validate_monthly(form.monthly_payment_cents)?;
    if !(1..=100_000_000_000).contains(&form.amount_cents) {
        laravel::validation::invalid!(amount_cents => "Introduce un importe válido.");
    }
    db::transaction(async |_| {
        let income = record_income(&form, house.id, auth.id).await?;
        let debt = create!(Debt {
            house_id: house.id,
            transaction_id: income.as_ref().map(|item| item.id),
            creditor: form.creditor.trim(),
            occurred_on: &form.occurred_on,
            due_on: form.due_on.as_deref(),
            notes: form.notes.as_deref(),
            amount_cents: form.amount_cents,
            monthly_payment_cents: form.monthly_payment_cents,
            currency: &house.currency,
        })
        .await?;
        let transaction = income.map(|item| linked_transaction(&item, debt.id));
        Ok(Json(json!({ "debt": debt, "transaction": transaction })))
    })
    .await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<DebtDetails>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let mut debt = lock_debt(&auth, form.request()).await?;
        validate_details(&form.creditor, &debt.occurred_on, form.due_on.as_deref())?;
        let monthly_payment_cents = match form.monthly_payment_cents {
            Sometimes::Missing => debt.monthly_payment_cents,
            Sometimes::Present(value) => value,
        };
        validate_monthly(monthly_payment_cents)?;
        update!(debt {
            creditor: form.creditor.trim(),
            due_on: form.due_on.as_deref(),
            notes: form.notes.as_deref(),
            monthly_payment_cents,
        })
        .await?;
        Ok(Json(json!({ "debt": debt })))
    })
    .await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let debt = lock_debt(&auth, &request).await?;
        debt.delete().await?;
        Ok(Json(json!({ "deleted": true })))
    })
    .await
}

pub(super) async fn lock_debt(user: &User, request: &Request) -> laravel::Result<Debt> {
    let house: House = request.model("house").await?;
    houses::authorize(user, &house).await?;
    let house_id = house.id;
    let id: u64 = request.route("debt").and_then(|id| id.parse().ok()).or_abort(404)?;
    db::query!("SELECT * FROM debts WHERE house_id = {house_id} AND id = {id} FOR UPDATE")
        .select_one_as::<Debt>()
        .await?
        .or_abort(404)
}

fn validate_details(creditor: &str, occurred_on: &str, due_on: Option<&str>) -> laravel::Result<()> {
    if creditor.trim().is_empty() {
        laravel::validation::invalid!(creditor => "Indica a quién le debes dinero.");
    }
    if occurred_on.starts_with("0000") {
        laravel::validation::invalid!(occurred_on => "Introduce una fecha válida.");
    }
    if due_on.is_some_and(|date| date < occurred_on) {
        laravel::validation::invalid!(due_on => "El vencimiento no puede ser anterior al inicio de la deuda.");
    }
    Ok(())
}

fn validate_monthly(amount: Option<i64>) -> laravel::Result<()> {
    if amount.is_some_and(|value| !(1..=100_000_000_000).contains(&value)) {
        laravel::validation::invalid!(monthly_payment_cents => "Introduce una cuota mensual válida.");
    }
    Ok(())
}

async fn record_income(form: &NewDebt, house_id: u64, user_id: u64) -> laravel::Result<Option<Transaction>> {
    if form.kind.is_none() && form.description.is_none() && form.category_key.is_none() && form.element_key.is_none() {
        return Ok(None);
    }
    if form.kind.as_deref() != Some("income") {
        laravel::validation::invalid!(kind => "El dinero recibido debe registrarse como ingreso.");
    }
    let Some(description) = form.description.as_deref().filter(|text| !text.trim().is_empty()) else {
        laravel::validation::invalid!(description => "Introduce una descripción para el ingreso.");
    };
    let (Some(category_key), Some(element_key)) = (form.category_key.as_deref(), form.element_key.as_deref()) else {
        laravel::validation::invalid!(element_key => "Selecciona una categoría y un elemento para el ingreso.");
    };
    let Some((category, _)) = catalog::resolve("income", category_key, element_key, user_id).await? else {
        laravel::validation::invalid!(element_key => "El elemento no pertenece a la categoría de ingreso.");
    };
    let income = create!(Transaction {
        house_id,
        user_id,
        kind: "income",
        description,
        category: &category.name,
        element_key: Some(element_key),
        amount_cents: form.amount_cents,
        occurred_on: &form.occurred_on,
    })
    .await?;
    Ok(Some(super::currency_settings::capture_base(income).await?))
}

pub(super) fn linked_transaction(transaction: &Transaction, debt_id: u64) -> Value {
    let mut item = json!(transaction);
    item["debt_id"] = json!(debt_id);
    item
}
