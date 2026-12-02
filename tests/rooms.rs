use app::models::{Room, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn authenticated_users_can_create_and_view_rooms(app: Application) {
    let user = User::factory().create().await.unwrap();

    let response = app
        .post("/rooms")
        .acting_as(&user)
        .json(json!({
            "name": "Engineering",
            "description": "Backend and Rust discussion",
            "is_private": false,
        }))
        .await;

    let room = Room::query()
        .filter(Room::slug.eq("engineering"))
        .first()
        .await
        .unwrap()
        .expect("room should be created");

    response.assert_redirect_to(format!("/rooms/{}", room.id));

    app.get(format!("/rooms/{}", room.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("rooms/Show");
}

#[laravel::test]
async fn non_members_cannot_view_private_rooms(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let outsider = User::factory().create().await.unwrap();
    let room = Room::factory()
        .private()
        .for_(Room::owner, &owner)
        .create()
        .await
        .unwrap();

    app.get(format!("/rooms/{}", room.id))
        .acting_as(&outsider)
        .await
        .assert_forbidden();

    room.members().attach(outsider.id).await.unwrap();

    app.get(format!("/rooms/{}", room.id))
        .acting_as(&outsider)
        .await
        .assert_ok();
}

#[laravel::test]
async fn only_owner_can_delete_room(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let other = User::factory().create().await.unwrap();
    let room = Room::factory().for_(Room::owner, &owner).create().await.unwrap();

    app.delete(format!("/rooms/{}", room.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.delete(format!("/rooms/{}", room.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/rooms");

    assert!(Room::find(room.id).await.unwrap().is_none());
}
