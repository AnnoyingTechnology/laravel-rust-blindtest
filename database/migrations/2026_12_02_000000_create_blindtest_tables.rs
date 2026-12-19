use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The PHP tables have the same columns. A copied database keeps its library and scores.
    query!(tx, "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        username TEXT NOT NULL UNIQUE,
        score REAL NOT NULL DEFAULT 0,
        color TEXT NOT NULL UNIQUE,
        created_at DATETIME,
        updated_at DATETIME
    )").statement().await?;

    query!(tx, "CREATE TABLE IF NOT EXISTS tracks (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        file TEXT NOT NULL UNIQUE,
        name TEXT NOT NULL,
        artist TEXT NOT NULL,
        remix TEXT,
        year INTEGER,
        genre TEXT,
        is_current INTEGER NOT NULL DEFAULT 0,
        is_name_found INTEGER NOT NULL DEFAULT 0,
        is_artist_found INTEGER NOT NULL DEFAULT 0,
        is_remix_found INTEGER NOT NULL DEFAULT 0,
        scoring_factor REAL NOT NULL DEFAULT 1,
        created_at DATETIME,
        updated_at DATETIME
    )").statement().await?;

    // PHP stored the points earned, such as 0.75 after a clue, in the found flags.
    query!(tx, "UPDATE tracks
        SET is_name_found = is_name_found <> 0, is_artist_found = is_artist_found <> 0,
            is_remix_found = is_remix_found <> 0").update().await?;

    query!(tx, "UPDATE tracks
        SET is_current = 0, is_name_found = 0, is_artist_found = 0, is_remix_found = 0,
            scoring_factor = 1
        WHERE is_current = 1 AND id <> (SELECT MIN(id) FROM tracks WHERE is_current = 1)")
        .update().await?;

    query!(tx, "CREATE UNIQUE INDEX IF NOT EXISTS tracks_single_current
        ON tracks (is_current) WHERE is_current = 1").statement().await?;
    Ok(())
}
