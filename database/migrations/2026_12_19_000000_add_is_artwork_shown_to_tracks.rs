use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Set by /artwork for the current track, so the cover stays private until then.
    tx.schema()
        .alter("tracks", |table| {
            table.integer("is_artwork_shown").default(0);
        })
        .await
}
