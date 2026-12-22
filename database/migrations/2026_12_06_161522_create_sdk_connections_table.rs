use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sdk_connections", |table| {
            table.id();
            table.string("name").length(64);
            table.foreign_id("environment_id").constrained().cascade_on_delete();
            table.string("client_key").unique();
            table.timestamps();
        })
        .await
}
