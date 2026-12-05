# Laravel Rust + Topcoat in one binary (prototype, 2026-12-05)

- `src/backend`: Laravel Rust 0.1 (models, migrations, validation, JSON API under `/api`).
- `src/web`: Topcoat 0.12.1 pages. Laravel's axum router is mounted with
  `TowerRoute::any("/api/{*rest}", app.clone().into_router())`; Topcoat handlers call
  Laravel models through `Application::scope`.

Run: `cargo run -- migrate` once, then `topcoat dev` (Topcoat CLI 0.12.1) and open http://127.0.0.1:3000.
Any other argument goes to Laravel's console, e.g. `cargo run -- route:list`.
