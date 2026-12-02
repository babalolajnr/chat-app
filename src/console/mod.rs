mod chat_stats;
mod inspire;

use laravel::cache;
use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::models::{Message, Room};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("chat:stats").daily();
    schedule.call(refresh_room_stats).hourly();
}

async fn refresh_room_stats() -> laravel::Result<()> {
    let room_count = Room::query().count().await?;
    let message_count = Message::query().count().await?;

    cache::put("rooms:stats", (room_count, message_count), 1.hours()).await?;

    Ok(())
}
