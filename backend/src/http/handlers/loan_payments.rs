use crate::http::handlers::{houses, loans};
use crate::models::{Loan, LoanPayment, Transaction, User};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

#[laravel::input]
pub struct PaymentInput {
    amount_cents: i64,
    #[validate(required, min_length(10), max_length(10))]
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
    let (loan, house) = loans::authorized_loan(&auth, form.request()).await?;

    if form.amount_cents <= 0 {
        laravel::validation::invalid!(amount_cents => "Introduce un importe mayor que cero.");
    }

    let d = form.paid_on.as_bytes();
    if d.len() != 10
        || d[4] != b'-'
        || d[7] != b'-'
        || !d.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        laravel::validation::invalid!(paid_on => "Usa el formato AAAA-MM-DD.");
    }

    // Retrieve the original transaction to reuse its category
    let original = Transaction::query()
        .filter(Transaction::id.eq(loan.transaction_id))
        .first()
        .await?
        .or_abort(404)?;

    let description = payment_description(&loan, &form.paid_on);

    // Create the income transaction that balances the original expense
    let transaction = create!(Transaction {
        house_id: house.id,
        user_id: auth.id,
        kind: "income",
        description: &description,
        category: &original.category,
        element_key: original.element_key.as_deref(),
        amount_cents: form.amount_cents,
        occurred_on: &form.paid_on,
    })
    .await?;

    let payment = create!(LoanPayment {
        loan_id: loan.id,
        amount_cents: form.amount_cents,
        paid_on: &form.paid_on,
        notes: form.notes.as_deref(),
        transaction_id: transaction.id,
    })
    .await?;

    Ok(Json(json!({ "payment": payment, "transaction": transaction })))
}

fn payment_description(loan: &Loan, paid_on: &str) -> String {
    format!("Cobro préstamo — {} ({})", loan.borrower, paid_on)
}
