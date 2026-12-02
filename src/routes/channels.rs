use laravel::broadcast::{Channels, Member};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Room, RoomPolicy, User};

pub fn routes(channel: &mut Channels) {
    channel.presence("rooms.{room}", authorize_room);
}

async fn authorize_room(room: Room, user: Authenticated<User>) -> laravel::Result<Option<Member>> {
    if !user.can(RoomPolicy::view, &room).await? {
        return Ok(None);
    }

    Ok(Some(Member::new(
        user.id.to_string(),
        json!({ "id": user.id, "name": user.name }),
    )?))
}
