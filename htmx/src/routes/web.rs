use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{chirps, session};

pub fn routes(route: &mut Router) {
    route.get("/", chirps::index);
    route.post("/login", session::store);
    route.get("/feed", chirps::stream);

    route.middleware(Authenticate).group(|route| {
        route.post("/chirps", chirps::store);
        route.post("/logout", session::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
