use crate::http::handlers::{catalog, debts, houses, payments};
use crate::models::{DebtPayment, House, Transaction, User};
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
        let debt = debts::lock_debt(&auth, form.request()).await?;
        let house: House = form.request().model("house").await?;
        if debt.currency != house.currency {
            laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió. No se puede registrar este abono sin conversión.");
        }
        if form.paid_on < debt.occurred_on {
            laravel::validation::invalid!(paid_on => "El abono no puede ser anterior al inicio de la deuda.");
        }
        let paid: Option<i64> = DebtPayment::query()
            .filter(DebtPayment::debt_id.eq(debt.id))
            .sum(DebtPayment::amount_cents)
            .await?;
        if form.amount_cents <= 0 || form.amount_cents > debt.amount_cents - paid.unwrap_or(0) {
            laravel::validation::invalid!(amount_cents => "El abono debe ser positivo y no puede superar el saldo pendiente.");
        }
        let Some((category, element)) = catalog::resolve("expense", "financial_expense", "debt_payment", auth.id).await? else {
            laravel::validation::invalid!(element_key => "Falta el elemento Pago de deudas en el catálogo de gastos.");
        };
        let description = format!("Pago de deuda — {}", debt.creditor);
        let expense = create!(Transaction {
            house_id: house.id,
            user_id: auth.id,
            kind: "expense",
            description: &description,
            category: &category.name,
            element_key: Some(element.key.as_str()),
            amount_cents: form.amount_cents,
            occurred_on: &form.paid_on,
        })
        .await?;
        let expense = super::currency_settings::capture_base(expense).await?;
        let payment = create!(DebtPayment {
            debt_id: debt.id,
            transaction_id: expense.id,
            amount_cents: form.amount_cents,
            paid_on: &form.paid_on,
            notes: form.notes.as_deref(),
        })
        .await?;
        Ok(Json(json!({ "payment": payment, "transaction": debts::linked_transaction(&expense, debt.id) })))
    })
    .await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<PaymentInput>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let debt = debts::lock_debt(&auth, form.request()).await?;
        let payment_id = payments::payment_id(form.request())?;
        let mut payment = DebtPayment::query()
            .filter(DebtPayment::debt_id.eq(debt.id) & DebtPayment::id.eq(payment_id))
            .first()
            .await?
            .or_abort(404)?;
        if form.paid_on < debt.occurred_on {
            laravel::validation::invalid!(paid_on => "El abono no puede ser anterior al inicio de la deuda.");
        }
        let paid: Option<i64> = DebtPayment::query()
            .filter(DebtPayment::debt_id.eq(debt.id))
            .sum(DebtPayment::amount_cents)
            .await?;
        let available = debt.amount_cents - paid.unwrap_or(0) + payment.amount_cents;
        if form.amount_cents <= 0 || form.amount_cents > available {
            laravel::validation::invalid!(amount_cents => "El abono debe ser positivo y no puede superar el saldo pendiente.");
        }
        let house: House = form.request().model("house").await?;
        if debt.currency != house.currency {
            laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió. No se puede editar este movimiento sin conversión.");
        }
        let movement = payments::lock_transaction(house.id, payment.transaction_id, "expense")
            .await?
            .or_abort(404)?;
        let description = format!("Pago de deuda — {}", debt.creditor);
        let movement = payments::PaymentInput::update_transaction(
            form.amount_cents,
            &form.paid_on,
            movement,
            &description,
        )
        .await?;
        update!(payment {
            amount_cents: form.amount_cents,
            paid_on: &form.paid_on,
            notes: form.notes.as_deref(),
        })
        .await?;
        Ok(Json(json!({ "payment": payment, "transaction": debts::linked_transaction(&movement, debt.id) })))
    })
    .await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let debt = debts::lock_debt(&auth, &request).await?;
        let payment_id = payments::payment_id(&request)?;
        let payment = DebtPayment::query()
            .filter(DebtPayment::debt_id.eq(debt.id) & DebtPayment::id.eq(payment_id))
            .first()
            .await?
            .or_abort(404)?;
        let movement = payments::lock_transaction(debt.house_id, payment.transaction_id, "expense")
            .await?
            .or_abort(404)?;
        let transaction_id = payment.transaction_id;
        payment.delete().await?;
        movement.delete().await?;
        Ok(Json(json!({ "deleted": true, "transaction_id": transaction_id })))
    })
    .await
}
