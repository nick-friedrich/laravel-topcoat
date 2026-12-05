# Laravel Rust frontends: Topcoat vs Inertia + React (2026-12-05)

The same Chirper (login, feed, composer, logout) built twice on Laravel Rust 0.2:
- [the repo root](..): Topcoat 0.12.1 pages inside Laravel's `web` fallback.
- [inertia/](../inertia): Laravel's official starter (`laravel new --rust`, CLI 0.5.1):
  Inertia 3, React 19, TypeScript, Tailwind 4, Vite Plus. Switched to SQLite.

`python3 bench/measure.py builds|sizes|runtime|loc` writes `results/*.json`. Apple M4, 16 GB, AC power.
- Builds: clean release builds in throwaway target/build dirs (the starter shares one build dir
  across all Laravel Rust projects), rotating order, 60 s cool-down. Page edit: change the
  subtitle and rebuild (`cargo build` for Topcoat, `npm run build` for Inertia; Vite's dev
  server would hot-reload without a build).
- Runtime: release binaries, `APP_ENV=production`, cookie sessions for both (the starter
  defaults to database sessions), GET `/` as a guest. k6 on the same Mac, 50 clients, 20 s.
  RSS sampled with `ps`. Inertia SSR = `node bootstrap/ssr/app.js` (Node 26.14).
- JS sent: every script the first HTML loads, raw and gzip -9.

## Results

| | Topcoat | Inertia (no SSR) | Inertia + SSR |
|---|---|---|---|
| JS sent (raw / gzip) | 48.6 / 15.2 KB | 349 / 108 KB | 349 / 108 KB |
| Feed in the first HTML | yes | no (JSON only) | yes |
| RAM idle | 20.9 MB | 27.6 MB | 29.0 MB + 81.6 MB Node |
| RAM peak under load | 32.3 MB | 56.2 MB | 60.4 MB + 239.1 MB Node |
| Requests/s | 22,541 | 26,160 | 14,570 |
| p95 latency | 3.5 ms | 2.8 ms | 5.8 ms |
| Clean release build | 96.8 / 95.9 s | 84.5 / 85.8 s | |
| Binary (stripped) | 39.3 MB (29.7) | 36.2 MB (27.5) | + Node |
| Rebuild after a page edit | 2.7 s | 0.7 s (`npm run build`; Vite HMR is instant) | |
| Lines for the app | 389 | 494 | |

One tiny app on one laptop, with the load generator on the same machine: a comparison, not a law.
