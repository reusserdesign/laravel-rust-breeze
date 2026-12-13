//! Compiles the html stack's handlers, routes, and tests against a test application, and runs the
//! published tests, rendering the stack's views.

extern crate self as app;

mod common;

#[path = "../stubs/rust/html/src/http/handlers/dashboard.rs"]
pub mod dashboard;
#[path = "../stubs/rust/html/src/http/handlers/passwords.rs"]
pub mod passwords;
#[path = "../stubs/rust/html/src/http/handlers/profile.rs"]
pub mod profile;
#[path = "../stubs/rust/html/src/http/handlers/registrations.rs"]
pub mod registrations;
#[path = "../stubs/rust/html/src/http/handlers/sessions.rs"]
pub mod sessions;
#[path = "../stubs/rust/html/src/http/handlers/verification.rs"]
pub mod verification;
#[path = "../stubs/rust/html/src/http/handlers/welcome.rs"]
pub mod welcome;

#[path = "../stubs/rust/html/src/routes/auth.rs"]
pub mod auth_routes;
#[path = "../stubs/rust/html/src/routes/web.rs"]
pub mod web_routes;

pub mod models {
    pub use crate::common::{User, UserFactory};
}

pub mod http {
    pub mod handlers {
        pub use crate::{dashboard, passwords, profile, registrations, sessions, verification, welcome};
    }
}

pub mod routes {
    pub use crate::{auth_routes as auth, web_routes as web};
}

pub mod testing {
    use laravel::Application;

    pub fn create() -> Application {
        crate::common::configure(concat!(env!("CARGO_MANIFEST_DIR"), "/stubs/html"))
            .with_routing(|routing, _| {
                routing.web(crate::routes::web::routes);
            })
            .create()
    }
}

#[path = "../stubs/rust/html/tests/authentication.rs"]
mod authentication;
#[path = "../stubs/rust/html/tests/email_verification.rs"]
mod email_verification;
#[path = "../stubs/rust/html/tests/password_confirmation.rs"]
mod password_confirmation;
#[path = "../stubs/rust/html/tests/password_reset.rs"]
mod password_reset;
#[path = "../stubs/rust/html/tests/password_update.rs"]
mod password_update;
#[path = "../stubs/rust/html/tests/profile.rs"]
mod profile_tests;
#[path = "../stubs/rust/html/tests/registration.rs"]
mod registration;
#[path = "../stubs/rust/html/tests/welcome.rs"]
mod welcome_tests;
