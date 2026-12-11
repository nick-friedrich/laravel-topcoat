# Chirper: Laravel Rust + Datastar 1.0

The same Chirper as the other apps in this repo, with no frontend build: pages are
[MiniJinja](https://docs.rs/minijinja) templates rendered by Laravel Rust 0.2
(`resources/views/`), and the browser gets one small library.

[Datastar](https://data-star.dev) 1.0.5 (`public/js/`). The form declares signals (`data-signals`), the counter, red colour and disabled button are attribute expressions, and a post answers with JSON that is merged into the signals (22 bytes for a successful chirp). No JavaScript of my own.

Live feed: when a chirp is saved, Laravel renders it once and an in-process tokio broadcast
channel hands it to every open server-sent events stream (`/feed`), so every open
browser gets it at once. With JavaScript off, the form still posts normally and validation errors
come back through the session.

```sh
cd datastar
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed
cargo run               # http://127.0.0.1:8000
cargo test              # 5 feature tests
```

Log in as `ferris@example.com` or `taylor@example.com`, password `password`.
Measurements next to the other version: [bench/hypermedia.py](../bench/hypermedia.py).
