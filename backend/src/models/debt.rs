use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Debt {
    pub id: u64,
    pub house_id: u64,
    pub transaction_id: Option<u64>,
    pub creditor: String,
    pub occurred_on: String,
    pub due_on: Option<String>,
    pub notes: Option<String>,
    pub amount_cents: i64,
    pub monthly_payment_cents: Option<i64>,
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct DebtPayment {
    pub id: u64,
    pub debt_id: u64,
    pub transaction_id: u64,
    pub amount_cents: i64,
    pub paid_on: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
