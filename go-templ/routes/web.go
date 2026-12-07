package routes

import (
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"app/handlers/chirps"
	"app/handlers/sessions"
)

func Web(route *routing.Router, cfg *config.Config) {
	route.Get("/", chirps.Index).Name("home")
	route.Get("/login", func(*web.Request) *web.Response { return web.Redirect("/") }).Name("login")
	route.Post("/login", sessions.Store)

	route.Middleware(auth.Authenticate{}).Group(func(route *routing.Router) {
		route.Post("/chirps", chirps.Store).Name("chirps.store")
		route.Post("/logout", sessions.Destroy).Name("logout")
	})

	route.Fallback(func(*web.Request) *web.Response {
		return web.Abort(http.StatusNotFound)
	})
}
