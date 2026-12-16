use crate::http::handlers::houses;
use crate::models::Transaction;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

#[laravel::input]
pub struct PaymentInput {
    pub amount_cents: i64,
    #[validate(required, date, today_or_before)]
    pub paid_on: String,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

impl ValidatesRequest for PaymentInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        houses::authorize_request(request).await
    }
}

impl PaymentInput {
    pub fn validate_balance(&self, occurred_on: &str, available: i64) -> laravel::Result<()> {
        if self.paid_on.as_str() < occurred_on {
            laravel::validation::invalid!(paid_on => "La fecha del abono no puede ser anterior al inicio.");
        }
        if self.amount_cents <= 0 || self.amount_cents > available {
            laravel::validation::invalid!(amount_cents => "El abono debe ser positivo y no puede superar el saldo pendiente.");
        }
        Ok(())
    }

    pub async fn update_transaction(&self, mut movement: Transaction, description: &str) -> laravel::Result<Transaction> {
        update!(movement {
            amount_cents: self.amount_cents,
            occurred_on: &self.paid_on,
            description,
        })
        .await?;
        Ok(movement)
    }
}

pub fn payment_id(request: &Request) -> laravel::Result<u64> {
    request.route("payment").and_then(|id| id.parse().ok()).or_abort(404)
}

pub async fn lock_transaction(house_id: u64, id: u64, kind: &str) -> laravel::Result<Option<Transaction>> {
    let movement = db::query!("SELECT * FROM transactions WHERE id = {id} AND house_id = {house_id} FOR UPDATE")
        .select_one_as::<Transaction>()
        .await?;
    let Some(movement) = movement else {
        if Transaction::query().filter(Transaction::id.eq(id)).exists().await? {
            return Err(laravel::abort(404));
        }
        return Ok(None);
    };

    // En préstamos antiguos el vínculo es opcional y no tiene restricción de unicidad.
    let links = db::query!(
        "SELECT (SELECT COUNT(*) FROM loan_payments WHERE transaction_id = {id})
              + (SELECT COUNT(*) FROM debt_payments WHERE transaction_id = {id})
              + (SELECT COUNT(*) FROM loans WHERE transaction_id = {id})
              + (SELECT COUNT(*) FROM debts WHERE transaction_id = {id})"
    )
    .scalar::<i64>()
    .await?;
    if movement.kind != kind || links != Some(1) {
        laravel::validation::invalid!(transaction => "El movimiento no corresponde exclusivamente a este abono.");
    }
    Ok(Some(movement))
}
