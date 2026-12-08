use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // No backfill: nothing here knows which environment is production, so an admin turns it on.
    tx.schema()
        .alter("environments", |table| {
            table.boolean("protected").default(false);
        })
        .await
}
