use laravel::auth::{Authenticatable, UserProvider};
use laravel::db;
use laravel::hash::PasswordHash;
use serde::Serialize;

/// A player without a request for this long has left the game. Reverb's WebSocket pings never reach
/// the app, but a player's browser fetches each new track's audio, sends messages and loads the room.
const AWAY: &str = "-30 minutes";

#[derive(Clone, db::FromRow)]
pub struct Player {
    pub id: i64,
    pub username: String,
    pub color: String,
}

#[derive(db::FromRow, Serialize)]
pub struct Score {
    username: String,
    score: f64,
}

impl Player {
    pub async fn join(username: &str) -> laravel::Result<Self> {
        let lower = username.to_lowercase();
        let mut chars = lower.chars();
        let first = chars.next().expect("validated username is nonempty");
        let username = format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
        // Retrying keeps the original schema's unique color constraint.
        for _ in 0..16 {
            let color = format!(
                "#{:02x}{:02x}{:02x}",
                rand::random_range(148..=255_u8),
                rand::random_range(148..=255_u8),
                rand::random_range(148..=255_u8)
            );
            if let Some(player) = db::query!(
                "INSERT INTO users (username, color, created_at, updated_at)
                VALUES ({username}, {color}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
                ON CONFLICT(username) DO UPDATE SET username = excluded.username
                ON CONFLICT(color) DO NOTHING
                RETURNING id, username, color"
            )
            .select_one_as()
            .await?
            {
                return Ok(player);
            }
        }
        Err(std::io::Error::other("Could not allocate a player color").into())
    }

    /// Records a request from the player. Someone back after being away starts again from zero,
    /// so each game, such as an evening with friends, has its own scores.
    pub async fn mark_active(&self) -> laravel::Result<()> {
        let id = self.id;
        // SET reads the row's previous values, so the score depends on the previous seen_at.
        db::query!(
            "UPDATE users
            SET score = CASE WHEN seen_at >= datetime('now', {AWAY}) THEN score ELSE 0 END,
                seen_at = CURRENT_TIMESTAMP
            WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    /// The scores of the current game: a player who is away counts as zero before coming back.
    pub async fn leaderboard() -> laravel::Result<Vec<Score>> {
        db::query!(
            "SELECT username,
                CASE WHEN seen_at >= datetime('now', {AWAY}) THEN score ELSE 0 END AS score
            FROM users ORDER BY score DESC, username"
        )
        .select_as()
        .await
    }
}

impl Authenticatable for Player {
    type Id = i64;
    const LOGIN_FIELD: &'static str = "username";

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

pub struct Players;

impl UserProvider for Players {
    type User = Player;

    async fn find(&self, id: &i64) -> laravel::Result<Option<Player>> {
        db::query!("SELECT id, username, color FROM users WHERE id = {id}")
            .select_one_as()
            .await
    }

    async fn find_for_login(&self, _: &str) -> laravel::Result<Option<Player>> {
        Ok(None)
    }

    async fn update_password(&self, _: &Player, _: &PasswordHash) -> laravel::Result<()> {
        Err(std::io::Error::other("Blindtest players use nickname sessions").into())
    }

    async fn update_remember_token(&self, _: &Player, _: &str) -> laravel::Result<()> {
        Err(std::io::Error::other("Blindtest players use nickname sessions").into())
    }
}
