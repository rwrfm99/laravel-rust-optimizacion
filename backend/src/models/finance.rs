use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct House {
    pub id: u64,
    pub owner_user_id: Option<u64>,
    pub name: String,
    pub currency: String,
    #[default]
    pub multicurrency: Option<bool>,
    pub occupants: Option<i32>,
    pub location_label: Option<String>,
    pub country_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct HouseMembership {
    pub id: u64,
    pub house_id: u64,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct HouseInvitation {
    pub id: u64,
    pub house_id: u64,
    pub inviter_user_id: u64,
    pub invitee_user_id: u64,
    pub status: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Transaction {
    pub id: u64,
    pub house_id: u64,
    pub user_id: u64,
    pub kind: String,
    pub description: String,
    pub category: String,
    #[default]
    pub element_key: Option<String>,
    pub amount_cents: i64,
    #[default]
    pub original_currency: Option<String>,
    #[default]
    pub original_amount_cents: Option<i64>,
    #[default]
    pub exchange_rate_scaled: Option<i64>,
    #[default]
    pub exchange_rate_on: Option<String>,
    pub occurred_on: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct HouseCurrency {
    pub id: u64,
    pub house_id: u64,
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct HouseExchangeRate {
    pub id: u64,
    pub house_id: u64,
    pub currency: String,
    pub effective_on: String,
    pub rate_scaled: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct TransactionEquivalent {
    pub id: u64,
    pub transaction_id: u64,
    pub currency: String,
    pub amount_cents: i64,
    pub rate_scaled: i64,
    pub effective_on: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Budget {
    pub id: u64,
    pub house_id: u64,
    pub category: String,
    pub month: String,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
