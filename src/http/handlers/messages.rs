use laravel::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::game::{Room, publish};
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
    let id = Uuid::new_v4().to_string();
    // Preserve the wire order of the chat line, the resulting game event and the scoreboard.
    let _turn = room.turn.lock().await;
    let events = crate::game::play(&form.message, &player, &id).await?;
    publish(
        "user.message",
        json!({
            "message": form.message, "username": player.username, "color": player.color, "uuid": id,
        }),
    )
    .await;
    for (name, payload) in events {
        publish(name, payload).await;
    }
    Ok(Json(json!({ "success": true })))
}
