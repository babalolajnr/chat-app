use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Message, Room, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let alice = create!(User::factory() {
        name: "Alice",
        email: "alice@example.com",
    })
    .await?;

    let bob = create!(User::factory() {
        name: "Bob",
        email: "bob@example.com",
    })
    .await?;

    let general = create!(Room {
        owner_id: alice.id,
        name: "General",
        slug: "general",
        description: Some("General team chat".to_string()),
        is_private: false,
    })
    .await?;

    let random = create!(Room {
        owner_id: bob.id,
        name: "Random",
        slug: "random",
        description: Some("Off-topic conversations".to_string()),
        is_private: false,
    })
    .await?;

    create!(Message {
        room_id: general.id,
        user_id: alice.id,
        body: "Welcome to #general! Start chatting in real time.".to_string(),
    })
    .await?;

    create!(Message {
        room_id: random.id,
        user_id: bob.id,
        body: "Hey everyone, welcome to #random!".to_string(),
    })
    .await?;

    Ok(())
}
