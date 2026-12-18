use crate::http::handlers::{catalog, financings, houses, payments};
use crate::models::{FinancingPayment, House, Transaction, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

#[laravel::input]
pub struct PaymentInput {
    amount_cents: i64,
    #[validate(required, date, today_or_before)]
    paid_on: String,
    #[validate(max_length(500))]
    notes: Option<String>,
}
impl ValidatesRequest for PaymentInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

pub async fn store(auth: Authenticated<User>, form: ValidRequest<PaymentInput>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let financing = financings::lock(&auth, form.request()).await?;
        let house: House = form.request().model("house").await?;
        if financing.currency != house.currency { laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió; no se puede registrar el pago sin conversión."); }
        if form.paid_on < financing.occurred_on { laravel::validation::invalid!(paid_on => "El pago no puede ser anterior al inicio del financiamiento."); }
        let paid: Option<i64> = FinancingPayment::query().filter(FinancingPayment::financing_id.eq(financing.id)).sum(FinancingPayment::amount_cents).await?;
        if form.amount_cents <= 0 || form.amount_cents > financing.amount_cents - paid.unwrap_or(0) { laravel::validation::invalid!(amount_cents => "El pago debe ser positivo y no superar el saldo pendiente."); }
        let Some((category, element)) = catalog::resolve("expense", &financing.category_key, &financing.element_key, auth.id).await? else { laravel::validation::invalid!(element_key => "La categoría o elemento de gasto ya no está disponible."); };
        let description = format!("Cuota de financiación — {}", financing.description);
        let expense = create!(Transaction { house_id: house.id, user_id: auth.id, kind: "expense", description: &description, category: &category.name, element_key: Some(element.key.as_str()), amount_cents: form.amount_cents, occurred_on: &form.paid_on }).await?;
        let expense = super::currency_settings::capture_base(expense).await?;
        let payment = create!(FinancingPayment { financing_id: financing.id, transaction_id: expense.id, amount_cents: form.amount_cents, paid_on: &form.paid_on, notes: form.notes.as_deref() }).await?;
        Ok(Json(json!({ "payment": payment, "transaction": financings::linked_transaction(&expense, financing.id) })))
    }).await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<PaymentInput>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let financing = financings::lock(&auth, form.request()).await?;
        let id = payments::payment_id(form.request())?;
        let mut payment = FinancingPayment::query().filter(FinancingPayment::financing_id.eq(financing.id) & FinancingPayment::id.eq(id)).first().await?.or_abort(404)?;
        if form.paid_on < financing.occurred_on { laravel::validation::invalid!(paid_on => "El pago no puede ser anterior al inicio del financiamiento."); }
        let paid: Option<i64> = FinancingPayment::query().filter(FinancingPayment::financing_id.eq(financing.id)).sum(FinancingPayment::amount_cents).await?;
        if form.amount_cents <= 0 || form.amount_cents > financing.amount_cents - paid.unwrap_or(0) + payment.amount_cents { laravel::validation::invalid!(amount_cents => "El pago debe ser positivo y no superar el saldo pendiente."); }
        let house: House = form.request().model("house").await?;
        if financing.currency != house.currency { laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió; no se puede editar el pago sin conversión."); }
        let movement = payments::lock_transaction(house.id, payment.transaction_id, "expense").await?.or_abort(404)?;
        let description = format!("Cuota de financiación — {}", financing.description);
        let movement = payments::PaymentInput::update_transaction(form.amount_cents, &form.paid_on, movement, &description).await?;
        update!(payment { amount_cents: form.amount_cents, paid_on: &form.paid_on, notes: form.notes.as_deref() }).await?;
        Ok(Json(json!({ "payment": payment, "transaction": financings::linked_transaction(&movement, financing.id) })))
    }).await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let financing = financings::lock(&auth, &request).await?;
        let id = payments::payment_id(&request)?;
        let payment = FinancingPayment::query()
            .filter(FinancingPayment::financing_id.eq(financing.id) & FinancingPayment::id.eq(id))
            .first()
            .await?
            .or_abort(404)?;
        let movement = payments::lock_transaction(financing.house_id, payment.transaction_id, "expense")
            .await?
            .or_abort(404)?;
        let transaction_id = payment.transaction_id;
        payment.delete().await?;
        movement.delete().await?;
        Ok(Json(json!({ "deleted": true, "transaction_id": transaction_id })))
    })
    .await
}
