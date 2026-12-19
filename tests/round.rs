use laravel::testing::prelude::*;
use laravel::{broadcast, db};

#[laravel::test]
async fn two_players_share_the_round_and_each_answer_is_awarded_once(
    app: Application,
) -> laravel::Result<()> {
    let events = broadcast::fake();
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year)
        VALUES ('dance.mp3', 'Night Dance', 'Moon', 'House', 2004),
               ('other.mp3', 'Other Song', 'Other Artist', 'Rock', 1999)"
    )
    .insert()
    .await?;

    app.get("/chat").await.assert_redirect_to("/");
    app.post("/chat/send-message")
        .json(json!({"message": "Hello"}))
        .await
        .assert_status(401);
    app.post("/chat/login")
        .json(json!({"username": "x"}))
        .await
        .assert_status(422);
    let alice = app.post("/chat/login").form([("username", "ALICE")]).await;
    alice.assert_redirect_to("/chat");
    let bob = app.post("/chat/login").form([("username", "Bob")]).await;
    bob.assert_redirect_to("/chat");
    app.get("/chat")
        .with_cookies_from(&alice)
        .await
        .assert_ok()
        .assert_see(r#"<meta name="reverb-key" content="test-key">"#)
        .assert_see(r#"<meta name="reverb-endpoint" content="https://game.test:6001">"#);

    for (session, message) in [
        (&alice, "/next 2007 house"),
        (&bob, "/clue"),
        (&alice, "Night Dance"),
        (&bob, "Night Dance"),
    ] {
        app.post("/chat/send-message")
            .with_cookies_from(session)
            .json(json!({"message": message}))
            .await
            .assert_ok()
            .assert_json(json!({"success": true}));
    }

    assert_eq!(events.broadcast_named("track.new").len(), 1);
    assert_eq!(events.broadcast_named("track.clues").len(), 1);
    assert_eq!(events.broadcast_named("track.found").len(), 1);
    app.assert_database_has(
        "tracks",
        json!({"file": "dance.mp3", "is_current": 1, "is_name_found": 1}),
    )
    .await;
    app.assert_database_has("users", json!({"username": "Alice", "score": 0.75}))
        .await;
    app.assert_database_has("users", json!({"username": "Bob", "score": 0}))
        .await;

    app.post("/chat/send-message")
        .with_cookies_from(&bob)
        .json(json!({"message": "/giveup"}))
        .await
        .assert_ok();
    app.post("/chat/send-message")
        .with_cookies_from(&alice)
        .json(json!({"message": "Moon"}))
        .await
        .assert_ok();
    assert_eq!(events.broadcast_named("track.found").len(), 1);
    assert_eq!(events.broadcast_named("track.giveup").len(), 1);

    app.post("/chat/send-message")
        .with_cookies_from(&bob)
        .json(json!({"message": "/reset"}))
        .await
        .assert_ok();
    app.assert_database_has("users", json!({"username": "Alice", "score": 0}))
        .await;
    assert_eq!(events.broadcast_named("scores.reset").len(), 1);
    Ok(())
}
