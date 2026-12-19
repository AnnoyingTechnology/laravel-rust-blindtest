use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::game::{Room, RoomEvent};
use crate::models::Player;

#[laravel::input]
#[validate(anyone)]
pub struct Join {
    #[validate(required, min_length(2), max_length(12))]
    username: String,
}

#[laravel::auth::page(login)]
pub async fn show() -> View {
    view("landing", ())
}

pub async fn store(
    auth: Auth<Player>,
    room: Inject<Room>,
    Valid(form): Valid<Join>,
) -> laravel::Result<Redirect> {
    let player = Player::join(&form.username).await?;
    auth.login(&player).await?;
    room.publish(RoomEvent::Line(
        "user.joined",
        json!({ "username": player.username }),
    ))
    .await;
    Ok(Redirect::to("/chat"))
}
