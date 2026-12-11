use laravel::auth::{Auth, Authenticated};
use laravel::http::sse::{Event, EventStream};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidationError;
use laravel::view::View;

use crate::models::{Chirp, User};

/// The feed, plus the login form or the composer.
#[laravel::auth::page(login)]
pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let chirps = Chirp::feed(50).await?;
    Ok(view("chirps", data! { user, chirps }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewChirp {
    #[validate(required, max_length(280))]
    text: String,
}

/// htmx posts the composer and swaps in the composer this returns: empty after a chirp,
/// or with the error and the text after a failed validation. Without JavaScript it's a normal form post.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let htmx = request.header("hx-request").is_some();
    let form = match request.validate::<NewChirp>().await {
        Ok(form) => form,
        Err(ValidationError::Invalid(errors)) if htmx => {
            return Ok(view("partials.composer", ())
                .with_errors(errors)
                .with_input(&request)
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .into_response());
        }
        Err(error) => return Err(error.into()),
    };
    let chirp = create!(Chirp { text: form.text, user: &user }).await?;
    Chirp::announce(chirp.id).await?;
    if htmx {
        return Ok(view("partials.composer", ()).into_response());
    }
    Ok(redirect!(index).into_response())
}

/// Server-sent events: each new chirp as HTML, which htmx puts at the top of the feed.
pub async fn stream() -> EventStream {
    let mut posted = Chirp::posted();
    EventStream::channel(async move |sender| {
        while let Ok(html) = posted.recv().await {
            sender.send(Event::message(html.to_string())).await?;
        }
        Ok(())
    })
}
