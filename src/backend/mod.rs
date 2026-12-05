//! The Laravel Rust half: users and sessions, models, migrations, validation, a JSON API
//! under /api, and a fallback route that hands every other request to Topcoat.

mod api;
pub mod models;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model::Users;

use crate::bridge;
use models::User;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .api(api::routes)
                .api_prefix("/api")
                // Everything else goes through the `web` group (session, CSRF, auth), then to Topcoat.
                .web(|route| {
                    route.fallback(bridge::to_topcoat);
                });
        })
}
