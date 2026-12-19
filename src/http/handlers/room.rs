use laravel::config::Section;
use laravel::config::broadcasting::ConnectionConfig;
use laravel::prelude::*;
use laravel::view::View;

use crate::chat::Emoji;
use crate::config::Echo;
use crate::models::{Player, Track};

pub async fn show(player: Authenticated<Player>, echo: Section<Echo>) -> laravel::Result<View> {
    let track = Track::current().await?;
    let url = track
        .as_ref()
        .map(|track| super::tracks::signed_url(track.id))
        .transpose()?;
    // The player widget shows only the answers found so far, so the page can't leak the others.
    let revealed = track.as_ref().map(Track::revealed).unwrap_or_default();
    let artwork = track
        .as_ref()
        .filter(|track| track.is_artwork_shown != 0)
        .map(|track| super::artwork::signed_url(track.id))
        .transpose()?;
    let genres = Track::popular_genres().await?;
    let scores = Player::leaderboard().await?;
    // Each browser highlights its own player's reactions.
    let username = &player.username;
    let reactions = Emoji::VARIANTS;
    let (reverb_key, publish_endpoint) =
        match laravel::config().broadcasting.connections.get("reverb") {
            Some(ConnectionConfig::Reverb(reverb)) => (reverb.key.clone(), reverb.endpoint.clone()),
            _ => Default::default(),
        };
    let reverb_endpoint = echo.url.clone().unwrap_or(publish_endpoint);
    Ok(view(
        "chat",
        data! { url, revealed, artwork, genres, scores, username, reactions, reverb_key, reverb_endpoint },
    ))
}
