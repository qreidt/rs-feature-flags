use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // No `on_delete`: the default refuses deleting a project while a flag is in it. No backfill:
    // every existing flag starts with no project.
    tx.schema()
        .alter("flags", |table| {
            table.foreign_id("project_id").nullable().constrained();
        })
        .await
}
