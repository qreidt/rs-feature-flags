use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saved_groups", |table| {
            table.id();
            table.string("key").length(64).unique();
            table.string("name").length(100);
            table.text("description").nullable();
            table.string("kind").length(16);
            table.string("attribute").default("id");
            // A group uses one list or the other, so the other stays empty.
            table.jsonb("ids").default("[]");
            table.jsonb("conditions").default("[]");
            table.timestamps();
        })
        .await
}
