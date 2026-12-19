use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

/// How many of the latest chat lines take reactions. A browser only shows the lines it received
/// while open, so players rarely react further back.
pub const REMEMBERED_LINES: usize = 300;

/// The reactions players add to chat lines, in the order the picker shows them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, laravel::Enum)]
pub enum Emoji {
    #[serde(rename = "😂")]
    TearsOfJoy,
    #[serde(rename = "😆")]
    Laughing,
    #[serde(rename = "❤️")]
    Heart,
    #[serde(rename = "👍")]
    ThumbsUp,
    #[serde(rename = "👎")]
    ThumbsDown,
    #[serde(rename = "😮")]
    Surprised,
    #[serde(rename = "🔥")]
    Fire,
}

/// The players who reacted to a line with one emoji, as browsers receive them.
#[derive(Serialize)]
pub struct Reaction {
    emoji: Emoji,
    count: usize,
    players: Vec<String>,
}

struct Line {
    uuid: Uuid,
    /// The usernames of the players who reacted with each emoji, in the order they did.
    reactions: BTreeMap<Emoji, Vec<String>>,
}

/// The latest lines of the chat log and their reactions. Like the log in each browser, it lives in
/// memory only.
#[derive(Default)]
pub struct ChatLog {
    lines: Mutex<VecDeque<Line>>,
}

impl ChatLog {
    /// Remembers a new line, and forgets the oldest once there are `REMEMBERED_LINES`.
    pub fn add(&self, uuid: Uuid) {
        let mut lines = self.lines.lock().unwrap();
        if lines.len() == REMEMBERED_LINES {
            lines.pop_front();
        }
        lines.push_back(Line {
            uuid,
            reactions: BTreeMap::new(),
        });
    }

    /// Adds the player's reaction to the line, or takes it back if they already reacted with
    /// this emoji. Returns the line's reactions, or `None` for a line the log doesn't remember.
    pub fn toggle(&self, uuid: Uuid, emoji: Emoji, username: &str) -> Option<Vec<Reaction>> {
        let mut lines = self.lines.lock().unwrap();
        let line = lines.iter_mut().find(|line| line.uuid == uuid)?;

        let players = line.reactions.entry(emoji).or_default();
        match players.iter().position(|player| player == username) {
            Some(index) => {
                players.remove(index);
            }
            None => players.push(username.to_owned()),
        }
        if players.is_empty() {
            line.reactions.remove(&emoji);
        }

        let reactions = line
            .reactions
            .iter()
            .map(|(emoji, players)| Reaction {
                emoji: *emoji,
                count: players.len(),
                players: players.clone(),
            })
            .collect();
        Some(reactions)
    }
}
