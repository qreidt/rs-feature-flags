use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Null evaluates every flag, as every existing key does. No `on_delete`: the default
    // refuses deleting a project while a key reads it.
    tx.schema()
        .alter("api_keys", |table| {
            table.foreign_id("project_id").nullable().constrained();
        })
        .await
}
