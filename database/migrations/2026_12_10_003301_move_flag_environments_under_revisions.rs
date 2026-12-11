use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Nullable, since a flag's row goes in before its first revision. No action rather than
    // restrict: it's checked at the end of the statement, so deleting a flag can cascade to the
    // revision it points at.
    tx.schema()
        .alter("flags", |table| {
            table
                .foreign_id("published_revision_id")
                .nullable()
                .references("flag_revisions")
                .no_action_on_delete();
        })
        .await?;
    tx.schema()
        .alter("flag_environments", |table| {
            table.foreign_id("flag_revision_id").nullable().constrained().cascade_on_delete();
        })
        .await?;
    // No foreign key: the rule an origin names may be deleted in a later revision.
    tx.schema()
        .alter("targeting_rules", |table| {
            table.big_integer("origin_id").nullable();
        })
        .await?;

    for statement in [
        "INSERT INTO flag_revisions (flag_id, number, status, default_value, published_at, created_at, updated_at)
         SELECT id, 1, 'published', default_value, now(), now(), now() FROM flags",
        "UPDATE flags SET published_revision_id = flag_revisions.id
         FROM flag_revisions WHERE flag_revisions.flag_id = flags.id",
        "UPDATE flag_environments SET flag_revision_id = flag_revisions.id
         FROM flag_revisions WHERE flag_revisions.flag_id = flag_environments.flag_id",
        "UPDATE targeting_rules SET origin_id = id",
        "ALTER TABLE flag_environments ALTER COLUMN flag_revision_id SET NOT NULL",
        "ALTER TABLE targeting_rules ALTER COLUMN origin_id SET NOT NULL",
    ] {
        tx.query(statement).statement().await?;
    }

    tx.schema()
        .alter("flag_environments", |table| {
            table.drop_unique(["flag_id", "environment_id"]);
            table.unique(["flag_revision_id", "environment_id"]);
        })
        .await?;

    // PostgreSQL fills `id` from its sequence before this runs, so a new rule is its own origin
    // in the insert itself, and a copy keeps the origin it's given. `OR REPLACE`, since dropping
    // the tables for a fresh migration leaves functions behind.
    tx.query(
        "CREATE OR REPLACE FUNCTION targeting_rules_default_origin() RETURNS trigger AS $$
         BEGIN
             NEW.origin_id := COALESCE(NEW.origin_id, NEW.id);
             RETURN NEW;
         END
         $$ LANGUAGE plpgsql",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER targeting_rules_default_origin BEFORE INSERT ON targeting_rules
         FOR EACH ROW EXECUTE FUNCTION targeting_rules_default_origin()",
    )
    .statement()
    .await?;

    Ok(())
}
