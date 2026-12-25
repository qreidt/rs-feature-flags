use laravel::db::Transaction;

/// The cache is in Redis now.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().drop("cache").await?;
    tx.schema().drop("cache_locks").await
}
