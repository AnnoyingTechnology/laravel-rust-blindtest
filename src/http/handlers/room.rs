use laravel::config::broadcasting::ConnectionConfig;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Player, Track};

pub async fn show() -> laravel::Result<View> {
    let url = Track::current()
        .await?
        .map(|track| super::tracks::signed_url(track.id))
        .transpose()?;
    let genres = Track::popular_genres().await?;
    let scores = Player::leaderboard().await?;
    // Browsers connect to the Reverb server the app publishes to, read at runtime so a
    // prebuilt asset bundle works with any REVERB_HOST, REVERB_PORT, and REVERB_SCHEME.
    let (reverb_key, reverb_endpoint) =
        match laravel::config().broadcasting.connections.get("reverb") {
            Some(ConnectionConfig::Reverb(reverb)) => (reverb.key.clone(), reverb.endpoint.clone()),
            _ => Default::default(),
        };
    Ok(view(
        "chat",
        data! { url, genres, scores, reverb_key, reverb_endpoint },
    ))
}
