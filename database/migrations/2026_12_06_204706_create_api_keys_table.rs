use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_keys", |table| {
            table.id();
            table.foreign_id("environment_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.string("prefix").length(8);
            table.string("secret_hash").length(64).unique();
            table.timestamps();
        })
        .await
}
