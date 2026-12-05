# Laravel Rust frontends: Topcoat vs Inertia + React (2026-12-05)

The same Chirper (login, feed, composer, logout) built twice on Laravel Rust 0.2:
- [laravel-topcoat](../laravel-topcoat): Topcoat 0.12.1 pages inside Laravel's `web` fallback.
- [chirper-inertia](../chirper-inertia): Laravel's official starter (`laravel new --rust`, CLI 0.5.1):
  Inertia 3, React 19, TypeScript, Tailwind 4, Vite Plus. Switched to SQLite.

`python3 measure.py builds|sizes|runtime|loc` writes `results/*.json`. Apple M4, 16 GB, AC power.
- Builds: clean release builds in throwaway target/build dirs (the starter shares one build dir
  across all Laravel Rust projects), rotating order, 60 s cool-down. Page edit: change the
  subtitle and rebuild (`cargo build` for Topcoat, `npm run build` for Inertia; Vite's dev
  server would hot-reload without a build).
- Runtime: release binaries, `APP_ENV=production`, cookie sessions for both (the starter
  defaults to database sessions), GET `/` as a guest. k6 on the same Mac, 50 clients, 20 s.
  RSS sampled with `ps`. Inertia SSR = `node bootstrap/ssr/app.js` (Node 26.14).
- JS sent: every script the first HTML loads, raw and gzip -9.
