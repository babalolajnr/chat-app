use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_root_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_root_to_rooms(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.get("/").acting_as(&user).await.assert_redirect_to("/rooms");
}
