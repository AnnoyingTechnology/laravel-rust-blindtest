mod console;
mod game;
mod http;
mod models;
mod routes;
pub mod testing;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_services(|services| {
            services.instance(models::Players);
            services.instance(game::Room::default());
        })
        .with_auth(|auth, _| {
            auth.session::<models::Players>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
}
