package feature_test

import (
	"net/url"
	"testing"

	"go.laravel.com/db"

	"app/database/factories"
	"app/models"
	"app/tests"
)

func TestGuestsSeeTheFeedAndTheLoginForm(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	client.Create(factories.Chirp, func(c *models.Chirp) { c.UserID = user.ID; c.Text = "Rendered by Templ." })

	client.Get("/").AssertOK().
		AssertSee("Rendered by Templ.").
		AssertSeeHTML(`<input type="password" name="password" placeholder="Password">`)
}

func TestUsersGetTheComposerIsland(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Get("/").AssertOK().
		AssertSee("Logged in as").
		AssertSeeHTML(`data-island="Composer"`)
}

func TestUsersCanChirp(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/chirps", url.Values{"text": {"Hello from Go."}}).AssertRedirectToRoute("home")

	client.AssertDatabaseHas("chirps", db.Values{"user_id": user.ID, "text": "Hello from Go."})
}

func TestChirpsNeedText(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).From("/").Post("/chirps", url.Values{"text": {""}}).AssertRedirectBackWithErrors("text")

	client.AssertDatabaseEmpty("chirps")
}

func TestGuestsCannotChirp(t *testing.T) {
	client := tests.New(t)

	client.Post("/chirps", url.Values{"text": {"Hello?"}}).AssertRedirectToRoute("login")

	client.AssertDatabaseEmpty("chirps")
}
