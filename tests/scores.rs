use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{broadcast, db};

/// Alice finds the title of the current track, worth one point.
async fn alice_scores_a_point(app: &Application) -> laravel::Result<TestResponse> {
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year)
        VALUES ('harbor.mp3', 'Velvet Harbor', 'Coral Avenue', 'House', 2019)"
    )
    .insert()
    .await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    for message in ["/next", "velvet harbor"] {
        app.post("/chat/send-message")
            .with_cookies_from(&alice)
            .json(json!({ "message": message }))
            .await
            .assert_ok();
    }
    app.assert_database_has("users", json!({ "username": "Alice", "score": 1.0 }))
        .await;
    Ok(alice)
}

async fn alice_was_away_for(minutes: i64) -> laravel::Result<()> {
    let ago = format!("-{minutes} minutes");
    db::query!("UPDATE users SET seen_at = datetime('now', {ago}) WHERE username = 'Alice'")
        .update()
        .await?;
    Ok(())
}

#[laravel::test]
async fn a_player_back_after_30_minutes_starts_again_from_zero(
    app: Application,
) -> laravel::Result<()> {
    let events = broadcast::fake();
    let alice = alice_scores_a_point(&app).await?;
    alice_was_away_for(31).await?;

    // Before Alice comes back, the others already see her at zero.
    let bob = app.post("/chat/login").form([("username", "Bob")]).await;
    app.post("/chat/send-message")
        .with_cookies_from(&bob)
        .json(json!({ "message": "coral avenue" }))
        .await
        .assert_ok();
    let scores = events.broadcast_named("scores.increase");
    assert_eq!(
        scores.last().unwrap().payload["scores"],
        json!([{ "username": "Bob", "score": 1.0 }, { "username": "Alice", "score": 0.0 }])
    );

    app.get("/chat").with_cookies_from(&alice).await.assert_ok();
    app.assert_database_has("users", json!({ "username": "Alice", "score": 0.0 }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_player_back_within_30_minutes_keeps_their_score(
    app: Application,
) -> laravel::Result<()> {
    let alice = alice_scores_a_point(&app).await?;
    alice_was_away_for(29).await?;

    app.get("/chat")
        .with_cookies_from(&alice)
        .await
        .assert_ok()
        .assert_see_html(r#"data-scores='[{"username":"Alice","score":1.0}]'"#);
    app.assert_database_has("users", json!({ "username": "Alice", "score": 1.0 }))
        .await;
    Ok(())
}
