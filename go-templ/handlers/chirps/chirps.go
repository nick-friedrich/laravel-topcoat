package chirps

import (
	laraveltempl "github.com/nick-friedrich/laravel-templ"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/models"
	"app/resources/pages"
)

type NewChirp struct {
	Text string `json:"text"`
}

func (f *NewChirp) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.Text, rule.Required, rule.Max(280)),
	)
}

func Index(r *web.Request) *web.Response {
	chirps, err := models.Feed(r, 50)
	if err != nil {
		return web.Fail(err)
	}

	return laraveltempl.Render(r, pages.Chirps(models.CurrentUser(r), chirps))
}

func Store(r *web.Request) *web.Response {
	form, err := r.Validate[NewChirp]()
	if err != nil {
		return web.Fail(err)
	}

	chirp := models.Chirp{Text: form.Text, UserID: models.CurrentUser(r).ID}
	if err := model.Create(r, &chirp); err != nil {
		return web.Fail(err)
	}

	return web.RedirectRoute("home")
}
