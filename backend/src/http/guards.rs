use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{BankingDevice, User};

/// Authenticates banking sync devices with their bearer token. The token only
/// identifies the device's user; handlers must still load the device itself to
/// scope every event to the house the device was authorized for.
#[singleton]
pub struct BankingDeviceTokens;

impl RequestGuard for BankingDeviceTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };
        let Some(device) = BankingDevice::for_token(token).await? else {
            return Ok(None);
        };
        User::query().filter(User::id.eq(device.user_id)).first().await
    }
}
