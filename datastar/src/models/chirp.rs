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

static POSTED: std::sync::LazyLock<tokio::sync::broadcast::Sender<std::sync::Arc<str>>> =
    std::sync::LazyLock::new(|| tokio::sync::broadcast::channel(64).0);

impl Chirp {
    /// Renders a new chirp once and hands the HTML to every open feed.
    pub async fn announce(id: u64) -> laravel::Result<()> {
        if let Some(chirp) = Chirp::query().with(Chirp::user).filter(Chirp::id.eq(id)).first().await? {
            let html = laravel::view::view("partials.chirp", laravel::view::data! { chirp }).render()?.into_string();
            // Nobody listening is fine: the send only fails when no feed is open.
            let _ = POSTED.send(html.trim().into());
        }
        Ok(())
    }

    /// The HTML of chirps posted from now on.
    pub fn posted() -> tokio::sync::broadcast::Receiver<std::sync::Arc<str>> {
        POSTED.subscribe()
    }
}
