use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::mail::{MaildevConfig, MaildevTransport};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            let raw_host: String = env.get("MAILDEV_HOST").unwrap_or_default();
            let host = if raw_host.is_empty() {
                "127.0.0.1".to_string()
            } else {
                raw_host.to_string()
            };
            let port: u16 = env.get("MAILDEV_PORT").unwrap_or(1025);

            config.set(MaildevConfig { host, port });
            config.mail.add_mailer("maildev", MailerConfig::custom("maildev"));
        })
        .with_services(|app| {
            app.mail().extend("maildev", async |app, _mailer| {
                let cfg = app.config().section::<MaildevConfig>();
                Ok(MaildevTransport {
                    host: cfg.host.clone(),
                    port: cfg.port,
                })
            });
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
