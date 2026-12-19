use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The current track's latest /clue for each answer, so the player keeps it after a reload and
    // the next clue reveals more. /next clears them.
    tx.schema()
        .alter("tracks", |table| {
            table.text("name_clue").nullable();
            table.text("artist_clue").nullable();
            table.text("remix_clue").nullable();
        })
        .await
}
