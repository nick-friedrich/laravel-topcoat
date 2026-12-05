use laravel::testing::prelude::*;

#[laravel::test]
async fn the_feed_renders(app: Application) {
    app.get("/").await.assert_ok();
}
