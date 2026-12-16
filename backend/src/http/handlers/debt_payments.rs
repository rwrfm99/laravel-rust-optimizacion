use crate::http::handlers::{catalog, debts, houses};
use crate::models::{DebtPayment, Transaction, User};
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
        // El bloqueo se mantiene hasta guardar el gasto y el abono, incluso si otro usuario intenta pagar a la vez.
        let debt = debts::lock_debt(&auth, form.request()).await?;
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
        let Some((category, element)) = catalog::resolve("expense", "financial_expense", "debt_payment").await? else {
            laravel::validation::invalid!(element_key => "Falta el elemento Pago de deudas en el catálogo de gastos.");
        };
        let description: String = format!("Pago de deuda — {}", debt.creditor).chars().take(150).collect();
        let expense = create!(Transaction {
            house_id: debt.house_id,
            user_id: auth.id,
            kind: "expense",
            description: &description,
            category: &category.name,
            element_key: Some(element.key.as_str()),
            amount_cents: form.amount_cents,
            occurred_on: &form.paid_on,
        })
        .await?;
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
