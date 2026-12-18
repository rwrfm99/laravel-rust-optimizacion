use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// Unique capability of a banking sync device: it may only ingest SMS events.
pub const BANKING_SMS_WRITE: &str = "banking:sms:write";

#[model]
pub struct BankAccount {
    pub id: u64,
    pub owner_user_id: u64,
    pub house_id: u64,
    pub name: String,
    pub bank_code: String,
    pub card_first6: String,
    pub card_last4: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct BankingDevice {
    pub id: u64,
    pub user_id: u64,
    pub house_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    #[default]
    pub capability: String,
    pub expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub last_seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BankingDevice {
    pub fn hash_token(token: &str) -> String {
        hex::encode(Sha256::digest(token))
    }

    pub fn is_active(&self) -> bool {
        self.capability == BANKING_SMS_WRITE
            && self.revoked_at.is_none()
            && self
                .expires_at
                .is_none_or(|expires_at| expires_at > laravel::now().timestamp())
    }

    pub async fn for_token(token: &str) -> laravel::Result<Option<BankingDevice>> {
        let device = BankingDevice::first_where(BankingDevice::token_hash.eq(BankingDevice::hash_token(token))).await?;
        Ok(device.filter(|device| device.is_active()))
    }
}

#[model]
pub struct BankingSmsEvent {
    pub id: u64,
    pub device_id: u64,
    pub event_id: Uuid,
    pub provider: String,
    pub source: String,
    pub bank_code: String,
    #[default]
    pub card_first6: Option<String>,
    pub card_last4: Option<String>,
    pub currency: String,
    pub operation: String,
    pub amount_cents: Option<i64>,
    pub available_balance_cents: Option<i64>,
    pub external_reference: Option<String>,
    pub sms_detail: Option<String>,
    pub operation_date: Option<String>,
    pub occurred_at: Option<Timestamp>,
    pub sms_received_at: Timestamp,
    pub template_version: String,
    pub status: String,
    pub payload_hash: String,
    pub review_note: Option<String>,
    pub transaction_id: Option<u64>,
    pub reviewed_by: Option<u64>,
    pub reviewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct BankingBalanceSnapshot {
    pub id: u64,
    pub device_id: u64,
    pub event_id: Option<u64>,
    pub bank_code: String,
    #[default]
    pub card_first6: Option<String>,
    pub card_last4: Option<String>,
    pub currency: String,
    pub available_balance_cents: i64,
    pub occurred_at: Option<Timestamp>,
    pub sms_received_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
