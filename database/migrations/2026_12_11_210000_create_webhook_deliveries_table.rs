use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // One row per attempt, never changed after, so there's no `updated_at`.
    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table.foreign_id("webhook_id").constrained().cascade_on_delete();
            table.string("event").length(32);
            table.string("event_id").length(64);
            table.integer("attempt");
            // Null when no response arrived; `error` says why.
            table.integer("status_code").nullable();
            table.text("error").nullable();
            table.integer("duration_ms");
            table.timestamp("created_at");
            table.index(["webhook_id", "id"]);
        })
        .await
}
