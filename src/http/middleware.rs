use laravel::auth::Authenticated;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::Player;

/// Every request from a player shows they are still in the game. See `Player::mark_active`.
#[middleware]
pub async fn mark_player_active(
    player: Authenticated<Player>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    player.mark_active().await?;
    Ok(next.run(request).await)
}
