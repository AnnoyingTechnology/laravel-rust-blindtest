use laravel::prelude::*;

use crate::models::Track;

pub fn signed_url(id: i64) -> laravel::Result<String> {
    laravel::url::signed_route(show, id)
}

/// Serves the cover of the current track once `/artwork` revealed it, so an older link can't
/// show the cover of a later round before anyone asks for it.
pub async fn show(Params(id): Params<String>) -> laravel::Result<Response> {
    let id = id.parse::<i64>().ok().or_abort(404)?;
    let track = Track::current()
        .await?
        .filter(|track| track.id == id && track.is_artwork_shown != 0)
        .or_abort(404)?;
    let artwork = track.artwork().await?.or_abort(404)?;
    Ok(artwork.data.with_headers([
        ("content-type", artwork.content_type),
        ("cache-control", "private, no-store"),
    ]))
}
