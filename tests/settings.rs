use id3::{Tag, TagLike, Version};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{broadcast, db};
use serde_json::Value;

/// A library from 1995 to 2010, with a track without a year. Its popular genres are "house",
/// "deep", "jazz", and "techno".
async fn add_library() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year)
        VALUES ('deep.mp3', 'Velvet Harbor', 'Coral Avenue', 'Deep House', 1995),
               ('techno.mp3', 'Night Dance', 'Moon', 'Techno', 2005),
               ('house.mp3', 'Lumen', 'Sun', 'House', 2010),
               ('jazz.mp3', 'Blue Hour', 'Star', 'Jazz', NULL)"
    )
    .insert()
    .await?;
    Ok(())
}

async fn change_settings(
    app: &Application,
    player: &TestResponse,
    settings: Value,
) -> TestResponse {
    app.post("/chat/settings")
        .with_cookies_from(player)
        .json(settings)
        .await
}

async fn send(app: &Application, player: &TestResponse, message: &str) {
    app.post("/chat/send-message")
        .with_cookies_from(player)
        .json(json!({ "message": message }))
        .await
        .assert_ok();
}

/// The file of the track playing.
async fn current_file() -> laravel::Result<Option<String>> {
    db::query!("SELECT file FROM tracks WHERE is_current = 1")
        .select_one_as::<String>()
        .await
}

