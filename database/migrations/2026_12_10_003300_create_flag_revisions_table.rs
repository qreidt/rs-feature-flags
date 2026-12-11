use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flag_revisions", |table| {
            table.id();
            table.foreign_id("flag_id").constrained().cascade_on_delete();
            table.integer("number");
            table.string("status").length(16);
            table.jsonb("default_value");
            table.text("comment").nullable();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.foreign_id("published_by").nullable().references("users").null_on_delete();
            table.timestamp("published_at").nullable();
            table.timestamps();
            table.unique(["flag_id", "number"]);
        })
        .await?;

    // Everyone who edits a flag shares one draft, so publishing never has to merge two.
    tx.query("CREATE UNIQUE INDEX flag_revisions_one_draft_per_flag ON flag_revisions (flag_id) WHERE status = 'draft'")
        .statement()
        .await?;

    Ok(())
}
