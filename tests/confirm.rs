//! `require_password`, the `password.confirm` middleware.

use std::time::Duration;

use laravel::Application;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_KEY", "base64:2fl+Ktvkfl+Fuz4Qp/A75G2RTiWVA/ZoKZvp6fiiM10="),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("SESSION_DRIVER", "memory"),
        ])
        .with_providers(|providers| {
            providers.add(laravel_breeze::Breeze);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route
                    .get("/billing", async || "billing")
                    .middleware(laravel_breeze::require_password);
                route
                    .get("/account", async || "account")
                    .middleware(laravel_breeze::require_password_within(Duration::from_secs(60)));
                route.post("/confirm", async |session: Session| {
                    laravel_breeze::confirm_password(&session);
                    Redirect::to("/")
                });
            });
        })
        .create()
}

fn seconds_ago(seconds: i64) -> i64 {
    laravel::now().timestamp().as_second() - seconds
}

#[laravel::test(app = create)]
async fn an_unconfirmed_user_is_sent_to_confirm_their_password(app: Application) {
    app.get("/billing")
        .await
        .assert_redirect_contains("/confirm-password")
        .assert_session_has("url.intended", "http://localhost/billing");
}

#[laravel::test(app = create)]
async fn a_json_request_gets_423(app: Application) {
    app.get("/billing")
        .header("accept", "application/json")
        .await
        .assert_status(423);
}

#[laravel::test(app = create)]
async fn a_recent_confirmation_passes(app: Application) {
    app.get("/billing")
        .with_session(json!({ laravel_breeze::CONFIRMED_AT: seconds_ago(60) }))
        .await
        .assert_ok()
        .assert_see("billing");
}

#[laravel::test(app = create)]
async fn a_confirmation_expires_after_the_timeout(app: Application) {
    app.get("/billing")
        .with_session(json!({ laravel_breeze::CONFIRMED_AT: seconds_ago(10_801) }))
        .await
        .assert_redirect_contains("/confirm-password");

    app.get("/account")
        .with_session(json!({ laravel_breeze::CONFIRMED_AT: seconds_ago(61) }))
        .await
        .assert_redirect_contains("/confirm-password");
}

#[laravel::test(app = create)]
async fn confirming_records_the_time(app: Application) {
    app.post("/confirm")
        .await
        .assert_session_present(laravel_breeze::CONFIRMED_AT);
}
