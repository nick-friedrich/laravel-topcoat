package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createChirpsTable(ctx context.Context) error {
	return schema.Create(ctx, "chirps", func(table *schema.Blueprint) {
		table.ID()
		table.Text("text")
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.Timestamps()
	})
}
