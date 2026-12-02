use app::events::{MessageDeleted, MessageSent};
use app::models::{Message, Room, User};
use laravel::broadcast;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sending_a_message_persists_and_broadcasts(app: Application) {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await.unwrap();
    let room = Room::factory().for_(Room::owner, &user).create().await.unwrap();

    app.post(format!("/rooms/{}/messages", room.id))
        .acting_as(&user)
        .json(json!({ "body": "Hello from Laravel Rust!" }))
        .await
        .assert_redirect_to(format!("/rooms/{}", room.id));

    assert!(
        Message::query()
            .filter(Message::room_id.eq(room.id) & Message::body.eq("Hello from Laravel Rust!"))
            .exists()
            .await
            .unwrap()
    );

    broadcasts.assert_broadcasted::<MessageSent>();
}

#[laravel::test]
async fn only_author_or_room_owner_can_delete_a_message(app: Application) {
    let broadcasts = broadcast::fake();
    let owner = User::factory().create().await.unwrap();
    let author = User::factory().create().await.unwrap();
    let stranger = User::factory().create().await.unwrap();

    let room = Room::factory().for_(Room::owner, &owner).create().await.unwrap();

    let message = Message::factory()
        .for_(Message::room, &room)
        .for_(Message::user, &author)
        .create()
        .await
        .unwrap();

    app.delete(format!("/rooms/{}/messages/{}", room.id, message.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    app.delete(format!("/rooms/{}/messages/{}", room.id, message.id))
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/rooms/{}", room.id));

    assert!(Message::find(message.id).await.unwrap().is_none());
    broadcasts.assert_broadcasted::<MessageDeleted>();
}
