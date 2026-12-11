# Chirper: Laravel Rust + htmx 4

The same Chirper as the other apps in this repo, with no frontend build: pages are
[MiniJinja](https://docs.rs/minijinja) templates rendered by Laravel Rust 0.2
(`resources/views/`), and the browser gets one small library.

[htmx](https://htmx.org) 4.0.2 with its SSE extension (`public/js/`). The composer posts with `hx-post` and the server answers with HTML: a fresh composer, or the same composer with the error and a 422. The character counter is three lines of plain JavaScript in `hx-on:input`.

Live feed: when a chirp is saved, Laravel renders it once and an in-process tokio broadcast
channel hands it to every open server-sent events stream (`/feed`), so every open
browser gets it at once. With JavaScript off, the form still posts normally and validation errors
come back through the session.

```sh
cd htmx
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed
cargo run               # http://127.0.0.1:8000
cargo test              # 5 feature tests
```

Log in as `ferris@example.com` or `taylor@example.com`, password `password`.
Measurements next to the other version: [bench/hypermedia.py](../bench/hypermedia.py).
