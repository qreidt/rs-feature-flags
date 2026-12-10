use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Null reads every flag, as every existing connection does. No `on_delete`: the default
    // refuses deleting a project while a connection reads it.
    tx.schema()
        .alter("sdk_connections", |table| {
            table.foreign_id("project_id").nullable().constrained();
        })
        .await
}
