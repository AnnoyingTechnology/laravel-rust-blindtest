use laravel::testing::prelude::*;
use laravel::{broadcast, db};

const ANSWERS: [&str; 3] = ["Velvet Harbor", "Coral Avenue", "Lumen"];
const HIDDEN_TITLE: &str = r#"class="hidden-answer">Title hidden</span>"#;
const HIDDEN_ARTIST: &str = r#"class="hidden-answer">Artist hidden</span>"#;

#[laravel::test]
async fn the_room_reveals_an_answer_only_once_found(app: Application) -> laravel::Result<()> {
    let events = broadcast::fake();
    db::query!(
        "INSERT INTO tracks (file, name, artist, remix, genre, year)
        VALUES ('harbor.mp3', 'Velvet Harbor', 'Coral Avenue', 'Lumen', 'House', 2019)"
    )
    .insert()
    .await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let send = async |message: &str| {
        app.post("/chat/send-message")
            .with_cookies_from(&alice)
            .json(json!({ "message": message }))
            .await
            .assert_ok();
    };
    let room = async || app.get("/chat").with_cookies_from(&alice).await;

    for message in ["/next", "/clue", "/artwork", "/ff"] {
        send(message).await;
    }
    let page = room().await;
    page.assert_ok()
        .assert_see_html(HIDDEN_TITLE)
        .assert_see_html(HIDDEN_ARTIST);
    for answer in ANSWERS {
        page.assert_dont_see(answer);
    }
    // This track has no file, so /artwork above revealed nothing. Mark its cover as shown.
    page.assert_dont_see("/artwork?");
    db::query!("UPDATE tracks SET is_artwork_shown = 1")
        .update()
        .await?;
    room()
        .await
        .assert_see(r#"<img src="http://localhost/track/1/artwork?signature="#);
    for name in [
        "user.joined",
        "user.message",
        "track.new",
        "track.clues",
        "track.fastforward",
        "room.notice",
    ] {
        for event in events.broadcast_named(name) {
            for answer in ANSWERS {
                assert!(
                    !event.payload.to_string().contains(answer),
                    "{name} leaks {answer}"
                );
            }
        }
    }

    send("coral avenue").await;
    let found = events.broadcast_named("track.found");
    assert_eq!(found[0].payload["found"], "artist");
    assert_eq!(found[0].payload["answer"], "Coral Avenue");
    room()
        .await
        .assert_see("Coral Avenue")
        .assert_see_html(HIDDEN_TITLE)
        .assert_dont_see_html(HIDDEN_ARTIST)
        .assert_dont_see("Velvet Harbor")
        .assert_dont_see("Lumen");

    send("/giveup").await;
    room()
        .await
        .assert_see("Velvet Harbor")
        .assert_see("(Lumen)")
        .assert_see("Coral Avenue")
        .assert_dont_see("hidden-answer");
    Ok(())
}
