use laravel::prelude::*;

use super::models::Chirp;

/// Read-only JSON API. Posting needs a logged-in user, so it happens on the page.
pub fn routes(route: &mut Router) {
    route.get("/chirps", index);
}

async fn index() -> laravel::Result<Json<Vec<Chirp>>> {
    Ok(Json(Chirp::feed(50).await?))
}
