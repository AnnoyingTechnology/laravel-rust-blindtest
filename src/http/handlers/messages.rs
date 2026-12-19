use laravel::prelude::*;
use serde_json::{Value, json};

use crate::game::Room;
use crate::models::Player;

#[laravel::input]
#[validate(authenticated)]
pub struct SendMessage {
    #[validate(required, max_length(512))]
    message: String,
}

pub async fn store(
    player: Authenticated<Player>,
    room: Inject<Room>,
    Valid(form): Valid<SendMessage>,
) -> laravel::Result<Json<Value>> {
    let uuid = laravel::str::uuid();
    // Preserve the wire order of the chat line, the resulting game event and the scoreboard.
    let _turn = room.turn.lock().await;
    let events = crate::game::play(&form.message, &player, uuid).await?;
    room.publish_line(
        "user.message",
        uuid,
        json!({ "message": form.message, "username": player.username, "color": player.color }),
    )
    .await;
    for event in events {
        room.publish(event).await;
    }
    Ok(Json(json!({ "success": true })))
}
