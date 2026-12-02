use laravel::event::Event;
use laravel::queue::Queueable;
use laravel::time::Timestamp;

#[derive(Event, Queueable)]
#[event(broadcast(presence = "rooms.{room_id}"))]
pub struct MessageSent {
    pub id: i64,
    pub room_id: i64,
    pub room_name: String,
    pub user_id: i64,
    pub user_name: String,
    pub body: String,
    pub created_at: Timestamp,
}

#[derive(Event, Queueable)]
#[event(broadcast(presence = "rooms.{room_id}"))]
pub struct MessageDeleted {
    pub id: i64,
    pub room_id: i64,
}
