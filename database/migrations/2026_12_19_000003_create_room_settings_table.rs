use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The settings every player shares, which choose the tracks a plain /next draws: words from
    // the library's popular genres, none for all of them, and a period. See RoomSettings.
    tx.schema()
        .create("room_settings", |table| {
            table.id();
            table.json("genres");
            table.integer("from_year").nullable();
            table.integer("to_year").nullable();
        })
        .await?;

    // Its one row starts with every genre and, without years, the library's full period.
    query!(tx, "INSERT INTO room_settings (id, genres) VALUES (1, '[]')")
        .insert()
        .await?;
    Ok(())
}
