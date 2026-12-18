use crate::models::{BankingBalanceSnapshot, BankingDevice, House, HouseMembership, User};
use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};
use std::collections::HashSet;

/// Most recent informed balance per device, currency, and card. Older snapshots
/// never overwrite a newer one; this is an informed balance, not a real-time
/// bank balance.
pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let devices = BankingDevice::query()
        .filter(BankingDevice::user_id.eq(auth.id))
        .order_by(BankingDevice::id.asc())
        .get()
        .await?;
    let mut items = Vec::new();
    for device in devices {
        if auth.role != "admin" && !HouseMembership::query().filter(HouseMembership::house_id.eq(device.house_id) & HouseMembership::user_id.eq(auth.id)).exists().await? { continue; }
        let house = House::find_or_fail(device.house_id).await?;
        let snapshots = BankingBalanceSnapshot::query()
            .filter(BankingBalanceSnapshot::device_id.eq(device.id))
            .order_by(BankingBalanceSnapshot::sms_received_at.desc())
            .order_by(BankingBalanceSnapshot::id.desc())
            .get()
            .await?;
        let mut seen = HashSet::new();
        for snapshot in snapshots {
            let key = (snapshot.bank_code.clone(), snapshot.currency.clone(), snapshot.card_first6.clone(), snapshot.card_last4.clone());
            if snapshot.card_last4.is_some() && !seen.insert(key) {
                continue;
            }
            let mut item = json!(snapshot);
            item["house_name"] = json!(house.name);
            item["house_id"] = json!(house.id);
            item["device_name"] = json!(device.name);
            item["label"] = json!("Ultimo saldo informado");
            items.push(item);
        }
    }
    Ok(Json(json!({ "balances": items })))
}
