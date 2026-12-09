use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.string("name").length(100);
            table.text("description").nullable();
            table.timestamps();
        })
        .await
}
