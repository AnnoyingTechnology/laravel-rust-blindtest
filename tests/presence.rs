use laravel::broadcast;
use laravel::testing::prelude::*;

/// Presence grants are signed with the Reverb credentials, which the other tests leave unset.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "test-app"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

#[laravel::test(app = with_reverb)]
async fn only_players_join_the_room_presence_channel(app: Application) {
    let _events = broadcast::fake();
    let subscribe = |channel: &str| json!({ "socket_id": "1234.5678", "channel_name": channel });

    app.post("/broadcasting/auth")
        .json(subscribe("presence-chatroom"))
        .await
        .assert_forbidden();

    let alice = app.post("/chat/login").form([("username", "Alice")]).await;
    let grant = app
        .post("/broadcasting/auth")
        .with_cookies_from(&alice)
        .json(subscribe("presence-chatroom"))
        .await;
    grant.assert_ok();
    let channel_data: serde_json::Value =
        serde_json::from_str(grant.json()["channel_data"].as_str().unwrap()).unwrap();
    assert_eq!(channel_data["user_info"]["username"], "Alice");
    assert!(channel_data["user_info"]["color"].is_string());
    assert!(
        grant.json()["auth"]
            .as_str()
            .unwrap()
            .starts_with("test-key:")
    );

    for channel in ["presence-lobby", "private-chatroom"] {
        app.post("/broadcasting/auth")
            .with_cookies_from(&alice)
            .json(subscribe(channel))
            .await
            .assert_forbidden();
    }
}
