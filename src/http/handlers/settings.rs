use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};
use serde_json::{Value, json};

use crate::game::{Room, RoomEvent};
use crate::models::{RoomSettings, Track};

/// The room's settings, as the settings panel sends them. Every player may change them for the
/// room, as with `/reset`.
#[laravel::input(fills = RoomSettings)]
#[validate(authenticated, rules = Self::rules)]
pub struct UpdateSettings {
    #[validate(distinct)]
    genres: Vec<String>,
    #[validate(label = "first year")]
    from_year: Option<i64>,
    #[validate(gte(from_year), label = "last year")]
    to_year: Option<i64>,
}

impl UpdateSettings {
    /// The genres come from the library's popular genres, and the years from its range.
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .each_value("genres", [Rule::one_of(Track::popular_genres().await?)])
            .item_label("genres", "genre");
        // A library without years has no period to choose.
        let year = match Track::years().await? {
            Some((earliest, latest)) => vec![Rule::required(), Rule::between(earliest, latest)],
            None => vec![Rule::prohibited()],
        };
        Ok(rules
            .field("from_year", year.clone())
            .field("to_year", year))
    }
}

/// Saves the room's settings, and shows them to every player.
pub async fn update(
    room: Inject<Room>,
    Valid(form): Valid<UpdateSettings>,
) -> laravel::Result<Json<Value>> {
    // Preserve the wire order of the settings, and draw no track while they change.
    let _turn = room.turn.lock().await;
    let mut settings = RoomSettings::current().await?;
    update!(settings { ..form }).await?;
    let shown = settings.shown(Track::years().await?);
    room.publish(RoomEvent::Update("room.settings", shown))
        .await;
    Ok(Json(json!({ "success": true })))
}
