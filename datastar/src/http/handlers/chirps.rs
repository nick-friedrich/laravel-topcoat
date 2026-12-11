use laravel::auth::{Auth, Authenticated};
use laravel::http::sse::{Event, EventStream};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidationError;
use laravel::view::View;
use serde_json::json;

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

/// Datastar posts the form and applies the JSON this returns to its signals: the composer
/// empties after a chirp or shows the error. Without JavaScript it's a normal form post.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let datastar = request.header("datastar-request").is_some();
    let form = match request.validate::<NewChirp>().await {
        Ok(form) => form,
        Err(ValidationError::Invalid(errors)) if datastar => {
            let error = errors.errors().get("text").and_then(|messages| messages.first()).cloned();
            return Ok(Json(json!({ "error": error })).into_response());
        }
        Err(error) => return Err(error.into()),
    };
    let chirp = create!(Chirp { text: form.text, user: &user }).await?;
    Chirp::announce(chirp.id).await?;
    if datastar {
        return Ok(Json(json!({ "text": "", "error": "" })).into_response());
    }
    Ok(redirect!(index).into_response())
}

/// Server-sent events: each new chirp as a Datastar patch that puts it at the top of the feed.
pub async fn stream() -> EventStream {
    let mut posted = Chirp::posted();
    EventStream::channel(async move |sender| {
        while let Ok(html) = posted.recv().await {
            let elements: String = html.lines().map(|line| format!("\nelements {line}")).collect();
            sender.send(Event::new("datastar-patch-elements", format!("selector #feed\nmode prepend{elements}"))).await?;
        }
        Ok(())
    })
}
