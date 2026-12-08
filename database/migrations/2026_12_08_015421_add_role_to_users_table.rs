use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").length(16).default("viewer");
        })
        .await?;

    // In v1 every user could change everything, so nobody loses access.
    tx.query("UPDATE users SET role = 'admin'").statement().await?;

    Ok(())
}
