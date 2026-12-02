use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::models::{Room, User};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", async |Authenticated(user): Authenticated<User>| Json(user));

        route.get(
            "/rooms",
            async |Authenticated(user): Authenticated<User>| -> laravel::Result<Json<Vec<Room>>> {
                let rooms = Room::query()
                    .filter(Room::is_private.eq(false) | Room::owner_id.eq(user.id))
                    .order_by(Room::name.asc())
                    .get()
                    .await?;

                Ok(Json(rooms))
            },
        );
    });
}
