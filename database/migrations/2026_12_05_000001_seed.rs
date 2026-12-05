use laravel::db::AnyTransaction;
use laravel::model::create;

use crate::backend::models::{Chirp, User};

/// Two users, both with the password "password".
pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let password = laravel::hash::make("password").await?;
    let taylor = create!(User { name: "Taylor", email: "taylor@example.com", password: password.clone() }).await?;
    let ferris = create!(User { name: "Ferris", email: "ferris@example.com", password }).await?;
    create!(Chirp { text: "Laravel now speaks Rust.", user: &taylor }).await?;
    create!(Chirp { text: "And this page has no JavaScript I wrote.", user: &ferris }).await?;
    Ok(())
}
