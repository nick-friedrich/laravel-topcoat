//! The Topcoat half: server-rendered pages, with the interactive bits written in Rust
//! and compiled to JavaScript by Topcoat. The data comes from Laravel's models, in-process.

use laravel::Application;
use laravel::validation::{Validate, ValidationError};
use topcoat::{
    Result,
    context::{Cx, context},
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt, Slot, layout, module_router, page, tower::TowerRoute},
    runtime::{Event, RuntimeLayer, Signal, procedure, shard, signal},
    view::{View, view},
};

use crate::backend::models::{Chirp, NewChirp};

/// The whole app: Topcoat pages, plus Laravel's router mounted at /api.
pub fn router(app: Application) -> Router {
    let laravel_router = app.clone().into_router();
    // Pages and layouts come from this module tree; shards and procedures from discover().
    module_router!()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .route(TowerRoute::any("/api/{*rest}", laravel_router))
        .with(app)
        .layer(RuntimeLayer::new())
        .build()
}

/// Runs Laravel code (models, config, container) from inside a Topcoat handler.
async fn laravel<T>(cx: &Cx, f: impl AsyncFnOnce() -> T) -> T {
    context::<Application>(cx).scope(f).await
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
    let username = signal(cx, || "ferris".to_owned());
    let text = signal(cx, String::new);
    let error = signal(cx, String::new);
    let revision = signal(cx, || 0u32);

    Ok(view! {
        <main>
            <h1>"Chirper"</h1>
            <p class="sub">"Laravel Rust backend, Topcoat frontend, one binary."</p>
            <section class="composer">
                <input
                    value="ferris"
                    maxlength="40"
                    @input=$(|e: Event| username.set(e.target.value))
                >
                <textarea
                    placeholder="What's happening?"
                    @input=$(|e: Event| text.set(e.target.value))
                ></textarea>
                <div class="row">
                    <span class="count">$(text.get().len()) " / 280"</span>
                    <span class="error">$(error.get())</span>
                    <button @click=$(async |_e: Event| {
                        let message = post_chirp(username.get(), text.get()).await;
                        error.set(message);
                        revision.increment();
                    })>
                        "Chirp"
                    </button>
                </div>
            </section>
            feed(revision: revision)
        </main>
    })
}

/// The newest chirps, read with Laravel's models. Renders again after each post.
#[shard]
async fn feed(cx: &Cx, revision: Signal<u32>) -> Result<impl View> {
    let _ = revision.get();
    let chirps = laravel(cx, async || Chirp::feed(50).await)
        .await
        .map_err(|e| topcoat::Error::msg(e.to_string()))?;

    Ok(view! {
        <ul class="feed">
            #[key(chirp.id)]
            for chirp in chirps {
                <li>
                    <b>"@" (chirp.author.username.clone())</b>
                    <p>(chirp.text.clone())</p>
                </li>
            }
        </ul>
    })
}

/// Called from the browser. Validates with the same Laravel rules as POST /api/chirps,
/// then saves with Laravel's models. Returns an error message, or "" when it worked.
#[procedure]
async fn post_chirp(cx: &Cx, username: String, text: String) -> Result<String> {
    let input = serde_json::json!({ "username": username, "text": text });
    let serde_json::Value::Object(map) = input else { unreachable!() };

    let result = laravel(cx, async || {
        if let Err(error) = NewChirp::declared_rules().validate(&map).await {
            return Ok::<_, laravel::Error>(match error {
                ValidationError::Invalid(errors) => errors.to_string(),
                other => other.to_string(),
            });
        }
        NewChirp { username, text }.save().await?;
        Ok(String::new())
    })
    .await;

    result.map_err(|e| topcoat::Error::msg(e.to_string()))
}
