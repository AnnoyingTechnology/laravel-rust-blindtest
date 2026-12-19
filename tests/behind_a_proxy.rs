use laravel::db;
use laravel::testing::prelude::*;

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "127.0.0.1")
        .with_env("REVERB_BROWSER_URL", "https://blindtest.example")
        .create()
}

#[laravel::test(app = behind_a_proxy)]
async fn a_trusted_proxy_makes_track_links_https(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO tracks (file, name, artist, genre, year, is_current)
        VALUES ('dance.mp3', 'Night Dance', 'Moon', 'House', 2004, 1)"
    )
    .insert()
    .await?;
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;

    app.get("/chat")
        .with_cookies_from(&alice)
        .with_ip([127, 0, 0, 1])
        .header("x-forwarded-proto", "https")
        .await
        .assert_see(r#"src="https://"#);
    app.get("/chat")
        .with_cookies_from(&alice)
        .with_ip([203, 0, 113, 7])
        .header("x-forwarded-proto", "https")
        .await
        .assert_see(r#"src="http://"#);
    Ok(())
}

#[laravel::test(app = behind_a_proxy)]
async fn browsers_reach_reverb_at_its_browser_url(app: Application) {
    let alice = app.post("/chat/login").form([("username", "Alice")]).await;

    app.get("/chat")
        .with_cookies_from(&alice)
        .await
        .assert_see(r#"<meta name="reverb-endpoint" content="https://blindtest.example">"#);
}
