use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flag_environments", |table| {
            table.id();
            table.foreign_id("flag_id").constrained().cascade_on_delete();
            table.foreign_id("environment_id").constrained().cascade_on_delete();
            table.boolean("enabled").default(false);
            table.timestamps();
            table.unique(["flag_id", "environment_id"]);
        })
        .await
}
