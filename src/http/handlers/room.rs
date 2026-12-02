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
    Ok(view("chat", data! { url, genres, scores }))
}
