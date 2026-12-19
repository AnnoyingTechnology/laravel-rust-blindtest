use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::chat::Emoji;
use crate::game::{Room, RoomEvent};
use crate::models::Player;

#[laravel::input]
#[validate(authenticated)]
pub struct React {
    /// The chat line, by the id every browser received with it.
    uuid: Uuid,
    emoji: Emoji,
}

/// Adds the player's reaction to a chat line, or takes it back, and shows everyone who reacted.
pub async fn toggle(
    player: Authenticated<Player>,
    room: Inject<Room>,
    Valid(form): Valid<React>,
) -> laravel::Result<Json<Value>> {
    // Preserve the wire order of each line's reactions.
    let _turn = room.turn.lock().await;
    let Some(reactions) = room.log.toggle(form.uuid, form.emoji, &player.username) else {
        invalid!(uuid => "This line is too old for reactions.");
    };
    room.publish(RoomEvent::Update(
        "line.reactions",
        json!({ "uuid": form.uuid, "reactions": reactions }),
    ))
    .await;
    Ok(Json(json!({ "success": true })))
}
