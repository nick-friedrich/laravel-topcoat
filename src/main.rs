mod backend;
mod web;

use std::process::ExitCode;

fn main() -> ExitCode {
    // `cargo run -- migrate` and other Laravel console commands go to Laravel.
    if std::env::args().nth(1).is_some() {
        return backend::configure().run();
    }

    let app = backend::configure().create();
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        app.boot().await.expect("Laravel failed to boot");
        topcoat::start(web::router(app)).await.unwrap();
    });
    ExitCode::SUCCESS
}
