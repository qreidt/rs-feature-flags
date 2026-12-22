use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("environments", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.text("description").nullable();
            table.timestamps();
        })
        .await
}
