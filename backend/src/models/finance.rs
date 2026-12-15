use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct House {
    pub id: u64,
    pub name: String,
    pub currency: String,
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
    pub occurred_on: String,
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
