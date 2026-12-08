use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.string("email");
            table.string("role").length(16);
            table.string("token_hash").length(64).unique();
            table.foreign_id("invited_by").nullable().references("users").null_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamps();
        })
        .await
}
