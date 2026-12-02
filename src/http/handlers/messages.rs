use laravel::model::create;
use laravel::prelude::*;

use crate::events::{MessageDeleted, MessageSent};
use crate::http::handlers::rooms;
use crate::models::{Message, MessagePolicy, Room, RoomPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewMessage {
    #[validate(required, max_length(2000))]
    pub body: String,
}

pub async fn store(user: Authenticated<User>, room: Room, Valid(form): Valid<NewMessage>) -> laravel::Result<Redirect> {
    user.authorize(RoomPolicy::view, &room).await?;

    let message = create!(Message {
        room_id: room.id,
        user_id: user.id,
        body: form.body,
    })
    .await?;

    MessageSent {
        id: message.id,
        room_id: room.id,
        room_name: room.name.clone(),
        user_id: user.id,
        user_name: user.name.clone(),
        body: message.body,
        created_at: message.created_at,
    }
    .dispatch()
    .await?;

    Ok(redirect!(rooms::show, &room))
}

pub async fn destroy(user: Authenticated<User>, room: Room, message: Message) -> laravel::Result<Redirect> {
    if message.room_id != room.id {
        laravel::abort!(404);
    }

    user.authorize(MessagePolicy::delete, &message).await?;

    let message_id = message.id;
    message.delete().await?;

    MessageDeleted {
        id: message_id,
        room_id: room.id,
    }
    .dispatch()
    .await?;

    Ok(redirect!(rooms::show, &room))
}
