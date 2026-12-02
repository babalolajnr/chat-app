use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Room, User};

#[model]
pub struct Message {
    pub id: i64,
    pub room_id: i64,
    pub user_id: i64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub room: BelongsTo<Room>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct MessagePolicy;

#[policy]
impl MessagePolicy {
    pub async fn delete(user: &User, message: &Message) -> laravel::Result<bool> {
        if message.user_id == user.id {
            return Ok(true);
        }

        let room = Room::find(message.room_id).await?;
        Ok(room.is_some_and(|room| room.owner_id == user.id))
    }
}

#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        create!(Message {
            room: Room::factory(),
            user: User::factory(),
            body: fake.sentence(),
        })
    }
}
