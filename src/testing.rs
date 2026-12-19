pub fn create() -> laravel::Application {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_HOST", "game.test"),
            ("REVERB_PORT", "6001"),
            ("REVERB_SCHEME", "https"),
        ])
        .refresh_database()
        .create()
}
