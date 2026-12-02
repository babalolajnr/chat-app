use laravel::auth::Auth;
use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::auth;
use crate::models::{Message, Room, RoomPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRoom {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    pub is_private: Option<bool>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let room = accessible_rooms(&user).await?.into_iter().next();

    match room {
        Some(room) => Ok(redirect!(show, &room)),
        None => {
            let room = create_default_room(user.id).await?;
            Ok(redirect!(show, &room))
        }
    }
}

pub async fn show(user: Authenticated<User>, room: Room) -> laravel::Result<Page> {
    user.authorize(RoomPolicy::view, &room).await?;

    let rooms = accessible_rooms(&user).await?;
    let mut messages = Message::query()
        .filter(Message::room_id.eq(room.id))
        .with(Message::user)
        .order_by(Message::created_at.desc())
        .order_by(Message::id.desc())
        .limit(100)
        .get()
        .await?;
    messages.reverse();

    let (room_count, message_count): (u64, u64) = cache::remember("rooms:stats", 10.minutes(), async || {
        let r = Room::query().count().await?;
        let m = Message::query().count().await?;
        Ok((r, m))
    })
    .await?;

    let can_delete = user.can(RoomPolicy::delete, &room).await?;

    Ok(inertia::render(
        "rooms/Show",
        props! {
            room,
            rooms,
            messages,
            canDelete => can_delete,
            stats => props! {
                rooms => room_count,
                messages => message_count,
            },
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewRoom>) -> laravel::Result<Redirect> {
    let base_slug = slugify(&form.name);
    let slug = if Room::query().filter(Room::slug.eq(&base_slug)).exists().await? {
        format!("{base_slug}-{}", laravel::now().timestamp().as_second())
    } else {
        base_slug
    };

    let room = create!(Room {
        owner_id: user.id,
        name: form.name,
        slug,
        description: form.description,
        is_private: form.is_private.unwrap_or(false),
    })
    .await?;

    if room.is_private {
        room.members().attach(user.id).await?;
    }

    cache::forget("rooms:stats").await?;

    Ok(redirect!(show, &room))
}

pub async fn destroy(user: Authenticated<User>, room: Room) -> laravel::Result<Redirect> {
    user.authorize(RoomPolicy::delete, &room).await?;

    room.delete().await?;
    cache::forget("rooms:stats").await?;

    Ok(redirect!(index))
}

async fn accessible_rooms(user: &User) -> laravel::Result<Vec<Room>> {
    let all_rooms = Room::query()
        .with_count(Room::messages)
        .order_by(Room::name.asc())
        .get()
        .await?;

    let mut visible = Vec::with_capacity(all_rooms.len());
    for room in all_rooms {
        if !room.is_private || room.owner_id == user.id {
            visible.push(room);
        } else {
            let members = room.members().get().await?;
            if members.iter().any(|member| member.id == user.id) {
                visible.push(room);
            }
        }
    }

    Ok(visible)
}

async fn create_default_room(owner_id: i64) -> laravel::Result<Room> {
    create!(Room {
        owner_id,
        name: "General".to_string(),
        slug: "general".to_string(),
        description: Some("General team chat".to_string()),
        is_private: false,
    })
    .await
}

fn slugify(value: &str) -> String {
    let slug: String = value
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();

    let collapsed: Vec<&str> = slug.split('-').filter(|s| !s.is_empty()).collect();
    if collapsed.is_empty() {
        "room".to_string()
    } else {
        collapsed.join("-")
    }
}

pub async fn root(auth: Auth<User>) -> laravel::Result<Redirect> {
    if auth.check().await? {
        Ok(redirect!(index))
    } else {
        Ok(redirect!(auth::show_login))
    }
}
