use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Chirp, User};

/// Two users, both with the password "password", and two chirps.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let password = laravel::hash::make("password").await?;
    let taylor = create!(User { name: "Taylor", email: "taylor@example.com", password: password.clone() }).await?;
    let ferris = create!(User { name: "Ferris", email: "ferris@example.com", password }).await?;
    create!(Chirp { text: "Laravel now speaks Rust.", user: &taylor }).await?;
    create!(Chirp { text: "And this page is React, rendered by Inertia.", user: &ferris }).await?;
    Ok(())
}
