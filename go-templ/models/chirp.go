package models

import (
	"context"
	"time"

	"go.laravel.com/model"
)

type Chirp struct {
	ID        int64     `json:"id"`
	Text      string    `json:"text"`
	UserID    int64     `json:"user_id"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	User *User `json:"user,omitzero" model:"belongs_to"`
}

func Feed(ctx context.Context, limit int) ([]Chirp, error) {
	return model.Query[Chirp]().With("user").OrderByDesc("id").Limit(limit).Get(ctx)
}
