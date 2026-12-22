use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flags", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.string("value_type").length(16);
            table.text("description").nullable();
            table.jsonb("default_value");
            table.timestamps();
        })
        .await
}
