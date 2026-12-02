use laravel::auth::policy;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Message, User};

#[model]
pub struct Room {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub is_private: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_id")]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub messages: HasMany<Message>,
    #[belongs_to_many]
    pub members: BelongsToMany<User>,
}

pub struct RoomPolicy;

#[policy]
impl RoomPolicy {
    pub async fn view(user: &User, room: &Room) -> laravel::Result<bool> {
        if !room.is_private || room.owner_id == user.id {
            return Ok(true);
        }

        let members = room.members().get().await?;
        Ok(members.iter().any(|member| member.id == user.id))
    }

    pub fn update(user: &User, room: &Room) -> bool {
        room.owner_id == user.id
    }

    pub fn delete(user: &User, room: &Room) -> bool {
        room.owner_id == user.id
    }
}

#[factory(Room)]
pub struct RoomFactory;

impl RoomFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Room> {
        let name = fake.unique().word();
        let slug = name.to_lowercase();

        create!(Room {
            owner: User::factory(),
            name,
            slug,
            description: Some(fake.sentence()),
            is_private: false,
        })
    }

    pub fn private(self) -> Self {
        self.state(|room, _| room.is_private(true))
    }
}
