use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_request_and_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = &emails[0].mailable().token;

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetPassword");

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .json(json!({
            "email": user.email,
            "password": "new-password-123",
        }))
        .await
        .assert_redirect_to("/rooms")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_reset_token_renders_expired_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/reset-password/bad-token?email={}", user.email))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetLinkExpired");

    Ok(())
}
