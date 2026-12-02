use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rooms", |table| {
            table.id();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.string("description").nullable();
            table.boolean("is_private").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("room_user", |table| {
            table.id();
            table.foreign_id("room_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["room_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("messages", |table| {
            table.id();
            table.foreign_id("room_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["room_id", "created_at"]);
        })
        .await
}
