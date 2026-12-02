use laravel::auth::{Auth, EmailVerification, MustVerifyEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::guards::hash_token;
use crate::http::handlers::auth;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
    #[validate(required)]
    pub password_confirmation: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    pub password: Password,
}

pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let api_token = session.get::<String>("api_token");

    Ok(inertia::render(
        "settings/Profile",
        props! {
            emailVerified => user.has_verified_email(),
            hasApiToken => user.api_token.is_some(),
            newApiToken => api_token,
        },
    ))
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = form.email != user.email;
    if email_changed && User::query().filter(User::email.eq(&form.email)).exists().await? {
        invalid!(email => "The email has already been taken.");
    }

    if email_changed {
        update!(user {
            name: form.name,
            email: form.email,
            email_verified_at: None::<Timestamp>,
        })
        .await?;
        verification.send_link(&user).await?;
    } else {
        update!(user { name: form.name }).await?;
    }

    Ok(Redirect::back().with("status", "Profile updated."))
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Password updated."))
}

pub async fn logout_other_devices(auth: Auth<User>, Valid(form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Logged out of other browser sessions."))
}

pub async fn generate_token(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let plaintext = str::random(40);
    let hashed = hash_token(&plaintext);

    update!(user {
        api_token: Some(hashed),
    })
    .await?;

    Ok(Redirect::back()
        .with("status", "API token generated. Copy it now—it will not be shown again.")
        .with("api_token", plaintext))
}

pub async fn revoke_token(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        api_token: None::<String>,
    })
    .await?;

    Ok(Redirect::back().with("status", "API token revoked."))
}

pub async fn destroy_account(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    Valid(form): Valid<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    let _ = &form.password;
    auth.logout().await?;
    user.delete().await?;
    inertia.clear_history();

    Ok(redirect!(auth::show_login).with("status", "Your account has been deleted."))
}
