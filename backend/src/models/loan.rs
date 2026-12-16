use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Loan {
    pub id: u64,
    pub house_id: u64,
    pub transaction_id: u64,
    pub borrower: String,
    pub due_on: Option<String>,
    pub notes: Option<String>,
    pub amount_cents: i64,
    pub currency: String,
    pub occurred_on: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct LoanPayment {
    pub id: u64,
    pub loan_id: u64,
    pub transaction_id: Option<u64>,
    pub amount_cents: i64,
    pub paid_on: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
