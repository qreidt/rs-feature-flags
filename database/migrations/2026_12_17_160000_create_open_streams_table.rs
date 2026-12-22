use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Each server process writes its own row per connection, so their counts add up.
    tx.schema()
        .create("open_streams", |table| {
            table.id();
            table.string("process").length(32);
            table.foreign_id("sdk_connection_id").constrained().cascade_on_delete();
            table.integer("streams");
            table.timestamp("updated_at");
            table.unique(["process", "sdk_connection_id"]);
        })
        .await
}
