use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_update_profile_and_changing_email_clears_verification(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    assert!(user.email_verified_at.is_some());

    app.patch("/settings/profile")
        .acting_as(&user)
        .json(json!({
            "name": "Updated Name",
            "email": "updated@example.com",
        }))
        .await
        .assert_redirect();

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.name, "Updated Name");
    assert_eq!(updated.email, "updated@example.com");
    assert!(updated.email_verified_at.is_none());
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn users_can_update_password_with_valid_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .json(json!({
            "current_password": "wrong-password",
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_status(422);

    app.put("/settings/password")
        .acting_as(&user)
        .json(json!({
            "current_password": "password",
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_redirect();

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
async fn users_can_generate_and_revoke_api_token_and_delete_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/api-token").acting_as(&user).await.assert_redirect();

    let with_token = User::find_or_fail(user.id).await?;
    assert!(with_token.api_token.is_some());

    app.delete("/settings/api-token")
        .acting_as(&with_token)
        .await
        .assert_redirect();

    let without_token = User::find_or_fail(user.id).await?;
    assert!(without_token.api_token.is_none());

    app.delete("/settings/profile")
        .acting_as(&without_token)
        .json(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/login");

    assert!(User::find(user.id).await?.is_none());

    Ok(())
}
