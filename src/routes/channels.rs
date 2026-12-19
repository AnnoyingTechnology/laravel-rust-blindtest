use laravel::broadcast::{Channels, Member};
use laravel::prelude::*;
use serde_json::json;

use crate::models::Player;

pub fn routes(channel: &mut Channels) {
    channel.presence("chatroom", chatroom);
}

/// Every signed-in player may join, and the others see their name in its chat color.
async fn chatroom(player: Authenticated<Player>) -> laravel::Result<Option<Member>> {
    let member = Member::new(
        player.id.to_string(),
        json!({ "username": player.username, "color": player.color }),
    )?;
    Ok(Some(member))
}
