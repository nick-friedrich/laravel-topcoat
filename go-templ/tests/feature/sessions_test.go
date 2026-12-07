package feature_test

import (
	"net/url"
	"testing"

	"app/database/factories"
	"app/models"
	"app/tests"
)

func TestUsersCanLogIn(t *testing.T) {
	client := tests.New(t)
	client.Create(factories.User, func(u *models.User) { u.Email = "ferris@example.com" })

	client.Post("/login", url.Values{"email": {"Ferris@Example.com"}, "password": {"password"}}).AssertRedirectToRoute("home")

	client.Get("/").AssertSee("Logged in as")
}

func TestAWrongPasswordIsRejected(t *testing.T) {
	client := tests.New(t)
	client.Create(factories.User, func(u *models.User) { u.Email = "ferris@example.com" })

	client.From("/").Post("/login", url.Values{"email": {"ferris@example.com"}, "password": {"hunter2"}}).AssertRedirectBackWithErrors("email")
}

func TestUsersCanLogOut(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/logout", nil).AssertRedirectToRoute("home")
}
