use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
