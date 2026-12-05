//! Where the two frameworks meet.
//!
//! Laravel serves every request. Requests that match no Laravel route land in its `web`
//! fallback, after the session, CSRF and auth middleware ran. The fallback attaches Laravel's
//! `Auth` to the request and passes it to the Topcoat router, so Topcoat pages, shards and
//! procedures can read the logged-in user, log in and log out.

use std::sync::OnceLock;

use laravel::auth::Auth;
use laravel::http::Request;
use topcoat::context::Cx;
use topcoat::router::{request::original_parts, tower::TowerService};
use tower::ServiceExt;

use crate::backend::models::User;

static TOPCOAT: OnceLock<TowerService> = OnceLock::new();

pub fn set_topcoat(service: TowerService) {
    TOPCOAT.set(service).ok().expect("Topcoat is set once");
}

/// Laravel's auth for the current request, carried into Topcoat.
#[derive(Clone)]
struct LaravelAuth(Auth<User>);

/// Laravel's `web` fallback route.
pub async fn to_topcoat(auth: Auth<User>, request: Request) -> impl laravel::http::IntoResponse {
    let mut request = request.into_http();
    request.extensions_mut().insert(LaravelAuth(auth));
    let topcoat = TOPCOAT.get().expect("Topcoat is set").clone();
    match topcoat.oneshot(request).await {
        Ok(response) => response,
        Err(never) => match never {},
    }
}

/// Laravel's `Auth` from inside a Topcoat handler.
pub fn auth(cx: &Cx) -> &Auth<User> {
    &original_parts(cx)
        .extensions
        .get::<LaravelAuth>()
        .expect("requests reach Topcoat through Laravel")
        .0
}

/// Turns a Laravel error into a Topcoat one.
pub fn tc<T>(result: laravel::Result<T>) -> topcoat::Result<T> {
    result.map_err(|e| topcoat::Error::msg(e.to_string()))
}