#[laravel::test]
async fn only_players_change_the_settings_within_the_library(
    app: Application,
) -> laravel::Result<()> {
    let events = broadcast::fake();
    add_library().await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let valid = json!({ "genres": ["house"], "from_year": 1995, "to_year": 2005 });

    app.post("/chat/settings")
        .json(valid.clone())
        .await
        .assert_unauthorized();
    app.post("/chat/settings")
        .with_cookies_from(&alice)
        .header("sec-fetch-site", "cross-site")
        .json(valid.clone())
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    // Genres come from the library's popular genres, each once.
    for genres in [
        json!(["polka"]),
        json!(["House"]),
        json!(["house", "house"]),
    ] {
        change_settings(
            &app,
            &alice,
            json!({ "genres": genres, "from_year": 1995, "to_year": 2010 }),
        )
        .await
        .assert_unprocessable();
    }
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz", "polka"], "from_year": 1995, "to_year": 2010 }),
    )
    .await
    .assert_invalid_messages(&[("genres.1", "The selected genre is invalid.")]);

    // Years come from the library's range, the first year no later than the last.
    for (from, to, field) in [
        (1994, 2010, "from_year"),
        (1995, 2011, "to_year"),
        (2005, 1995, "to_year"),
    ] {
        change_settings(
            &app,
            &alice,
            json!({ "genres": [], "from_year": from, "to_year": to }),
        )
        .await
        .assert_invalid(&[field]);
    }
    change_settings(&app, &alice, json!({ "genres": [] }))
        .await
        .assert_invalid(&["from_year", "to_year"]);
    assert!(events.broadcast_named("room.settings").is_empty());

    change_settings(&app, &alice, valid).await.assert_ok();
    // A single year is a period too.
    change_settings(
        &app,
        &alice,
        json!({ "genres": [], "from_year": 2005, "to_year": 2005 }),
    )
    .await
    .assert_ok();
    app.assert_database_has(
        "room_settings",
        json!({ "genres": "[]", "from_year": 2005, "to_year": 2005 }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_library_without_years_has_no_period_to_choose(app: Application) -> laravel::Result<()> {
    db::query!("INSERT INTO tracks (file, name, artist, genre) VALUES ('jazz.mp3', 'Blue Hour', 'Star', 'Jazz')")
        .insert()
        .await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;

    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz"], "from_year": 1995, "to_year": 1995 }),
    )
    .await
    .assert_invalid(&["from_year", "to_year"]);
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz"], "from_year": null, "to_year": null }),
    )
    .await
    .assert_ok();
    app.get("/chat")
        .with_cookies_from(&alice)
        .await
        .assert_ok()
        .assert_see_html(r#"title="Jazz">Jazz</span>"#)
        .assert_dont_see_html(r#"id="fromYear""#);
    Ok(())
}

#[laravel::test]
async fn every_player_sees_the_settings_and_a_reload_keeps_them(
    app: Application,
) -> laravel::Result<()> {
    let events = broadcast::fake();
    add_library().await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let bob = app.post("/chat/login").form([("username", "Bob")]).await;

    // Before anyone chooses, the room plays every track.
    app.get("/chat")
        .with_cookies_from(&bob)
        .await
        .assert_ok()
        .assert_see_html(r#"<span id="settingsSummary" class="settings-summary text-info text-truncate" title="" hidden></span>"#)
        .assert_see_html(r#"id="fromYear" class="form-range" min="1995" max="2010" value="1995">"#)
        .assert_see_html(r#"id="toYear" class="form-range" min="1995" max="2010" value="2010">"#)
        .assert_dont_see_html("checked");

    change_settings(
        &app,
        &alice,
        json!({ "genres": ["house", "techno"], "from_year": 1995, "to_year": 2005 }),
    )
    .await
    .assert_ok();
    let update = events.broadcast_named("room.settings").pop().unwrap();
    assert_eq!(update.channels, ["chatroom"]);
    assert_eq!(
        update.payload,
        json!({
            "genres": ["house", "techno"],
            "from_year": 1995,
            "to_year": 2005,
            "summary": "House, Techno · 1995–2005",
        })
    );
    // A setting changes the room without a line in the chat log.
    assert!(update.payload.get("uuid").is_none());

    let page = app.get("/chat").with_cookies_from(&bob).await;
    page.assert_ok()
        .assert_see_html(r#"title="House, Techno · 1995–2005">House, Techno · 1995–2005</span>"#)
        .assert_see_html(r#"value="house" autocomplete="off" checked>"#)
        .assert_see_html(r#"value="techno" autocomplete="off" checked>"#)
        .assert_see_html(r#"id="fromYear" class="form-range" min="1995" max="2010" value="1995">"#)
        .assert_see_html(r#"id="toYear" class="form-range" min="1995" max="2010" value="2005">"#);
    assert_eq!(page.text().matches(" checked>").count(), 2);

    // The full period and no genre play every track again.
    change_settings(
        &app,
        &bob,
        json!({ "genres": [], "from_year": 1995, "to_year": 2010 }),
    )
    .await
    .assert_ok();
    assert_eq!(
        events
            .broadcast_named("room.settings")
            .pop()
            .unwrap()
            .payload,
        json!({ "genres": [], "from_year": 1995, "to_year": 2010, "summary": null })
    );
    Ok(())
}

#[laravel::test]
async fn next_draws_only_the_tracks_the_settings_allow(app: Application) -> laravel::Result<()> {
    let events = broadcast::fake();
    add_library().await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;

    // "house" matches part of a genre, as /next house does: Deep House in 1995 and House in 2010.
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["house"], "from_year": 1995, "to_year": 2010 }),
    )
    .await
    .assert_ok();
    for _ in 0..12 {
        send(&app, &alice, "/next").await;
        let file = current_file().await?.unwrap();
        assert!(["deep.mp3", "house.mp3"].contains(&file.as_str()), "{file}");
    }

    // At the full period, a track without a year plays.
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz"], "from_year": 1995, "to_year": 2010 }),
    )
    .await
    .assert_ok();
    send(&app, &alice, "/next").await;
    assert_eq!(current_file().await?.as_deref(), Some("jazz.mp3"));

    // A narrower period leaves it out. With no track to draw, the round goes on.
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz"], "from_year": 1995, "to_year": 2009 }),
    )
    .await
    .assert_ok();
    let new_tracks = events.broadcast_named("track.new").len();
    send(&app, &alice, "/next").await;
    assert_eq!(current_file().await?.as_deref(), Some("jazz.mp3"));
    assert_eq!(events.broadcast_named("track.new").len(), new_tracks);
    assert_eq!(
        events.broadcast_named("room.notice").pop().unwrap().payload,
        json!({ "message": "No track matches the room's settings." })
    );

    // Two genres draw either, within the period.
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["techno", "deep"], "from_year": 2000, "to_year": 2010 }),
    )
    .await
    .assert_ok();
    send(&app, &alice, "/next").await;
    assert_eq!(current_file().await?.as_deref(), Some("techno.mp3"));
    Ok(())
}

#[laravel::test]
async fn next_with_a_genre_or_a_year_ignores_the_settings(app: Application) -> laravel::Result<()> {
    add_library().await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["techno"], "from_year": 2000, "to_year": 2005 }),
    )
    .await
    .assert_ok();

    send(&app, &alice, "/next jazz").await;
    assert_eq!(current_file().await?.as_deref(), Some("jazz.mp3"));
    send(&app, &alice, "/next 1995").await;
    assert_eq!(current_file().await?.as_deref(), Some("deep.mp3"));
    send(&app, &alice, "/next").await;
    assert_eq!(current_file().await?.as_deref(), Some("techno.mp3"));
    Ok(())
}

/// An application whose storage/app/music is a new, empty temporary directory.
fn with_music() -> Application {
    let base = std::env::temp_dir().join(format!("blindtest-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(base.join("storage/app/music")).unwrap();
    app::testing::configure()
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .create()
}

#[laravel::test(app = with_music)]
async fn a_new_library_resets_the_settings(app: Application) -> laravel::Result<()> {
    add_library().await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    change_settings(
        &app,
        &alice,
        json!({ "genres": ["jazz"], "from_year": 2000, "to_year": 2005 }),
    )
    .await
    .assert_ok();

    // The settings chose among the previous library's genres and years.
    let music = laravel::config().app.storage_path("app/music");
    let file = music.join("swing.mp3");
    std::fs::write(&file, b"")?;
    let mut tag = Tag::new();
    tag.set_title("Swing Low");
    tag.set_artist("Comet");
    tag.write_to_path(&file, Version::Id3v24).unwrap();
    app.command("music:scan").await.assert_successful();
    app.assert_database_has(
        "room_settings",
        json!({ "genres": "[]", "from_year": null, "to_year": null }),
    )
    .await;

    // Delete only what this test created, and directories only once empty.
    std::fs::remove_file(&file)?;
    for directory in music.ancestors().take(4) {
        std::fs::remove_dir(directory)?;
    }
    Ok(())
}
