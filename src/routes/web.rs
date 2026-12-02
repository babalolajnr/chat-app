use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, messages, rooms};

pub fn routes(route: &mut Router) {
    route.get("/", rooms::root);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/rooms", rooms::index);
        route.post("/rooms", rooms::store);
        route.get("/rooms/{room}", rooms::show);
        route.delete("/rooms/{room}", rooms::destroy);

        route
            .post("/rooms/{room}/messages", messages::store)
            .middleware(Throttle::per_minute(30).bucket("messages"));
        route.delete("/rooms/{room}/messages/{message}", messages::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
