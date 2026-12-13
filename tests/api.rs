//! Compiles the api stack's handlers, routes, and tests against a test application, and runs the
//! published tests.

extern crate self as app;

mod common;

#[path = "../stubs/rust/api/src/http/handlers/passwords.rs"]
pub mod passwords;
#[path = "../stubs/rust/api/src/http/handlers/registrations.rs"]
pub mod registrations;
#[path = "../stubs/rust/api/src/http/handlers/sessions.rs"]
pub mod sessions;
#[path = "../stubs/rust/api/src/http/handlers/users.rs"]
pub mod users;
#[path = "../stubs/rust/api/src/http/handlers/verification.rs"]
pub mod verification;

#[path = "../stubs/rust/api/src/routes/auth.rs"]
pub mod auth_routes;
#[path = "../stubs/rust/api/src/routes/web.rs"]
pub mod web_routes;

pub mod models {
    pub use crate::common::{User, UserFactory};
}

pub mod http {
    pub mod handlers {
        pub use crate::{passwords, registrations, sessions, users, verification};
    }
}

pub mod routes {
    pub use crate::{auth_routes as auth, web_routes as web};
}

pub mod testing {
    use laravel::Application;

    pub fn create() -> Application {
        crate::common::configure(env!("CARGO_MANIFEST_DIR"))
            .with_envs([("FRONTEND_URL", "http://localhost:3000")])
            .with_routing(|routing, _| {
                routing.web(crate::routes::web::routes);
            })
            .create()
    }
}

#[path = "../stubs/rust/api/tests/authentication.rs"]
mod authentication;
#[path = "../stubs/rust/api/tests/email_verification.rs"]
mod email_verification;
#[path = "../stubs/rust/api/tests/password_reset.rs"]
mod password_reset;
#[path = "../stubs/rust/api/tests/registration.rs"]
mod registration;
#[path = "../stubs/rust/api/tests/welcome.rs"]
mod welcome;
