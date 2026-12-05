use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Chirp, User};

/// The feed, plus the login form or the composer.
#[laravel::auth::page(login)]
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let chirps = Chirp::feed(50).await?;
    Ok(inertia::render("Chirps", props! { user, chirps }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewChirp {
    #[validate(required, max_length(280))]
    text: String,
}

pub async fn store(Authenticated(user): Authenticated<User>, form: Valid<NewChirp>) -> laravel::Result<Redirect> {
    create!(Chirp { text: form.text.clone(), user: &user }).await?;
    Ok(redirect!(index))
}
