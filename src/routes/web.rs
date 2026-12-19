use laravel::auth::Authenticate;
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{artwork, login, messages, reactions, room, settings, tracks};
use crate::http::middleware::mark_player_active;

pub fn routes(route: &mut Router) {
    route.get("/", login::show);
    route
        .post("/chat/login", login::store)
        .middleware(Throttle::per_minute(5).bucket("join"));
    route
        .middleware((Authenticate, mark_player_active))
        .group(|route| {
            route.get("/chat", room::show);
            route
                .post("/chat/send-message", messages::store)
                .middleware(Throttle::per_minute(45).bucket("chat"));
            route
                .post("/chat/react", reactions::toggle)
                .middleware(Throttle::per_minute(60).bucket("reactions"));
            route
                .post("/chat/settings", settings::update)
                .middleware(Throttle::per_minute(30).bucket("settings"));
            route
                .get("/track/{id}", tracks::show)
                .middleware(ValidateSignature)
                .middleware(Throttle::per_minute(15).bucket("audio"));
            route
                .get("/track/{id}/artwork", artwork::show)
                .middleware(ValidateSignature)
                .middleware(Throttle::per_minute(15).bucket("artwork"));
        });
    route.fallback(async || laravel::abort(404));
}
