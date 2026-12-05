use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct Chirp {
    pub id: u64,
    pub text: String,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Chirp {
    /// The newest chirps with their authors.
    pub async fn feed(limit: u64) -> laravel::Result<Vec<Chirp>> {
        Chirp::query()
            .with(Chirp::user)
            .order_by(Chirp::id.desc())
            .limit(limit)
            .get()
            .await
    }
}
