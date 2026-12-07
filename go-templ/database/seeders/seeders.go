package seeders

import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/hash"
	"go.laravel.com/model"

	"app/models"
)

var All = []laravel.Seeder{
	{Name: "database", Run: database},
}

// Two users, both with the password "password", and two chirps.
func database(ctx context.Context) error {
	password, err := hash.Make(ctx, "password")
	if err != nil {
		return err
	}

	taylor := models.User{Name: "Taylor", Email: "taylor@example.com", Password: password}
	ferris := models.User{Name: "Ferris", Email: "ferris@example.com", Password: password}
	for _, user := range []*models.User{&taylor, &ferris} {
		if err := model.Create(ctx, user); err != nil {
			return err
		}
	}

	for _, chirp := range []models.Chirp{
		{Text: "Laravel now speaks Go.", UserID: taylor.ID},
		{Text: "And this page is Templ, with one Svelte island.", UserID: ferris.ID},
	} {
		if err := model.Create(ctx, &chirp); err != nil {
			return err
		}
	}

	return nil
}
