use laravel::config::Section;
use laravel::config::broadcasting::ConnectionConfig;
use laravel::prelude::*;
use laravel::view::View;

use crate::config::Echo;
use crate::models::{Player, Track};

pub async fn show(echo: Section<Echo>) -> laravel::Result<View> {
    let url = Track::current()
        .await?
        .map(|track| super::tracks::signed_url(track.id))
        .transpose()?;
    let genres = Track::popular_genres().await?;
    let scores = Player::leaderboard().await?;
    let (reverb_key, publish_endpoint) =
        match laravel::config().broadcasting.connections.get("reverb") {
            Some(ConnectionConfig::Reverb(reverb)) => (reverb.key.clone(), reverb.endpoint.clone()),
            _ => Default::default(),
        };
    let reverb_endpoint = echo.url.clone().unwrap_or(publish_endpoint);
    Ok(view(
        "chat",
        data! { url, genres, scores, reverb_key, reverb_endpoint },
    ))
}
