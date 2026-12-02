use app::http::guards::hash_token;
use app::models::{Room, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn api_routes_require_valid_bearer_token(app: Application) -> laravel::Result<()> {
    app.get("/api/me")
        .header("Accept", "application/json")
        .await
        .assert_status(401);

    let mut user = User::factory().create().await?;
    let token = "test-secret-bearer-token";
    update!(user {
        api_token: Some(hash_token(token)),
    })
    .await?;

    Room::factory().for_(Room::owner, &user).create().await?;

    app.get("/api/me").token(token).await.assert_ok().assert_json(json!({
        "id": user.id,
        "email": user.email,
    }));

    app.get("/api/rooms").token(token).await.assert_ok();

    Ok(())
}
