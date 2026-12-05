use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;
use laravel::validation::Validate;
use serde::Deserialize;

use super::Author;

#[model]
pub struct Chirp {
    pub id: i64,
    pub text: String,
    pub author_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub author: BelongsTo<Author>,
}

impl Chirp {
    /// The newest chirps with their authors. Used by the JSON API and the Topcoat page alike.
    pub async fn feed(limit: u64) -> laravel::Result<Vec<Chirp>> {
        Chirp::query()
            .with(Chirp::author)
            .order_by(Chirp::id.desc())
            .limit(limit)
            .get()
            .await
    }
}

/// A new chirp, as the API and the page both submit it.
#[derive(Debug, Deserialize, Validate)]
#[validate(anyone)]
pub struct NewChirp {
    #[validate(required, max_length(40))]
    pub username: String,
    #[validate(required, max_length(280))]
    pub text: String,
}

impl NewChirp {
    pub async fn save(self) -> laravel::Result<Chirp> {
        let author = Author::first_or_create(
            Author::username.eq(self.username.clone()),
            create!(Author { username: self.username }),
        )
        .await?;
        let mut chirp = create!(Chirp { text: self.text, author: &author }).await?;
        chirp.load(Chirp::author).await?;
        Ok(chirp)
    }
}
