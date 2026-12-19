use laravel::db;
use laravel::str::{Str, Uuid};
use rand::seq::{IteratorRandom, SliceRandom};
use serde_json::{Value, json};

use crate::chat::ChatLog;
use crate::http::handlers::{artwork, tracks};
use crate::models::{Player, Track};

/// What a clue, `/clue` or `/artwork`, takes off the round's score multiplier.
const CLUE_COST: f64 = 0.25;

#[derive(Default)]
pub struct Room {
    /// Held while a change to the room is published, so every browser receives them in order.
    pub turn: tokio::sync::Mutex<()>,
    pub log: ChatLog,
}

/// An event for every browser in the room.
pub enum RoomEvent {
    /// Adds a line to the chat log, such as a clue, which players may react to.
    Line(&'static str, Value),
    /// Changes the room without a new line, such as the scoreboard or the track's position.
    Update(&'static str, Value),
}

impl Room {
    pub async fn publish(&self, event: RoomEvent) {
        match event {
            RoomEvent::Line(name, payload) => {
                self.publish_line(name, laravel::str::uuid(), payload).await
            }
            RoomEvent::Update(name, payload) => publish(name, payload).await,
        }
    }

    /// Publishes a new line of the chat log. Its `uuid` tells every browser which line a
    /// reaction is for.
    pub async fn publish_line(&self, name: &str, uuid: Uuid, mut payload: Value) {
        self.log.add(uuid);
        payload["uuid"] = json!(uuid);
        publish(name, payload).await;
    }
}

async fn publish(name: &str, data: Value) {
    if let Err(error) = laravel::broadcast::public("chatroom")
        .send_now(name, data)
        .await
    {
        laravel::report(error);
    }
}

pub async fn play(message: &str, player: &Player, uuid: Uuid) -> laravel::Result<Vec<RoomEvent>> {
    let events = db::default_connection()?.transaction_with_attempts(3, async |_| {
        let mut words = message.split_whitespace();
        if words.next() == Some("/next") {
            let filters: Vec<_> = words.collect();
            return Ok(match Track::next(&filters).await? {
                Some(id) => vec![RoomEvent::Line("track.new", json!({ "id": id, "url": tracks::signed_url(id)? }))],
                None => vec![RoomEvent::Update("room.notice", json!({ "message": "No tracks available. Run music:scan." }))],
            });
        }
        if message == "/reset" {
            db::query!("UPDATE users SET score = 0, updated_at = CURRENT_TIMESTAMP").update().await?;
            return Ok(vec![
                RoomEvent::Line("scores.reset", json!({})),
                RoomEvent::Update("scores.increase", json!({ "scores": Player::leaderboard().await? })),
            ]);
        }
        if message.chars().count() < 3 {
            return Ok(vec![]);
        }

        let Some(track) = Track::current().await? else { return Ok(vec![]) };
        let id = track.id;
        let event = match message {
            "/ff" => RoomEvent::Update("track.fastforward", json!({})),
            "/clue" => {
                let factor = (track.scoring_factor - CLUE_COST).max(0.0);
                db::query!("UPDATE tracks SET scoring_factor = {factor} WHERE id = {id}")
                    .update().await?;
                RoomEvent::Line("track.clues", json!({
                    "name": clue(&track.name),
                    "artist": clue(&track.artist),
                    "remix": track.remix.as_deref().filter(|value| !value.is_empty()).map(clue),
                }))
            }
            "/artwork" => {
                // The cover costs like a clue, once per round. Asking again shows it again.
                if track.is_artwork_shown == 0 {
                    if track.artwork().await?.is_none() {
                        return Ok(vec![RoomEvent::Update("room.notice", json!({ "message": "This track has no artwork." }))]);
                    }
                    let factor = (track.scoring_factor - CLUE_COST).max(0.0);
                    db::query!("UPDATE tracks SET scoring_factor = {factor}, is_artwork_shown = 1
                        WHERE id = {id}").update().await?;
                }
                RoomEvent::Line("track.artwork", json!({ "url": artwork::signed_url(id)? }))
            }
            "/giveup" => {
                db::query!("UPDATE tracks SET is_name_found = 1, is_artist_found = 1, is_remix_found = 1
                    WHERE id = {id}").update().await?;
                RoomEvent::Line("track.giveup", json!({
                    "name": track.name, "artist": track.artist, "remix": track.remix,
                    "insult": include_str!("../resources/giveup.txt").lines().choose(&mut rand::rng()).unwrap_or_default(),
                }))
            }
            _ => return guess(&track, message, player, uuid).await,
        };
        Ok(vec![event])
    }).await?;
    Ok(events)
}

async fn guess(
    track: &Track,
    message: &str,
    player: &Player,
    uuid: Uuid,
) -> laravel::Result<Vec<RoomEvent>> {
    let fields = [
        (Answer::Name, track.name.as_str(), track.is_name_found),
        (Answer::Artist, track.artist.as_str(), track.is_artist_found),
        (
            Answer::Remix,
            track.remix.as_deref().unwrap_or_default(),
            track.is_remix_found,
        ),
    ];
    let Some((answer, score)) = match_answer(message, &fields, track.scoring_factor) else {
        return Ok(vec![]);
    };

    // Everyone may now see the answer, since nobody can score it again this round.
    let text = match answer {
        Answer::Name => track.name.as_str(),
        Answer::Artist => track.artist.as_str(),
        Answer::Remix => track.remix.as_deref().unwrap_or_default(),
    };
    let id = track.id;
    let (name, artist, remix) = (
        i64::from(answer == Answer::Name),
        i64::from(answer == Answer::Artist),
        i64::from(answer == Answer::Remix),
    );
    db::query!("UPDATE tracks SET is_name_found = MAX(is_name_found, {name}),
        is_artist_found = MAX(is_artist_found, {artist}), is_remix_found = MAX(is_remix_found, {remix})
        WHERE id = {id}").update().await?;

    let player_id = player.id;
    db::query!(
        "UPDATE users SET score = score + {score}, updated_at = CURRENT_TIMESTAMP
        WHERE id = {player_id}"
    )
    .update()
    .await?;

    // The player's message is the line that shows the answer found.
    Ok(vec![
        RoomEvent::Update(
            "track.found",
            json!({
                "username": player.username, "found": answer.name(), "answer": text,
                "score": score, "uuid": uuid,
            }),
        ),
        RoomEvent::Update(
            "scores.increase",
            json!({ "scores": Player::leaderboard().await? }),
        ),
    ])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Name,
    Artist,
    Remix,
}

impl Answer {
    fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Artist => "artist",
            Self::Remix => "remix",
        }
    }
}

fn match_answer(
    message: &str,
    fields: &[(Answer, &str, i64)],
    factor: f64,
) -> Option<(Answer, f64)> {
    let guess = message.ascii().slug();
    if guess.is_empty() {
        return None;
    }
    let candidates: Vec<_> = fields
        .iter()
        .filter(|(_, _, found)| *found == 0)
        .map(|(field, text, _)| (*field, text.ascii().slug()))
        .filter(|(_, slug)| !slug.is_empty())
        .collect();
    if let Some((field, _)) = candidates.iter().find(|(_, slug)| *slug == guess) {
        return Some((*field, factor));
    }

    let guess: Vec<_> = guess.split('-').collect();
    for (field, slug) in candidates {
        let words: Vec<_> = slug.split('-').collect();
        let score = partial_score(&guess, &words);
        if score >= 0.33 {
            return Some((field, (score * factor * 10.0).round() / 10.0));
        }
    }
    None
}

fn partial_score(guess: &[&str], words: &[&str]) -> f64 {
    let mut used = vec![false; words.len()];
    let mut points = 0.0;
    for (index, word) in words.iter().enumerate() {
        if guess.get(index) == Some(word) {
            used[index] = true;
            points += 1.0;
        }
    }
    for (index, word) in guess.iter().enumerate() {
        if words.get(index) == Some(word) {
            continue;
        }
        if let Some(position) = words
            .iter()
            .enumerate()
            .position(|(position, expected)| !used[position] && word == expected)
        {
            used[position] = true;
            points += 0.5;
        }
    }
    points / words.len() as f64
}

fn clue(text: &str) -> String {
    let characters: Vec<_> = text.chars().collect();
    let mut positions: Vec<_> = (0..characters.len()).collect();
    positions.shuffle(&mut rand::rng());
    let visible = &positions[..characters.len().div_ceil(5)];
    characters
        .into_iter()
        .enumerate()
        .map(|(index, ch)| {
            if ch.is_whitespace() || visible.contains(&index) {
                ch
            } else {
                '*'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_matches_precede_partial_matches_and_keep_the_clue_factor() {
        let fields = [(Answer::Name, "Nuit Été", 0), (Answer::Artist, "Été", 0)];
        let (field, score) = match_answer("ETE", &fields, 0.75).unwrap();
        assert!(field == Answer::Artist);
        assert_eq!(score, 0.75);
    }

    #[test]
    fn partial_scoring_credits_each_word_once() {
        assert_eq!(partial_score(&["hmm", "track"], &["test", "track"]), 0.5);
        assert_eq!(
            partial_score(&["track", "2000", "hmm"], &["test", "track", "2000"]),
            1.0 / 3.0
        );
        assert_eq!(
            partial_score(&["track", "track", "track"], &["test", "track"]),
            0.5
        );
        assert!(match_answer("!!!", &[(Answer::Remix, "", 0)], 1.0).is_none());
    }

    #[test]
    fn a_clue_does_not_split_unicode_characters() {
        let masked = clue("Été");
        assert_eq!(masked.chars().count(), 3);
        assert_eq!(masked.chars().filter(|ch| *ch != '*').count(), 1);
    }
}
