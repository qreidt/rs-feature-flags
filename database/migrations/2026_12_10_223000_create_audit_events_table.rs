use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Append only: nothing updates or deletes an event, so there's no `updated_at`.
    tx.schema()
        .create("audit_events", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("user_name");
            table.string("action").length(64);
            table.string("subject_type").length(32);
            // No foreign key: the subject may be deleted, and its label still reads.
            table.big_integer("subject_id");
            table.string("subject_label");
            table.jsonb("details");
            table.timestamp("created_at");
            table.index(["created_at"]);
            table.index(["subject_type", "subject_id"]);
        })
        .await?;

    Ok(())
}
