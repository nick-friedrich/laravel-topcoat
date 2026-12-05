use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;
use laravel::validation::Validate;
use serde::Deserialize;

use super::User;

#[model]
pub struct Chirp {
    pub id: i64,
    pub text: String,
    pub user_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Chirp {
    /// The newest chirps with their authors. Used by the JSON API and the Topcoat page alike.
    pub async fn feed(limit: u64) -> laravel::Result<Vec<Chirp>> {
        Chirp::query()
            .with(Chirp::user)
            .order_by(Chirp::id.desc())
            .limit(limit)
            .get()
            .await
    }
}

/// A new chirp. Only logged-in users may submit one.
#[derive(Debug, Deserialize, Validate)]
#[validate(authenticated)]
pub struct NewChirp {
    #[validate(required, max_length(280))]
    pub text: String,
}

impl NewChirp {
    pub async fn save(self, user: &User) -> laravel::Result<Chirp> {
        let mut chirp = create!(Chirp { text: self.text, user }).await?;
        chirp.load(Chirp::user).await?;
        Ok(chirp)
    }
}
