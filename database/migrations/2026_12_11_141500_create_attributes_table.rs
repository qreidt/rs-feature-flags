use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attributes", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.string("data_type").length(16);
            // Only enums list values, so every other type keeps an empty list.
            table.jsonb("enum_values").default("[]");
            table.text("description").nullable();
            table.boolean("identifier").default(false);
            table.boolean("archived").default(false);
            table.timestamps();
        })
        .await
}
