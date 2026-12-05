use laravel::db::AnyTransaction;
use laravel::model::create;

use crate::backend::models::{Author, Chirp};

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let taylor = create!(Author { username: "taylor" }).await?;
    let ferris = create!(Author { username: "ferris" }).await?;
    create!(Chirp { text: "Laravel now speaks Rust.", author: &taylor }).await?;
    create!(Chirp { text: "And this page has no JavaScript I wrote.", author: &ferris }).await?;
    Ok(())
}
