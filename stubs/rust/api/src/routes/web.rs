use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/", async || Json(json!({ "Laravel": laravel::VERSION })));

    // The frontend reads the logged-in user here. It's in the web group, rather than
    // src/routes/api.rs, so the session cookie authenticates it.
    route.get("/api/user", users::me).middleware(Authenticate);

    crate::routes::auth::routes(route);

    route.fallback(async || laravel::abort(404));
}
