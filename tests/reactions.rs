use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{broadcast, db};

/// The id of the latest chat line that the event added.
fn latest_line(events: &broadcast::BroadcastFake, name: &str) -> String {
    let lines = events.broadcast_named(name);
    let uuid = &lines.last().expect("a line").payload["uuid"];
    uuid.as_str().expect("a line id").to_owned()
}

async fn react(app: &Application, player: &TestResponse, uuid: &str, emoji: &str) -> TestResponse {
    app.post("/chat/react")
        .with_cookies_from(player)
        .json(json!({ "uuid": uuid, "emoji": emoji }))
        .await
}

#[laravel::test]
async fn players_toggle_their_reactions_and_everyone_sees_who_reacted(app: Application) {
    let events = broadcast::fake();
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let bob = app.post("/chat/login").form([("username", "Bob")]).await;
    app.post("/chat/send-message")
        .with_cookies_from(&alice)
        .json(json!({ "message": "hello" }))
        .await
        .assert_ok();
    let hello = latest_line(&events, "user.message");
    let updates = || events.broadcast_named("line.reactions");

    react(&app, &alice, &hello, "😂").await.assert_ok();
    let update = updates().pop().unwrap();
    assert_eq!(update.channels, ["chatroom"]);
    assert_eq!(
        update.payload,
        json!({
            "uuid": hello,
            "reactions": [{ "emoji": "😂", "count": 1, "players": ["Alice"] }],
        })
    );

    // Reactions keep the picker's order, and each one lists its players in the order they reacted.
    react(&app, &bob, &hello, "❤️").await.assert_ok();
    react(&app, &bob, &hello, "😂").await.assert_ok();
    assert_eq!(
        updates().pop().unwrap().payload["reactions"],
        json!([
            { "emoji": "😂", "count": 2, "players": ["Alice", "Bob"] },
            { "emoji": "❤️", "count": 1, "players": ["Bob"] },
        ])
    );

    // Reacting again with the same emoji takes the reaction back.
    react(&app, &alice, &hello, "😂").await.assert_ok();
    react(&app, &bob, &hello, "😂").await.assert_ok();
    assert_eq!(
        updates().pop().unwrap().payload["reactions"],
        json!([{ "emoji": "❤️", "count": 1, "players": ["Bob"] }])
    );
    react(&app, &bob, &hello, "❤️").await.assert_ok();
    assert_eq!(updates().pop().unwrap().payload["reactions"], json!([]));
    assert_eq!(updates().len(), 6);
}

#[laravel::test]
async fn every_line_the_room_adds_takes_reactions(app: Application) -> laravel::Result<()> {
    let events = broadcast::fake();
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year)
        VALUES ('harbor.mp3', 'Velvet Harbor', 'Coral Avenue', 'House', 2019)"
    )
    .insert()
    .await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    for message in ["/next", "/clue", "/giveup", "/reset"] {
        app.post("/chat/send-message")
            .with_cookies_from(&alice)
            .json(json!({ "message": message }))
            .await
            .assert_ok();
    }

    let lines = [
        "user.joined",
        "user.message",
        "track.new",
        "track.clues",
        "track.giveup",
        "scores.reset",
    ]
    .map(|name| latest_line(&events, name));
    for uuid in &lines {
        react(&app, &alice, uuid, "🔥").await.assert_ok();
    }
    let reacted: Vec<_> = events
        .broadcast_named("line.reactions")
        .into_iter()
        .map(|update| update.payload["uuid"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(reacted, lines);
    Ok(())
}

#[laravel::test]
async fn reactions_need_a_player_a_known_line_and_one_of_the_seven_emojis(app: Application) {
    let events = broadcast::fake();
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let joined = latest_line(&events, "user.joined");

    app.post("/chat/react")
        .json(json!({ "uuid": joined, "emoji": "👍" }))
        .await
        .assert_unauthorized();
    app.post("/chat/react")
        .with_cookies_from(&alice)
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "uuid": joined, "emoji": "👍" }))
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    // A heart without its emoji variation selector is another character.
    for emoji in ["🙂", "❤", "thumbs up", ""] {
        react(&app, &alice, &joined, emoji)
            .await
            .assert_unprocessable()
            .assert_invalid(&["emoji"]);
    }
    react(&app, &alice, "not-a-line", "👍")
        .await
        .assert_invalid(&["uuid"]);
    react(&app, &alice, &laravel::str::uuid().to_string(), "👍")
        .await
        .assert_invalid_messages(&[("uuid", "too old for reactions")]);
    assert!(events.broadcast_named("line.reactions").is_empty());

    for emoji in ["😂", "😆", "❤️", "👍", "👎", "😮", "🔥"] {
        react(&app, &alice, &joined, emoji).await.assert_ok();
    }
    let update = events.broadcast_named("line.reactions").pop().unwrap();
    assert_eq!(update.payload["reactions"].as_array().unwrap().len(), 7);
}

#[laravel::test]
async fn the_room_remembers_the_reactions_of_the_latest_300_lines(app: Application) {
    let events = broadcast::fake();
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let joined = latest_line(&events, "user.joined");

    for sent in 1..=300 {
        app.post("/chat/send-message")
            .with_cookies_from(&alice)
            .json(json!({ "message": "la la la" }))
            .await
            .assert_ok();
        // The chat throttle allows 45 messages a minute.
        if sent % 45 == 0 {
            app.travel(1.minutes());
        }
    }
    let messages = events.broadcast_named("user.message");
    assert_eq!(messages.len(), 300);

    react(&app, &alice, &joined, "👍")
        .await
        .assert_invalid_messages(&[("uuid", "too old for reactions")]);
    let oldest = messages[0].payload["uuid"].as_str().unwrap();
    react(&app, &alice, oldest, "👍").await.assert_ok();
}
