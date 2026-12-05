mod backend;
mod bridge;
mod web;

use std::process::ExitCode;

use topcoat::router::{Router, tower::{TowerRoute, TowerService}};

fn main() -> ExitCode {
    // `cargo run -- migrate` and other Laravel console commands go to Laravel.
    if std::env::args().nth(1).is_some() {
        return backend::configure().run();
    }

    let app = backend::configure().create();
    bridge::set_topcoat(TowerService::new(web::router()));

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        app.boot().await.expect("Laravel failed to boot");
        // Laravel answers every request. Topcoat's `start` only runs the HTTP server, so
        // `topcoat dev` can still build the assets and reload the page.
        let laravel = app.into_router();
        let server = Router::builder()
            .route(TowerRoute::any("/", laravel.clone()))
            .route(TowerRoute::any("/{*path}", laravel))
            .build();
        topcoat::start(server).await.unwrap();
    });
    ExitCode::SUCCESS
}
