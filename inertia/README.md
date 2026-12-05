# Chirper: Laravel Rust + Inertia + React

The comparison app: the same Chirper as the Topcoat version in the repo root, built the
traditional way with Laravel's official starter (`laravel new chirper-inertia --rust`, Laravel
CLI 0.5.1). Laravel Rust 0.2, Inertia 3, React 19, TypeScript, Tailwind 4, Vite Plus. The only
changes to the starter's setup: SQLite instead of PostgreSQL, and the welcome page replaced by
the Chirper (`src/http/handlers/`, `src/models/chirp.rs`, `resources/js/pages/Chirps.tsx`).

```sh
cd inertia
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed
npm ci && npm run build
cargo run               # http://127.0.0.1:8000
```

Log in as `ferris@example.com` or `taylor@example.com`, password `password`.
Measurements against the Topcoat version: [bench/](../bench).
