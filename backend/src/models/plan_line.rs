use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PlanLine {
    pub id: u64,
    pub house_id: u64,
    pub month: String,
    pub group: String,
    pub category_key: Option<String>,
    pub name: String,
    pub amount_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
