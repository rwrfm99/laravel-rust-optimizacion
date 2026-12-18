use app::models::{BankAccount, House, HouseMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn accounts_validate_duplicates_and_house_access(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let allowed = create!(House { name: "Casa A", currency: "CUP" }).await?;
    let other = create!(House { name: "Casa B", currency: "CUP" }).await?;
    create!(HouseMembership { house_id: allowed.id, user_id: user.id }).await?;
    let path = format!("/api/houses/{}/bank-accounts", allowed.id);
    let input = json!({"name":"Nómina", "bank_code":"BANMET", "card_first6":"123456", "card_last4":"4321"});
    app.get(&path).header("Accept", "application/json").await.assert_unauthorized();
    app.post(&path).acting_as(&user).json(input.clone()).await.assert_ok();
    app.post(&path).acting_as(&user).json(input.clone()).await.assert_unprocessable();
    app.post(&path).acting_as(&user).json(json!({"name":"Otra", "bank_code":"BANMET", "card_first6":"111111", "card_last4":"4321"})).await.assert_ok();
    app.post(&path).acting_as(&user).json(json!({"name":"Inválida", "bank_code":"BANMET", "card_first6":"123456", "card_last4":"42"})).await.assert_unprocessable();
    app.get(format!("/api/houses/{}/bank-accounts", other.id)).acting_as(&user).header("Accept", "application/json").await.assert_not_found();
    let account = BankAccount::query().filter(BankAccount::house_id.eq(allowed.id)).first_or_fail().await?;
    app.delete(format!("/api/houses/{}/bank-accounts/{}", other.id, account.id)).acting_as(&user).header("Accept", "application/json").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn fincimex_cards_can_be_configured_without_accepting_full_card_numbers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let house = create!(House { name: "Casa FINCIMEX", currency: "CUP" }).await?;
    create!(HouseMembership { house_id: house.id, user_id: user.id }).await?;
    let path = format!("/api/houses/{}/bank-accounts", house.id);
    app.post(&path)
        .acting_as(&user)
        .json(json!({"name":"Tarjeta Clásica", "bank_code":"FINCIMEX", "card_first6":"123456", "card_last4":"7890"}))
        .await
        .assert_ok();
    app.post(&path)
        .acting_as(&user)
        .json(json!({"name":"Tarjeta Clásica", "bank_code":"FINCIMEX", "card_first6":"123456789012", "card_last4":"7890"}))
        .await
        .assert_unprocessable();
    Ok(())
}
