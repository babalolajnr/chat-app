use laravel::console::{Console, command};

use crate::models::{Message, Room, User};

/// Display chat application statistics.
#[command("chat:stats")]
async fn chat_stats(console: &mut Console) -> laravel::Result<()> {
    let users = User::query().count().await?;
    let rooms = Room::query().count().await?;
    let messages = Message::query().count().await?;

    console.line(format!("Users: {users} | Rooms: {rooms} | Messages: {messages}"));

    Ok(())
}
