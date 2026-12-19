use std::path::{Component, Path, PathBuf};

use id3::Tag;
use id3::frame::{Picture, PictureType};
use laravel::db;
use laravel::model::model;
use serde::Serialize;

use super::RoomSettings;

#[model]
pub struct Track {
    pub id: i64,
    pub file: String,
    pub name: String,
    pub artist: String,
    pub remix: Option<String>,
    pub year: Option<i64>,
    pub genre: Option<String>,
    pub is_current: i64,
    pub is_name_found: i64,
    pub is_artist_found: i64,
    pub is_remix_found: i64,
    pub is_artwork_shown: i64,
    pub scoring_factor: f64,
    pub name_clue: Option<String>,
    pub artist_clue: Option<String>,
    pub remix_clue: Option<String>,
}

/// What players may see of the round's answers: each answer once found or given up on, or else
/// its latest clue, which shows only the characters it revealed. The rest stay `None`, so a page
/// built from this can't leak an answer still to guess.
#[derive(Default, Serialize)]
pub struct Revealed {
    pub name: Option<String>,
    pub artist: Option<String>,
    pub remix: Option<String>,
    pub name_clue: Option<String>,
    pub artist_clue: Option<String>,
    pub remix_clue: Option<String>,
}

/// A cover image embedded in a track's ID3 tag.
pub struct Artwork {
    pub content_type: &'static str,
    pub data: Vec<u8>,
}

impl Track {
    pub async fn current() -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::is_current.eq(1)).first().await
    }

    /// Starts a round with a random track matching every filter of `/next <genre> <year>`: a genre
    /// matches part of the track's genre, and a year its decade. When no track matches, any track.
    pub async fn next(filters: &[&str]) -> laravel::Result<Option<i64>> {
        let mut query = Self::query();
        for filter in filters {
            let condition = if filter.len() == 4 && filter.bytes().all(|byte| byte.is_ascii_digit())
            {
                let decade = filter.parse::<i64>().expect("four digits") / 10 * 10;
                Self::year.between(decade, decade + 9)
            } else {
                Self::genre.contains(filter)
            };
            query = query.filter(condition);
        }
        let mut track = query.order_by(db::random()).first().await?;
        if track.is_none() && !filters.is_empty() {
            track = Self::query().order_by(db::random()).first().await?;
        }
        Self::start(track).await
    }

    /// Starts a round with a random track the room's settings allow: of a selected genre, matched
    /// as `/next <genre>` matches, and from the chosen period. `None` when no track fits.
    pub async fn next_allowed(settings: &RoomSettings) -> laravel::Result<Option<i64>> {
        let genres = settings
            .genres
            .iter()
            .map(|genre| Self::genre.contains(genre));
        let period = settings.narrowed_period(Self::years().await?);
        let track = Self::query()
            .when(!settings.genres.is_empty(), |query| {
                query.filter(db::any(genres))
            })
            .when_some(period, |query, (from, to)| {
                query.filter(Self::year.between(from, to))
            })
            .order_by(db::random())
            .first()
            .await?;
        Self::start(track).await
    }

    /// Makes the track the current one, in a fresh round.
    async fn start(track: Option<Self>) -> laravel::Result<Option<i64>> {
        let Some(track) = track else { return Ok(None) };
        let id = track.id;
        db::query!(
            "UPDATE tracks SET is_current = 0, is_name_found = 0, is_artist_found = 0,
            is_remix_found = 0, is_artwork_shown = 0, scoring_factor = 1, name_clue = NULL,
            artist_clue = NULL, remix_clue = NULL WHERE is_current = 1"
        )
        .update()
        .await?;
        db::query!("UPDATE tracks SET is_current = 1 WHERE id = {id}")
            .update()
            .await?;
        Ok(Some(id))
    }

    /// The library's earliest and latest years, or `None` when no track has a year.
    pub async fn years() -> laravel::Result<Option<(i64, i64)>> {
        let earliest = Self::query().min(Self::year).await?;
        let latest = Self::query().max(Self::year).await?;
        Ok(earliest.zip(latest))
    }

    /// The 15 words most frequent in the library's genres, such as "house" for "Deep House".
    pub async fn popular_genres() -> laravel::Result<Vec<String>> {
        let rows = db::query!("SELECT genre FROM tracks WHERE genre IS NOT NULL")
            .select_as::<String>()
            .await?;
        let mut counts = std::collections::BTreeMap::new();
        for genre in rows {
            for word in genre.split(['/', ' ', '-']).filter(|word| !word.is_empty()) {
                *counts.entry(word.to_lowercase()).or_insert(0_u64) += 1;
            }
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        Ok(counts.into_iter().take(15).map(|(name, _)| name).collect())
    }

    pub fn revealed(&self) -> Revealed {
        let reveal = |found: i64, answer: Option<&str>| {
            if found != 0 {
                answer.map(str::to_owned)
            } else {
                None
            }
        };
        // A found answer takes the place of its clue.
        let clue = |found: i64, clue: &Option<String>| {
            if found != 0 { None } else { clue.clone() }
        };
        Revealed {
            name: reveal(self.is_name_found, Some(self.name.as_str())),
            artist: reveal(self.is_artist_found, Some(self.artist.as_str())),
            remix: reveal(self.is_remix_found, self.remix.as_deref()),
            name_clue: clue(self.is_name_found, &self.name_clue),
            artist_clue: clue(self.is_artist_found, &self.artist_clue),
            remix_clue: clue(self.is_remix_found, &self.remix_clue),
        }
    }

    /// The track's MP3, when its stored name is a regular file directly in storage/app/music.
    pub async fn path(&self) -> Option<PathBuf> {
        let mut components = Path::new(&self.file).components();
        if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
            return None;
        }
        let path = crate::console::music_path().join(&self.file);
        let metadata = tokio::fs::symlink_metadata(&path).await.ok()?;
        metadata.is_file().then_some(path)
    }

    /// The front cover in the MP3's ID3 tag, or else its first picture, in a format browsers show.
    pub async fn artwork(&self) -> laravel::Result<Option<Artwork>> {
        let Some(path) = self.path().await else {
            return Ok(None);
        };
        let artwork = laravel::task::spawn_blocking(move || {
            // Keep the frames read before a malformed one, as music:scan does.
            let tag = id3::partial_tag_ok(Tag::read_from_path(path)).ok()?;
            let pictures: Vec<&Picture> = tag
                .pictures()
                .filter(|picture| image_type(&picture.mime_type).is_some())
                .collect();
            let picture = pictures
                .iter()
                .find(|picture| picture.picture_type == PictureType::CoverFront)
                .or(pictures.first())?;
            Some(Artwork {
                content_type: image_type(&picture.mime_type)?,
                data: picture.data.clone(),
            })
        })
        .await?;
        Ok(artwork)
    }
}

/// The content type to serve a picture with. Other types, such as SVG, which can run scripts,
/// are never served.
fn image_type(mime_type: &str) -> Option<&'static str> {
    match mime_type.to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => Some("image/jpeg"),
        "image/png" => Some("image/png"),
        "image/gif" => Some("image/gif"),
        "image/webp" => Some("image/webp"),
        _ => None,
    }
}
