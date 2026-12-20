use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AuditEvent {
    pub id: u64,
    pub user_id: u64,
    pub method: String,
    pub route: String,
    pub status: i32,
    pub submitted_fields: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
