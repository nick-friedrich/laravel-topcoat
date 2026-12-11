use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chirps", |table| {
            table.id();
            table.string("text");
            table.foreign_id("user_id").constrained();
            table.timestamps();
        })
        .await
}
