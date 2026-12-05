use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("targeting_rules", |table| {
            table.id();
            table.foreign_id("flag_environment_id").constrained().cascade_on_delete();
            table.integer("position");
            table.text("description").nullable();
            table.jsonb("conditions");
            table.jsonb("value");
            table.timestamps();
            table.index(["flag_environment_id", "position"]);
        })
        .await
}
