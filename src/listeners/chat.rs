use laravel::cache;
use laravel::event::{Event, listener};
use laravel::mail;

use crate::events::{MessageDeleted, MessageSent};
use crate::mail::MentionNotification;
use crate::models::User;

#[listener(queued)]
pub async fn invalidate_room_cache_on_send(_event: Event<MessageSent>) -> laravel::Result<()> {
    cache::forget("rooms:stats").await?;

    Ok(())
}

#[listener(queued)]
pub async fn invalidate_room_cache_on_delete(_event: Event<MessageDeleted>) -> laravel::Result<()> {
    cache::forget("rooms:stats").await?;

    Ok(())
}

#[listener(queued)]
pub async fn notify_mentioned_users(event: Event<MessageSent>) -> laravel::Result<()> {
    let mentions: Vec<String> = event
        .body
        .split_whitespace()
        .filter_map(|word| word.strip_prefix('@'))
        .map(|name| {
            name.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_')
                .to_lowercase()
        })
        .filter(|name| !name.is_empty())
        .collect();

    if mentions.is_empty() {
        return Ok(());
    }

    let users = User::all().await?;

    for user in users {
        if user.id == event.user_id {
            continue;
        }

        let first_name = user.name.split_whitespace().next().unwrap_or(&user.name).to_lowercase();
        let full_name = user.name.to_lowercase();

        if mentions.iter().any(|m| m == &first_name || m == &full_name) {
            mail::to(&user.email)
                .send(MentionNotification {
                    recipient_name: user.name.clone(),
                    sender_name: event.user_name.clone(),
                    room_name: event.room_name.clone(),
                    body: event.body.clone(),
                })
                .await?;
        }
    }

    Ok(())
}
