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
