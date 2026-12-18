use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("bank_accounts", |table| {
            table.foreign_id("owner_user_id").nullable().references("users").cascade_on_delete();
        })
        .await?;

    db::query!("UPDATE bank_accounts ba SET owner_user_id = COALESCE(
        (SELECT bd.user_id FROM banking_sms_events e
         JOIN banking_devices bd ON bd.id = e.device_id
         WHERE bd.house_id = ba.house_id AND e.bank_code = ba.bank_code
         AND e.card_first6 = ba.card_first6 AND e.card_last4 = ba.card_last4
         ORDER BY e.sms_received_at ASC, e.id ASC LIMIT 1),
        (SELECT bd.user_id FROM banking_devices bd WHERE bd.house_id = ba.house_id ORDER BY bd.id ASC LIMIT 1),
        (SELECT h.owner_user_id FROM houses h WHERE h.id = ba.house_id),
        (SELECT hm.user_id FROM house_memberships hm WHERE hm.house_id = ba.house_id ORDER BY hm.id ASC LIMIT 1)
    ) WHERE owner_user_id IS NULL")
        .statement()
        .await?;

    db::query!("ALTER TABLE bank_accounts ALTER COLUMN owner_user_id SET NOT NULL")
        .statement()
        .await?;

    tx.schema()
        .alter("bank_accounts", |table| {
            table.drop_unique(["house_id", "bank_code", "card_first6", "card_last4"]);
            table.unique(["owner_user_id", "house_id", "bank_code", "card_first6", "card_last4"]);
        })
        .await
}
