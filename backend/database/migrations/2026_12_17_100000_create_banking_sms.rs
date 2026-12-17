use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("banking_devices", |table| {
        table.id();
        table.foreign_id("user_id").constrained().cascade_on_delete();
        table.foreign_id("house_id").constrained().cascade_on_delete();
        table.string("name");
        table.string("token_hash").length(64).unique();
        table.string("capability").default("banking:sms:write");
        table.timestamp("expires_at").nullable();
        table.timestamp("revoked_at").nullable();
        table.timestamp("last_seen_at").nullable();
        table.timestamps();
    }).await?;
    tx.schema().create("banking_sms_events", |table| {
        table.id();
        table.foreign_id("device_id").references("banking_devices").cascade_on_delete();
        table.uuid("event_id");
        table.string("provider");
        table.string("source");
        table.string("bank_code");
        table.string("card_last4").length(4).nullable();
        table.string("currency").length(3);
        table.string("operation");
        table.big_integer("amount_cents").nullable();
        table.big_integer("available_balance_cents").nullable();
        table.string("external_reference").length(100).nullable();
        table.timestamp("occurred_at").nullable();
        table.timestamp("sms_received_at");
        table.string("template_version").length(20);
        table.string("status").default("pending_review");
        table.string("payload_hash").length(64);
        table.text("review_note").nullable();
        table.foreign_id("transaction_id").nullable().constrained().null_on_delete();
        table.foreign_id("reviewed_by").nullable().references("users").null_on_delete();
        table.timestamp("reviewed_at").nullable();
        table.timestamps();
        table.unique(["device_id", "event_id"]);
        table.index(["device_id", "status"]);
        table.index(["device_id", "sms_received_at"]);
    }).await?;
    tx.schema().create("banking_balance_snapshots", |table| {
        table.id();
        table.foreign_id("device_id").references("banking_devices").cascade_on_delete();
        table.foreign_id("event_id").nullable().references("banking_sms_events").null_on_delete();
        table.string("bank_code");
        table.string("card_last4").length(4).nullable();
        table.string("currency").length(3);
        table.big_integer("available_balance_cents");
        table.timestamp("occurred_at").nullable();
        table.timestamp("sms_received_at");
        table.timestamps();
        table.index(["device_id", "sms_received_at"]);
    }).await
}
