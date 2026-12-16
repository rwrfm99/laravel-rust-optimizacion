use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Financing {
    pub id: u64,
    pub house_id: u64,
    pub description: String,
    pub creditor: String,
    pub item_kind: String,
    pub category_key: String,
    pub element_key: String,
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
pub struct FinancingPayment {
    pub id: u64,
    pub financing_id: u64,
    pub transaction_id: u64,
    pub amount_cents: i64,
    pub paid_on: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
