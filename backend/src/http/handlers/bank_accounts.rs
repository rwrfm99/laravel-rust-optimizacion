use crate::http::handlers::houses;
use crate::models::{BankAccount, House, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct AccountInput {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(20))]
    bank_code: String,
    #[validate(required, min_length(6), max_length(6))]
    card_first6: String,
    #[validate(required, min_length(4), max_length(4))]
    card_last4: String,
}

pub async fn index(auth: Authenticated<User>, house: House) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let accounts = BankAccount::query().filter(BankAccount::owner_user_id.eq(auth.id) & BankAccount::house_id.eq(house.id)).order_by(BankAccount::id.asc()).get().await?;
    Ok(Json(json!({"accounts": accounts})))
}

pub async fn store(auth: Authenticated<User>, house: House, Valid(form): Valid<AccountInput>) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    let name = form.name.trim();
    let bank = form.bank_code.trim().to_ascii_uppercase();
    let last4 = form.card_last4.trim();
    let first6 = form.card_first6.trim();
    if name.is_empty() { laravel::validation::invalid!(name => "Indica el nombre de la cuenta."); }
    if !["BANMET", "BANDEC", "BPA", "FINCIMEX"].contains(&bank.as_str()) { laravel::validation::invalid!(bank_code => "Selecciona un banco válido."); }
    if last4.len() != 4 || !last4.bytes().all(|b| b.is_ascii_digit()) { laravel::validation::invalid!(card_last4 => "Indica exactamente cuatro dígitos."); }
    if first6.len() != 6 || !first6.bytes().all(|b| b.is_ascii_digit()) { laravel::validation::invalid!(card_first6 => "Indica exactamente seis dígitos."); }
    if BankAccount::query().filter(BankAccount::owner_user_id.eq(auth.id) & BankAccount::house_id.eq(house.id) & BankAccount::bank_code.eq(&bank) & BankAccount::card_first6.eq(first6) & BankAccount::card_last4.eq(last4)).exists().await? {
        laravel::validation::invalid!(card_last4 => "Ya existe una cuenta con estos datos en la casa.");
    }
    let account = create!(BankAccount { owner_user_id: auth.id, house_id: house.id, name: name, bank_code: &bank, card_first6: first6, card_last4: last4 }).await?;
    Ok(Json(json!({"account": account})))
}

pub async fn destroy(auth: Authenticated<User>, house: House, bank_account: BankAccount) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    if bank_account.house_id != house.id || bank_account.owner_user_id != auth.id { return Err(laravel::abort(404)); }
    bank_account.delete().await?;
    Ok(Json(json!({"deleted": true})))
}

pub async fn update(auth: Authenticated<User>, house: House, mut bank_account: BankAccount, Valid(form): Valid<AccountInput>) -> laravel::Result<Json<Value>> {
    houses::authorize(&auth, &house).await?;
    if bank_account.house_id != house.id || bank_account.owner_user_id != auth.id { return Err(laravel::abort(404)); }
    let name = form.name.trim();
    let bank = form.bank_code.trim().to_ascii_uppercase();
    let first6 = form.card_first6.trim();
    let last4 = form.card_last4.trim();
    if name.is_empty() { laravel::validation::invalid!(name => "Indica el nombre de la cuenta."); }
    if !["BANMET", "BANDEC", "BPA", "FINCIMEX"].contains(&bank.as_str()) { laravel::validation::invalid!(bank_code => "Selecciona un banco válido."); }
    if first6.len() != 6 || !first6.bytes().all(|b| b.is_ascii_digit()) { laravel::validation::invalid!(card_first6 => "Indica exactamente seis dígitos."); }
    if last4.len() != 4 || !last4.bytes().all(|b| b.is_ascii_digit()) { laravel::validation::invalid!(card_last4 => "Indica exactamente cuatro dígitos."); }
    if BankAccount::query().filter(BankAccount::owner_user_id.eq(auth.id) & BankAccount::house_id.eq(house.id) & BankAccount::bank_code.eq(&bank) & BankAccount::card_first6.eq(first6) & BankAccount::card_last4.eq(last4) & BankAccount::id.ne(bank_account.id)).exists().await? {
        laravel::validation::invalid!(card_last4 => "Ya existe una cuenta con estos datos en la casa.");
    }
    update!(bank_account { name: name, bank_code: &bank, card_first6: first6, card_last4: last4 }).await?;
    Ok(Json(json!({"account": bank_account})))
}
