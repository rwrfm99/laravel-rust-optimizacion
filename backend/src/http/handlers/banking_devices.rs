use crate::http::handlers::houses;
use crate::models::{BANKING_SMS_WRITE, BankingDevice, BankingSmsEvent, House, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::validation::Valid;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct NewBankingDevice {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required)]
    house_id: u64,
}

pub async fn index(auth: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let devices = BankingDevice::query()
        .filter(BankingDevice::user_id.eq(auth.id))
        .order_by(BankingDevice::id.desc())
        .get()
        .await?;
    let mut items = Vec::with_capacity(devices.len());
    for device in devices {
        let house = House::find_or_fail(device.house_id).await?;
        let pending = BankingSmsEvent::query()
            .filter(
                BankingSmsEvent::device_id.eq(device.id)
                    & BankingSmsEvent::status.eq("pending_review"),
            )
            .count()
            .await?;
        let mut item = json!(device);
        item["house_name"] = json!(house.name);
        item["pending_events"] = json!(pending);
        items.push(item);
    }
    Ok(Json(json!({ "devices": items })))
}

pub async fn store(
    auth: Authenticated<User>,
    Valid(form): Valid<NewBankingDevice>,
) -> laravel::Result<Json<Value>> {
    let house = House::query()
        .filter(House::id.eq(form.house_id))
        .first()
        .await?
        .or_abort(404)?;
    houses::authorize(&auth, &house).await?;
    let name = form.name.trim();
    if name.is_empty() {
        laravel::validation::invalid!(name => "Indica un nombre para el dispositivo.");
    }
    let token = str::random(48);
    let device = create!(BankingDevice {
        user_id: auth.id,
        house_id: house.id,
        name: name,
        token_hash: BankingDevice::hash_token(&token),
        capability: BANKING_SMS_WRITE,
        expires_at: laravel::now().plus(90.days()),
    })
    .await?;
    Ok(Json(json!({ "device": json!(device), "token": token })))
}

pub async fn destroy(auth: Authenticated<User>, mut device: BankingDevice) -> laravel::Result<Json<Value>> {
    if device.user_id != auth.id {
        return Err(laravel::abort(404));
    }
    if device.revoked_at.is_none() {
        update!(device { revoked_at: laravel::now() }).await?;
    }
    Ok(Json(json!({ "revoked": true })))
}
