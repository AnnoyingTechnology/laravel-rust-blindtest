use id3::frame::{Picture, PictureType};
use id3::{Tag, TagLike, Version};
use laravel::testing::prelude::*;
use laravel::{broadcast, db};

const COVER: &[u8] = b"\x89PNG\r\n\x1a\nnot a real picture";

/// An application whose storage/app/music is a new, empty temporary directory.
fn with_music() -> Application {
    let base = std::env::temp_dir().join(format!("blindtest-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(base.join("storage/app/music")).unwrap();
    app::testing::configure()
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .create()
}

fn add_mp3(file: &str, cover: Option<&[u8]>) {
    let path = laravel::config().app.storage_path("app/music").join(file);
    std::fs::write(&path, b"").unwrap();
    let mut tag = Tag::new();
    tag.set_title("Night Dance");
    if let Some(cover) = cover {
        tag.add_frame(Picture {
            mime_type: "image/png".into(),
            picture_type: PictureType::CoverFront,
            description: String::new(),
            data: cover.to_vec(),
        });
    }
    tag.write_to_path(&path, Version::Id3v24).unwrap();
}

#[laravel::test(app = with_music)]
async fn the_artwork_costs_like_a_clue_and_shows_only_for_the_current_track(
    app: Application,
) -> laravel::Result<()> {
    let events = broadcast::fake();
    add_mp3("cover.mp3", Some(COVER));
    add_mp3("plain.mp3", None);
    db::query!(
        "INSERT INTO tracks (file, name, artist, is_current)
        VALUES ('cover.mp3', 'Night Dance', 'Moon', 1), ('plain.mp3', 'Other Song', 'Sun', 0)"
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

    send("/artwork").await;
    send("/artwork").await;
    let shown = events.broadcast_named("track.artwork");
    assert_eq!(shown.len(), 2);
    // Each cover is a line of the chat log, which players may react to.
    assert!(shown.iter().all(|event| event.payload["uuid"].is_string()));
    app.assert_database_has(
        "tracks",
        json!({ "file": "cover.mp3", "is_artwork_shown": 1, "scoring_factor": 0.75 }),
    )
    .await;

    let url = shown[0].payload["url"].as_str().unwrap();
    let cover = app.get(url).with_cookies_from(&alice).await;
    cover
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header_contains("cache-control", "no-store");
    assert_eq!(cover.bytes().as_ref(), COVER);
    let unsigned = url.split('?').next().unwrap();
    app.get(unsigned)
        .with_cookies_from(&alice)
        .await
        .assert_forbidden();

    // A link from an earlier round doesn't show the cover before someone asks for it again.
    db::query!("UPDATE tracks SET is_artwork_shown = 0")
        .update()
        .await?;
    app.get(url)
        .with_cookies_from(&alice)
        .await
        .assert_not_found();

    db::query!("UPDATE tracks SET is_current = 0 WHERE file = 'cover.mp3'")
        .update()
        .await?;
    db::query!("UPDATE tracks SET is_current = 1 WHERE file = 'plain.mp3'")
        .update()
        .await?;
    send("/artwork").await;
    let notices = events.broadcast_named("room.notice");
    assert_eq!(
        notices[0].payload,
        json!({ "message": "This track has no artwork." })
    );
    assert_eq!(events.broadcast_named("track.artwork").len(), 2);
    app.assert_database_has(
        "tracks",
        json!({ "file": "plain.mp3", "is_artwork_shown": 0, "scoring_factor": 1 }),
    )
    .await;

    // Delete only what this test created, and directories only once empty.
    let music = laravel::config().app.storage_path("app/music");
    for file in ["cover.mp3", "plain.mp3"] {
        std::fs::remove_file(music.join(file))?;
    }
    for directory in music.ancestors().take(4) {
        std::fs::remove_dir(directory)?;
    }
    Ok(())
}
