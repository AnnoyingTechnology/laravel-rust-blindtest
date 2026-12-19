use laravel::testing::prelude::*;
use laravel::{broadcast, db};

const ANSWERS: [&str; 3] = ["Velvet Harbor", "Coral Avenue", "Lumen"];
const HIDDEN_TITLE: &str =
    r#"<span id="playerName" data-placeholder="Title hidden" class="placeholder-wave">"#;
const HIDDEN_ARTIST: &str =
    r#"<span id="playerArtist" data-placeholder="Artist hidden" class="placeholder-wave">"#;

/// The player's title line showing a clue.
fn title_clue(clue: &str) -> String {
    format!(r#"<span id="playerName" data-placeholder="Title hidden" class="clue">{clue}</span>"#)
}

/// The positions of the answer's characters that a clue shows, besides spaces. The clue must show
/// every other character as `_`, so it holds no more than those characters.
fn shown(clue: &str, answer: &str) -> Vec<usize> {
    assert_eq!(clue.chars().count(), answer.chars().count());
    let mut shown = vec![];
    for (index, (clue, answer)) in clue.chars().zip(answer.chars()).enumerate() {
        assert!(clue == answer || clue == '_', "{clue} isn't in {answer}");
        if clue == answer && answer != ' ' {
            shown.push(index);
        }
    }
    shown
}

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

    send("/next").await;
    room()
        .await
        .assert_ok()
        .assert_see_html(HIDDEN_TITLE)
        .assert_see_html(HIDDEN_ARTIST)
        .assert_see_html(r#"<span id="playerRemix"></span>"#);

    for message in ["/clue", "/artwork", "/ff"] {
        send(message).await;
    }
    // A clue shows about a fifth of each answer's characters, in the page as in the event.
    let clue = &events.broadcast_named("track.clues")[0].payload;
    let (name, artist, remix) = (
        clue["name"].as_str().unwrap(),
        clue["artist"].as_str().unwrap(),
        clue["remix"].as_str().unwrap(),
    );
    assert_eq!(shown(name, "Velvet Harbor").len(), 3);
    assert_eq!(shown(artist, "Coral Avenue").len(), 3);
    assert_eq!(shown(remix, "Lumen").len(), 1);
    let page = room().await;
    page.assert_ok()
        .assert_see_html(&title_clue(name))
        .assert_see_html(&format!(r#"class="clue">{artist}</span>"#))
        .assert_see_html(&format!(
            r#"<span id="playerRemix" class="clue">({remix})</span>"#
        ))
        .assert_dont_see_html("placeholder-wave");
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

    // A found answer takes the place of its clue.
    send("coral avenue").await;
    let found = events.broadcast_named("track.found");
    assert_eq!(found[0].payload["found"], "artist");
    assert_eq!(found[0].payload["answer"], "Coral Avenue");
    room()
        .await
        .assert_see_html(
            r#"<span id="playerArtist" data-placeholder="Artist hidden">Coral Avenue</span>"#,
        )
        .assert_dont_see_html(&format!(r#"class="clue">{artist}</span>"#))
        .assert_see_html(&title_clue(name))
        .assert_dont_see("Velvet Harbor")
        .assert_dont_see("Lumen");

    send("/giveup").await;
    room()
        .await
        .assert_see("Velvet Harbor")
        .assert_see_html(r#"<span id="playerRemix">(Lumen)</span>"#)
        .assert_see("Coral Avenue")
        .assert_dont_see_html(r#"class="clue""#)
        .assert_dont_see_html("placeholder-wave");
    Ok(())
}

#[laravel::test]
async fn each_clue_adds_to_the_last_until_the_next_track(app: Application) -> laravel::Result<()> {
    let events = broadcast::fake();
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year)
        VALUES ('harbor.mp3', 'Velvet Harbor', 'Coral Avenue', 'House', 2019)"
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

    for message in ["/next", "/clue", "/clue"] {
        send(message).await;
    }
    let clues = events.broadcast_named("track.clues");
    let first = clues[0].payload["name"].as_str().unwrap();
    let second = clues[1].payload["name"].as_str().unwrap();
    let (first_shown, second_shown) = (
        shown(first, "Velvet Harbor"),
        shown(second, "Velvet Harbor"),
    );
    assert_eq!(first_shown.len(), 3);
    assert_eq!(second_shown.len(), 6);
    assert!(first_shown.iter().all(|index| second_shown.contains(index)));
    // A track without a remix gets no remix clue.
    assert!(clues[1].payload["remix"].is_null());
    app.assert_database_has("tracks", json!({ "scoring_factor": 0.5 }))
        .await;

    // A reload shows the latest clue.
    room()
        .await
        .assert_see_html(&title_clue(second))
        .assert_see_html(r#"<span id="playerRemix"></span>"#);

    // The next track starts again from placeholders, and its first clue from scratch.
    send("/next").await;
    room()
        .await
        .assert_see_html(HIDDEN_TITLE)
        .assert_see_html(HIDDEN_ARTIST)
        .assert_dont_see_html(r#"class="clue""#);
    send("/clue").await;
    let third = events.broadcast_named("track.clues")[2].payload["name"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(shown(&third, "Velvet Harbor").len(), 3);
    Ok(())
}
