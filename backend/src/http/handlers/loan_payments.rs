use crate::http::handlers::{catalog, houses, loans};
use crate::models::{LoanPayment, Transaction, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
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
        let Some((category, element)) = catalog::resolve("income", "other_income", "refund").await? else {
            laravel::validation::invalid!(element_key => "Falta la categoría de reembolso en el catálogo de ingresos.");
        };
        let description: String = format!("Cobro préstamo — {}", loan.borrower).chars().take(150).collect();
        let transaction = create!(Transaction {
            house_id: house.id, user_id: auth.id, kind: "income", description: &description,
            category: &category.name, element_key: Some(element.key.as_str()),
            amount_cents: form.amount_cents, occurred_on: &form.paid_on,
        }).await?;
        let payment = create!(LoanPayment {
            loan_id: loan.id, amount_cents: form.amount_cents, paid_on: &form.paid_on,
            notes: form.notes.as_deref(), transaction_id: transaction.id,
        }).await?;
        Ok(Json(json!({ "payment": payment, "transaction": loans::linked_transaction(&transaction, loan.id) })))
    }).await
}
