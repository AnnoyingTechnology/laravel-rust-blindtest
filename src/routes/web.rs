use laravel::auth::Authenticate;
use laravel::http::middleware::{PreventRequestForgery, Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{login, messages, room, tracks};

pub fn routes(route: &mut Router) {
    route.get("/", login::show);
    route
        .post("/chat/login", login::store)
        .middleware(Throttle::per_minute(5).bucket("join"));
    route.middleware(Authenticate).group(|route| {
        route.get("/chat", room::show);
        route
            .post("/chat/send-message", messages::store)
            .middleware(Throttle::per_minute(45).bucket("chat"));
        route
            .get("/track/{id}", tracks::show)
            .middleware(ValidateSignature)
            .middleware(Throttle::per_minute(15).bucket("audio"));
    });
    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
