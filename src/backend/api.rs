use laravel::prelude::*;
use laravel::validation::Valid;

use super::models::{Chirp, NewChirp};

pub fn routes(route: &mut Router) {
    route.get("/chirps", index);
    route.post("/chirps", store);
}

async fn index() -> laravel::Result<Json<Vec<Chirp>>> {
    Ok(Json(Chirp::feed(50).await?))
}

async fn store(Valid(input): Valid<NewChirp>) -> laravel::Result<Json<Chirp>> {
    Ok(Json(input.save().await?))
}
