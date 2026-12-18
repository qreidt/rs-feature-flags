use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Null until the first request after this ships: no earlier one was counted.
    tx.schema()
        .alter("sdk_connections", |table| {
            table.timestamp("last_used_at").nullable();
        })
        .await?;
    tx.schema()
        .alter("api_keys", |table| {
            table.timestamp("last_used_at").nullable();
        })
        .await
}
