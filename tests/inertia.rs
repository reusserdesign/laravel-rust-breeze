//! Compiles the Inertia stacks' handlers, routes, and tests against a test application, and runs
//! the published tests.

extern crate self as app;

mod common;

#[path = "../stubs/rust/inertia/src/http/handlers/dashboard.rs"]
pub mod dashboard;
#[path = "../stubs/rust/inertia/src/http/handlers/passwords.rs"]
pub mod passwords;
#[path = "../stubs/rust/inertia/src/http/handlers/profile.rs"]
pub mod profile;
#[path = "../stubs/rust/inertia/src/http/handlers/registrations.rs"]
pub mod registrations;
#[path = "../stubs/rust/inertia/src/http/handlers/sessions.rs"]
pub mod sessions;
#[path = "../stubs/rust/inertia/src/http/handlers/verification.rs"]
pub mod verification;
#[path = "../stubs/rust/inertia/src/http/handlers/welcome.rs"]
pub mod welcome;

#[path = "../stubs/rust/inertia/src/routes/auth.rs"]
pub mod auth_routes;
#[path = "../stubs/rust/inertia/src/routes/web.rs"]
pub mod web_routes;

pub mod models {
    pub use crate::common::{User, UserFactory};
}

pub mod http {
    pub mod handlers {
        pub use crate::{dashboard, passwords, profile, registrations, sessions, verification, welcome};
    }

    /// The skeleton's middleware, with the user that the installer shares.
    pub struct HandleInertiaRequests;

    impl laravel::inertia::Middleware for HandleInertiaRequests {
        async fn share(&self, request: &laravel::http::Request) -> laravel::Result<laravel::inertia::Props> {
            use crate::models::User;
            use serde_json::json;

            Ok(laravel::inertia::props! {
                auth => json!({ "user": request.user::<User>().await? }),
                status => request.session().ok().and_then(|session| session.get::<String>("status")),
            })
        }
    }
}

pub mod routes {
    pub use crate::{auth_routes as auth, web_routes as web};
}

pub mod testing {
    use laravel::Application;

    pub fn create() -> Application {
        crate::common::configure(concat!(env!("CARGO_MANIFEST_DIR"), "/stubs/react"))
            .with_routing(|routing, _| {
                routing.web(crate::routes::web::routes);
            })
            .with_middleware(|middleware, _| {
                middleware.web(|web| {
                    web.append(laravel::inertia::middleware(crate::http::HandleInertiaRequests));
                });
            })
            .create()
    }
}

#[path = "../stubs/rust/inertia/tests/authentication.rs"]
mod authentication;
#[path = "../stubs/rust/inertia/tests/email_verification.rs"]
mod email_verification;
#[path = "../stubs/rust/inertia/tests/password_confirmation.rs"]
mod password_confirmation;
#[path = "../stubs/rust/inertia/tests/password_reset.rs"]
mod password_reset;
#[path = "../stubs/rust/inertia/tests/password_update.rs"]
mod password_update;
#[path = "../stubs/rust/inertia/tests/profile.rs"]
mod profile_tests;
#[path = "../stubs/rust/inertia/tests/registration.rs"]
mod registration;
