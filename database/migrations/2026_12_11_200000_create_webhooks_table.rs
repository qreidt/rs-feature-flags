use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhooks", |table| {
            table.id();
            table.string("name").length(100);
            table.text("url");
            // Null hears every environment.
            table.foreign_id("environment_id").nullable().constrained().cascade_on_delete();
            table.jsonb("events").default("[]");
            // Ciphertext under the app key: the server needs the secret back to sign deliveries.
            table.text("secret");
            table.boolean("enabled").default(true);
            table.timestamps();
        })
        .await
}
