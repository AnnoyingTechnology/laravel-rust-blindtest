use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use id3::{Tag, TagLike};
use laravel::console::{Console, command};
use laravel::db;
use regex::Regex;

use crate::models::{RoomSettings, Track};

pub fn music_path() -> PathBuf {
    laravel::config().app.storage_path("app/music")
}

struct Song {
    file: String,
    name: String,
    artist: String,
    remix: Option<String>,
    year: Option<i32>,
    genre: Option<String>,
}

/// Index the ID3 tags in storage/app/music, reset the room's settings, and start a round.
#[command("music:scan")]
async fn scan(#[arg(long)] demo: bool, console: &mut Console) -> laravel::Result<()> {
    let directory = music_path();
    if demo {
        tokio::fs::create_dir_all(&directory).await?;
        let filename = "just_call-sweet_tooth.mp3";
        let target = directory.join(filename);
        if !tokio::fs::try_exists(&target).await? {
            tokio::fs::copy(
                laravel::config().app.base_path.join("demo").join(filename),
                target,
            )
            .await?;
        }
    }

    let (songs, skipped) =
        laravel::task::spawn_blocking(move || read_library(&directory)).await??;
    for file in skipped {
        console.warn(format!(
            "Skipped {file:?} (missing readable title or artist)"
        ));
    }
    if songs.is_empty() {
        return Err(std::io::Error::other("No playable MP3s found in storage/app/music. Add tagged files or use music:scan --demo.").into());
    }

    db::transaction(async |tx| {
        db::query!(tx, "DELETE FROM tracks").delete().await?;
        for song in &songs {
            let Song { file, name, artist, remix, year, genre } = song;
            db::query!(tx, "INSERT INTO tracks (file, name, artist, remix, year, genre, created_at, updated_at)
                VALUES ({file}, {name}, {artist}, {remix}, {year}, {genre}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
                .insert().await?;
        }
        // The settings chose among the previous library's genres and years.
        RoomSettings::reset().await?;
        Track::next(&[]).await?;
        Ok(())
    }).await?;
    console.info(format!("Indexed {} track(s).", songs.len()));
    Ok(())
}

fn read_library(directory: &Path) -> laravel::Result<(Vec<Song>, Vec<String>)> {
    let mut songs = Vec::new();
    let mut skipped = Vec::new();
    for entry in directory.read_dir()? {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_file()
            || !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"))
        {
            continue;
        }
        let Ok(file) = entry.file_name().into_string() else {
            skipped.push(entry.file_name().to_string_lossy().into_owned());
            continue;
        };
        match read_song(&path, file) {
            Some(song) => songs.push(song),
            None => skipped.push(entry.file_name().to_string_lossy().into_owned()),
        }
    }
    Ok((songs, skipped))
}

fn read_song(path: &Path, file: String) -> Option<Song> {
    // Keep the frames read before a malformed one, as getID3 did for the PHP version.
    let tag = id3::partial_tag_ok(Tag::read_from_path(path)).ok()?;
    let (name, remix) = split_title(tag.title()?.trim());
    let artist = tag.artist()?.trim();
    if name.is_empty() || artist.is_empty() {
        return None;
    }
    Some(Song {
        file,
        name: name.to_owned(),
        artist: artist.to_owned(),
        remix,
        // ID3v2.3 stores the year in TYER, ID3v2.4 in the TDRC recording date.
        year: tag
            .year()
            .or_else(|| tag.date_recorded().map(|date| date.year)),
        // ID3v2.4 may list several genres; the PHP version kept the first.
        genre: tag
            .genres_parsed()
            .into_iter()
            .next()
            .map(|genre| genre.into_owned()),
    })
}

fn split_title(title: &str) -> (&str, Option<String>) {
    static MIX_WORDS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(original mix|extended|radio edit|re-edit|edit|remix|radio|short|mix|dub|instrumental)\b"
    ).expect("valid remix labels")
    });

    let Some((name, mix)) = title.split_once('(') else {
        return (title, None);
    };
    let mix = mix
        .split('(')
        .next()
        .unwrap_or_default()
        .trim_matches([' ', ')']);
    let mix = MIX_WORDS.replace_all(mix, "");
    let author = mix.trim();
    (name.trim(), (!author.is_empty()).then(|| author.to_owned()))
}

#[cfg(test)]
mod tests {
    use id3::{Tag, TagLike, Timestamp, Version};

    use super::read_song;

    #[test]
    fn an_id3v24_tag_gives_its_recording_year_and_first_genre() {
        let path = std::env::temp_dir().join(format!("blindtest-{}.mp3", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"").unwrap();
        let mut tag = Tag::new();
        tag.set_title("Night Dance (Moon Remix)");
        tag.set_artist("Sun");
        tag.set_date_recorded(Timestamp {
            year: 1995,
            month: Some(6),
            day: None,
            hour: None,
            minute: None,
            second: None,
        });
        tag.set_genre("House\0Techno");
        tag.write_to_path(&path, Version::Id3v24).unwrap();

        let song = read_song(&path, "night.mp3".into());
        std::fs::remove_file(&path).unwrap();
        let song = song.expect("a readable tag");
        assert_eq!(
            (song.name.as_str(), song.remix.as_deref()),
            ("Night Dance", Some("Moon"))
        );
        assert_eq!(song.year, Some(1995));
        assert_eq!(song.genre.as_deref(), Some("House"));
    }
}
