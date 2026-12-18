use crate::http::handlers::{catalog, houses, loans, payments};
use crate::models::{LoanPayment, Transaction, User};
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
        let loan = loans::lock_loan(&auth, form.request()).await?;
        let house: crate::models::House = form.request().model("house").await?;
        if loan.currency != house.currency {
            laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió. No se puede registrar este abono sin conversión.");
        }
        if form.paid_on < loan.occurred_on {
            laravel::validation::invalid!(paid_on => "El abono no puede ser anterior al préstamo.");
        }
        let paid: Option<i64> = LoanPayment::query().filter(LoanPayment::loan_id.eq(loan.id))
            .sum(LoanPayment::amount_cents).await?;
        if form.amount_cents <= 0 || form.amount_cents > loan.amount_cents - paid.unwrap_or(0) {
            laravel::validation::invalid!(amount_cents => "El abono debe ser positivo y no puede superar el saldo pendiente.");
        }
        let Some((category, element)) = catalog::resolve("income", "other_income", "refund", auth.id).await? else {
            laravel::validation::invalid!(element_key => "Falta la categoría de reembolso en el catálogo de ingresos.");
        };
        let description: String = format!("Cobro préstamo — {}", loan.borrower).chars().take(150).collect();
        let transaction = create!(Transaction {
            house_id: house.id, user_id: auth.id, kind: "income", description: &description,
            category: &category.name, element_key: Some(element.key.as_str()),
            amount_cents: form.amount_cents, occurred_on: &form.paid_on,
        }).await?;
        let transaction = super::currency_settings::capture_base(transaction).await?;
        let payment = create!(LoanPayment {
            loan_id: loan.id, amount_cents: form.amount_cents, paid_on: &form.paid_on,
            notes: form.notes.as_deref(), transaction_id: transaction.id,
        }).await?;
        Ok(Json(json!({ "payment": payment, "transaction": loans::linked_transaction(&transaction, loan.id) })))
    }).await
}

pub async fn update(auth: Authenticated<User>, form: ValidRequest<PaymentInput>) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let loan = loans::lock_loan(&auth, form.request()).await?;
        let payment_id = payments::payment_id(form.request())?;
        let mut payment = LoanPayment::query()
            .filter(LoanPayment::loan_id.eq(loan.id) & LoanPayment::id.eq(payment_id))
            .first()
            .await?
            .or_abort(404)?;
        if form.paid_on < loan.occurred_on {
            laravel::validation::invalid!(paid_on => "El abono no puede ser anterior al préstamo.");
        }
        let paid: Option<i64> = LoanPayment::query()
            .filter(LoanPayment::loan_id.eq(loan.id))
            .sum(LoanPayment::amount_cents)
            .await?;
        let available = loan.amount_cents - paid.unwrap_or(0) + payment.amount_cents;
        if form.amount_cents <= 0 || form.amount_cents > available {
            laravel::validation::invalid!(amount_cents => "El abono debe ser positivo y no puede superar el saldo pendiente.");
        }
        let house: crate::models::House = form.request().model("house").await?;
        if loan.currency != house.currency && payment.transaction_id.is_some() {
            laravel::validation::invalid!(amount_cents => "La moneda de la casa cambió. No se puede editar este movimiento sin conversión.");
        }
        let transaction = if let Some(id) = payment.transaction_id {
            let movement = payments::lock_transaction(house.id, id, "income").await?.or_abort(404)?;
            Some(payments::PaymentInput::update_transaction(
                form.amount_cents,
                &form.paid_on,
                movement,
                &format!("Cobro préstamo — {}", loan.borrower),
            ).await?)
        } else {
            None
        };
        update!(payment {
            amount_cents: form.amount_cents,
            paid_on: &form.paid_on,
            notes: form.notes.as_deref(),
        }).await?;
        Ok(Json(json!({
            "payment": payment,
            "transaction": transaction.map(|movement| loans::linked_transaction(&movement, loan.id)),
        })))
    }).await
}

pub async fn destroy(auth: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    db::transaction(async |_| {
        let loan = loans::lock_loan(&auth, &request).await?;
        let payment_id = payments::payment_id(&request)?;
        let payment = LoanPayment::query()
            .filter(LoanPayment::loan_id.eq(loan.id) & LoanPayment::id.eq(payment_id))
            .first()
            .await?
            .or_abort(404)?;
        let house: crate::models::House = request.model("house").await?;
        let transaction_id = payment.transaction_id;
        if let Some(id) = transaction_id {
            let movement = payments::lock_transaction(house.id, id, "income")
                .await?
                .or_abort(404)?;
            movement.delete().await?;
        }
        payment.delete().await?;
        Ok(Json(json!({ "deleted": true, "transaction_id": transaction_id })))
    })
    .await
}
