use app::models::{Chirp, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn ferris() -> laravel::Result<User> {
    create!(User { name: "Ferris", email: "ferris@example.com", password: "password" }).await
}

#[laravel::test]
async fn guests_see_the_feed_and_the_login_form(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    create!(Chirp { text: "Hello <b>world</b>", user: &user }).await?;
    app.get("/").await.assert_ok().assert_see("Hello &lt;b&gt;world&lt;/b&gt;").assert_see("Log in");
    Ok(())
}

#[laravel::test]
async fn datastar_gets_empty_signals_after_a_chirp(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    app.post("/chirps").acting_as(&user).header("datastar-request", "true").form([("text", "Hi from Datastar")]).await
        .assert_ok()
        .assert_json(json!({ "text": "", "error": "" }));
    assert_eq!(Chirp::feed(1).await?[0].text, "Hi from Datastar");
    Ok(())
}

#[laravel::test]
async fn datastar_gets_the_error_as_a_signal_when_a_chirp_is_too_long(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    app.post("/chirps").acting_as(&user).header("datastar-request", "true").form([("text", "x".repeat(281))]).await
        .assert_ok()
        .assert_json(json!({ "error": "The text field must not be greater than 280 characters." }));
    assert!(Chirp::feed(1).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_plain_form_post_redirects_to_the_feed(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    app.post("/chirps").acting_as(&user).form([("text", "No JavaScript")]).await.assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn guests_cannot_chirp(app: Application) -> laravel::Result<()> {
    app.post("/chirps").header("datastar-request", "true").form([("text", "Hi")]).await.assert_redirect();
    assert!(Chirp::feed(1).await?.is_empty());
    Ok(())
}
