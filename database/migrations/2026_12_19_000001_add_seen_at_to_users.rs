use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The player's latest request. A score lapses after 30 minutes away: see Player::mark_active.
    tx.schema()
        .alter("users", |table| {
            table.timestamp("seen_at").nullable();
        })
        .await
}
