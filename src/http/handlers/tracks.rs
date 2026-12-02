use std::path::{Component, Path};

use laravel::axum::body::Body;
use laravel::axum::http::{self, HeaderValue, header};
use laravel::prelude::*;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::models::Track;

pub fn signed_url(id: i64) -> laravel::Result<String> {
    laravel::url::signed_route(show, id)
}

pub async fn show(Params(id): Params<String>, request: Request) -> laravel::Result<Response> {
    let id = id.parse::<i64>().ok().or_abort(404)?;
    let track = Track::find(id).await?.or_abort(404)?;
    let mut components = Path::new(&track.file).components();
    laravel::abort_unless(
        matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none(),
        404,
    )?;

    let path = crate::console::music_path().join(&track.file);
    let is_file = tokio::fs::symlink_metadata(&path)
        .await
        .is_ok_and(|metadata| metadata.is_file());
    laravel::abort_unless(is_file, 404)?;

    let mut download = http::Request::new(Body::empty());
    *download.method_mut() = request.method().clone();
    if let Some(range) = request.header(header::RANGE).and_then(single_byte_range) {
        download.headers_mut().insert(header::RANGE, range);
    }
    let response = ServeFile::new(path)
        .oneshot(download)
        .await
        .unwrap_or_else(|never| match never {});
    let mut response = response.map(Body::new);
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    Ok(Response::from_http(response))
}

fn single_byte_range(value: &str) -> Option<HeaderValue> {
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if (start.is_empty() && end.is_empty())
        || !start
            .bytes()
            .chain(end.bytes())
            .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    // Normalize leading zeroes, which are valid in HTTP but rejected by the lower-level parser.
    let digits = |number: &str| {
        if number.is_empty() {
            String::new()
        } else {
            number.parse::<u64>().unwrap_or(u64::MAX).to_string()
        }
    };
    HeaderValue::from_str(&format!("bytes={}-{}", digits(start), digits(end))).ok()
}
