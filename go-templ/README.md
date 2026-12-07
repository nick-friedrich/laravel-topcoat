# Chirper: Laravel Go + Templ + Svelte islands

The same Chirper as the [Topcoat](../) and [Inertia + React](../inertia) apps in this repo, on Laravel for Go v0.1.1. Pages are rendered on the server with [Templ](https://templ.guide) through [laravel-templ](https://github.com/nick-friedrich/laravel-templ). The composer is the only interactive part: a Svelte 5 island (`resources/js/islands/Composer.svelte`) with a live character counter. Without JavaScript, the same form works as plain HTML.

- `resources/pages/chirps.templ`: the page (feed, login form, composer island)
- `resources/js/islands.ts`: mounts `data-island` elements; Svelte loads only when a page has one
- `handlers/chirps`, `handlers/sessions`: feed, posting, login, logout
- `tests/feature`: HTTP tests (`go test ./...`)

## Run it

```shell
npm install
cp .env.example .env            # then set APP_KEY: go run . key:generate
go run . migrate:fresh --seed   # SQLite; users ferris@example.com / taylor@example.com, password "password"
npm run build
go run . serve                  # http://localhost:8080
```

For development, `npm run dev` runs the server, Vite and the Templ watcher together.
