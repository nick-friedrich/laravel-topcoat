//! The Topcoat half: server-rendered pages, with the interactive bits written in Rust and
//! compiled to JavaScript. Requests arrive through Laravel (see `bridge`), so Laravel's models
//! and its logged-in user are available in every handler.

use laravel::hash::Password;
use laravel::validation::{Validate, ValidationError};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{Router, RouterBuilderDiscoverExt, Slot, layout, module_router, page},
    runtime::{Event, RuntimeLayer, Signal, procedure, shard, signal},
    view::{View, view},
};

use crate::backend::models::{Chirp, NewChirp};
use crate::bridge::{auth, tc};

/// The Topcoat pages. Laravel's fallback route forwards requests here.
pub fn router() -> Router {
    module_router!()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .layer(RuntimeLayer::new())
        .build()
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <title>"Chirper: Laravel Rust + Topcoat"</title>
                <style>(include_str!("style.css"))</style>
                topcoat::runtime::script()
            </head>
            <body>(slot)</body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    // These live in the browser. Typing changes them without a request.
    let email = signal(cx, || "ferris@example.com".to_owned());
    let password = signal(cx, String::new);
    let text = signal(cx, String::new);
    let error = signal(cx, String::new);
    // Bumped after logging in or out and after posting, so the shards render again.
    let revision = signal(cx, || 0u32);

    Ok(view! {
        <main>
            <h1>"Chirper"</h1>
            <p class="sub">"Laravel Rust backend, Topcoat frontend, one binary."</p>
            account(
                email: email,
                password: password,
                text: text,
                error: error,
                revision: revision.clone(),
            )
            feed(revision: revision)
        </main>
    })
}

/// The login form, or the composer for a logged-in user. The user comes from Laravel's session.
#[shard]
async fn account(
    cx: &Cx,
    email: Signal<String>,
    password: Signal<String>,
    text: Signal<String>,
    error: Signal<String>,
    revision: Signal<u32>,
) -> Result<impl View> {
    let _ = revision.get();
    let user = tc(auth(cx).user().await)?;

    Ok(view! {
        <section class="composer">
            if let Some(user) = user {
                <div class="row">
                    <span class="who">"Logged in as " <b>(user.name.clone())</b></span>
                    <button class="ghost" @click=$(async |_e: Event| {
                        log_out().await;
                        error.set("".to_owned());
                        revision.increment();
                    })>
                        "Log out"
                    </button>
                </div>
                <textarea
                    placeholder="What's happening?"
                    @input=$(|e: Event| text.set(e.target.value))
                ></textarea>
                <div class="row">
                    <span class="count">$(text.get().len()) " / 280"</span>
                    <span class="error">$(error.get())</span>
                    <button @click=$(async |_e: Event| {
                        let message = post_chirp(text.get()).await;
                        error.set(message);
                        text.set("".to_owned());
                        revision.increment();
                    })>
                        "Chirp"
                    </button>
                </div>
            } else {
                <input
                    type="email"
                    value="ferris@example.com"
                    @input=$(|e: Event| email.set(e.target.value))
                >
                <input
                    type="password"
                    placeholder="Password"
                    @input=$(|e: Event| password.set(e.target.value))
                >
                <div class="row">
                    <span class="error">$(error.get())</span>
                    <button @click=$(async |_e: Event| {
                        let message = log_in(email.get(), password.get()).await;
                        error.set(message);
                        revision.increment();
                    })>
                        "Log in"
                    </button>
                </div>
            }
        </section>
    })
}

/// The newest chirps, read with Laravel's models.
#[shard]
async fn feed(cx: &Cx, revision: Signal<u32>) -> Result<impl View> {
    let _ = revision.get();
    let chirps = tc(Chirp::feed(50).await)?;

    Ok(view! {
        <ul class="feed">
            #[key(chirp.id)]
            for chirp in chirps {
                <li>
                    <b>(chirp.user.name.clone())</b>
                    <p>(chirp.text.clone())</p>
                </li>
            }
        </ul>
    })
}

/// Logs in with Laravel's session guard. Returns an error message, or "" on success.
#[procedure]
async fn log_in(cx: &Cx, email: String, password: String) -> Result<String> {
    Ok(match auth(cx).attempt(&email, &Password::from(password)).await {
        Ok(_) => String::new(),
        Err(_) => "These credentials do not match our records.".to_owned(),
    })
}

#[procedure]
async fn log_out(cx: &Cx) -> Result<()> {
    tc(auth(cx).logout().await)
}

/// Posts as the logged-in user, checked with the same Laravel rules as a form would be.
#[procedure]
async fn post_chirp(cx: &Cx, text: String) -> Result<String> {
    let Some(user) = tc(auth(cx).user().await)? else {
        return Ok("Log in first.".to_owned());
    };
    let input = serde_json::json!({ "text": text });
    let serde_json::Value::Object(map) = input else { unreachable!() };
    if let Err(error) = NewChirp::declared_rules().validate(&map).await {
        return Ok(match error {
            ValidationError::Invalid(errors) => errors.to_string(),
            other => other.to_string(),
        });
    }
    tc(NewChirp { text }.save(&user).await)?;
    Ok(String::new())
}
