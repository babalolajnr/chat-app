use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register_and_are_logged_in(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Jane Doe",
            "email": "jane@example.com",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await
        .assert_redirect_to("/rooms")
        .assert_authenticated();

    assert!(
        User::query()
            .filter(User::email.eq("jane@example.com"))
            .exists()
            .await
            .unwrap()
    );
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) {
    let user = User::factory().create().await.unwrap();

    let login = app
        .post("/login")
        .json(json!({
            "email": user.email,
            "password": "password",
        }))
        .await;

    login.assert_redirect_to("/rooms").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn invalid_credentials_fail_login(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/login")
        .json(json!({
            "email": user.email,
            "password": "wrong-password",
        }))
        .await
        .assert_status(422)
        .assert_guest();
}
