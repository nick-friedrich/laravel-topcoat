package factories

import (
	"go.laravel.com/factory"

	"app/models"
)

var Chirp = factory.New(func(fake *factory.Faker) models.Chirp {
	return models.Chirp{Text: fake.Sentence()}
})
