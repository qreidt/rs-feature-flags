use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // One row per reader and hour. PostgreSQL lets nulls repeat in a unique index, so each index
    // only ever matches its own kind of reader.
    tx.schema()
        .create("reader_usage", |table| {
            table.id();
            table.foreign_id("sdk_connection_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("api_key_id").nullable().constrained().cascade_on_delete();
            table.timestamp("hour");
            table.big_integer("requests");
            table.big_integer("unchanged");
            table.unique(["sdk_connection_id", "hour"]);
            table.unique(["api_key_id", "hour"]);
            table.index(["hour"]);
            table.check(
                "reader_usage_one_reader_check",
                (col("sdk_connection_id").is_not_null() & col("api_key_id").is_null())
                    | (col("sdk_connection_id").is_null() & col("api_key_id").is_not_null()),
            );
        })
        .await
}
