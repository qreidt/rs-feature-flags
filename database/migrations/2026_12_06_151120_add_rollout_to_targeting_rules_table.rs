use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("targeting_rules", |table| {
            table.integer("rollout_percentage").nullable();
            table.string("hash_attribute").default("id");
        })
        .await
}
