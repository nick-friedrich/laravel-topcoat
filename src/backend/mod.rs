//! The Laravel Rust half: models, migrations, validation and the JSON API under /api.

mod api;
pub mod models;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.api(api::routes).api_prefix("/api");
        })
}
