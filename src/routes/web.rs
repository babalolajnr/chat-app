use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, messages, passwords, rooms, settings, verification};

pub fn routes(route: &mut Router) {
    route.get("/", rooms::root);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);

        route.get("/forgot-password", passwords::show_forgot_password);
        route
            .post("/forgot-password", passwords::send_reset_link)
            .middleware(Throttle::per_minute(6).bucket("forgot-password"));
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route
            .post("/reset-password", passwords::reset_password)
            .middleware(Throttle::per_minute(6).bucket("reset-password"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/verify-email", verification::notice);
        route
            .post("/verify-email", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/settings/profile", settings::show);
        route.patch("/settings/profile", settings::update_profile);
        route.put("/settings/password", settings::update_password);
        route.post("/settings/logout-other-devices", settings::logout_other_devices);
        route.post("/settings/api-token", settings::generate_token);
        route.delete("/settings/api-token", settings::revoke_token);
        route.delete("/settings/profile", settings::destroy_account);

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/rooms", rooms::index);
            route.post("/rooms", rooms::store);
            route.get("/rooms/{room}", rooms::show);
            route.delete("/rooms/{room}", rooms::destroy);

            route
                .post("/rooms/{room}/messages", messages::store)
                .middleware(Throttle::per_minute(30).bucket("messages"));
            route.delete("/rooms/{room}/messages/{message}", messages::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}
