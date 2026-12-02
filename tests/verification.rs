use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_are_redirected_to_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/rooms")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn users_can_resend_and_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    let link = &emails[0].mailable().url;

    app.get(link).acting_as(&user).await.assert_redirect_to("/rooms");

    let refreshed = User::find_or_fail(user.id).await?;
    assert!(refreshed.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn invalid_verification_link_redirects_with_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/invalid-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    let refreshed = User::find_or_fail(user.id).await?;
    assert!(refreshed.email_verified_at.is_none());

    Ok(())
}
