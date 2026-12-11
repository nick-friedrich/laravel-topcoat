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
async fn htmx_gets_an_empty_composer_after_a_chirp(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    app.post("/chirps").acting_as(&user).header("hx-request", "true").form([("text", "Hi from htmx")]).await
        .assert_ok()
        .assert_see("0 / 280");
    assert_eq!(Chirp::feed(1).await?[0].text, "Hi from htmx");
    Ok(())
}

#[laravel::test]
async fn htmx_gets_the_composer_with_the_error_when_a_chirp_is_too_long(app: Application) -> laravel::Result<()> {
    let user = ferris().await?;
    app.post("/chirps").acting_as(&user).header("hx-request", "true").form([("text", "x".repeat(281))]).await
        .assert_unprocessable()
        .assert_see("281 / 280");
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
    app.post("/chirps").header("hx-request", "true").form([("text", "Hi")]).await.assert_redirect();
    assert!(Chirp::feed(1).await?.is_empty());
    Ok(())
}
