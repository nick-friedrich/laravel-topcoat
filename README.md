# Laravel Rust + Topcoat in one binary (prototype, 2026-12-05)

- `src/backend`: Laravel Rust 0.2: users with session login, models, migrations, validation,
  a read-only JSON API under `/api`.
- `src/web`: Topcoat 0.12.1 pages, shards and procedures (browser code is Rust compiled to JS).
- `src/bridge.rs`: Laravel serves every request. Its `web` fallback route (after session, CSRF and
  auth middleware) attaches Laravel's `Auth<User>` to the request and hands it to Topcoat's
  `TowerService`. Topcoat handlers call `bridge::auth(cx)` to read the user, log in and log out,
  and use Laravel models directly.

Run once: `cargo run -- migrate` and `cargo run -- key:generate`. Then `topcoat dev`
(Topcoat CLI 0.12.1) and open http://127.0.0.1:3000. Users: `ferris@example.com` and
`taylor@example.com`, password `password`.

## Compared with Inertia + React

[`inertia/`](inertia) is the same Chirper built with Laravel's official Rust starter (Inertia,
React, TypeScript, Tailwind, Vite). [`bench/`](bench) measures both: JavaScript sent, RAM
(with and without Node for server rendering), requests per second, build times and lines of code.

## Laravel Go + Templ + Svelte islands

[`go-templ/`](go-templ) is the same Chirper in Laravel for Go: pages are
[Templ](https://templ.guide) components rendered on the server through
[laravel-templ](https://github.com/nick-friedrich/laravel-templ), and only the chirp composer is a
Svelte island. `bench/` measures it next to the other two; the numbers before it was added are in
`bench/results/before-go/`.

## htmx and Datastar

[`htmx/`](htmx) and [`datastar/`](datastar) are the same Chirper with no frontend build at all:
MiniJinja templates rendered by Laravel Rust, plus [htmx](https://htmx.org) 4 or
[Datastar](https://data-star.dev) 1.0 in the browser, and a live feed over server-sent events.
[`bench/hypermedia.py`](bench/hypermedia.py) measures both:

| | htmx 4 + SSE extension | Datastar 1.0 |
|---|---|---|
| JavaScript sent (logged in) | 43.4 KB (15.8 gzipped) | 35.7 KB (14.1 gzipped) |
| Response to a chirp post | 705 B of HTML | 22 B of JSON |
| One live update | 60 B | 140 B |
| Lines written (templates + Rust) | 151 | 145 |
| 1,000 open feeds | 62 MB RAM, all delivered in 12–18 ms | same |
| 5,000 open feeds | 213 MB RAM, all delivered in 50–61 ms | same |

For comparison, the Inertia + React version sends 349 KB (108 gzipped).

