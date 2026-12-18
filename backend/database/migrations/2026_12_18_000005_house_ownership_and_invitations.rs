use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("houses", |table| {
            table.foreign_id("owner_user_id").nullable().references("users").null_on_delete();
        })
        .await?;
    laravel::db::query!("UPDATE houses h SET owner_user_id = (
        SELECT hm.user_id FROM house_memberships hm WHERE hm.house_id = h.id ORDER BY hm.id ASC LIMIT 1
    ) WHERE owner_user_id IS NULL")
        .statement()
        .await?;
    tx.schema()
        .create("house_invitations", |table| {
            table.id();
            table.foreign_id("house_id").constrained().cascade_on_delete();
            table.foreign_id("inviter_user_id").constrained().cascade_on_delete();
            table.foreign_id("invitee_user_id").constrained().cascade_on_delete();
            table.string("status").default("pending");
            table.timestamp("expires_at");
            table.timestamps();
            table.index(["invitee_user_id", "status"]);
        })
        .await
}
