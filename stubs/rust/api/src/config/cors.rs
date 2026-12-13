use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

/// Lets the frontend at `FRONTEND_URL` call every path with its session cookie.
#[config::section]
fn cors(env: &Env) -> Cors {
    let frontend = env
        .get::<String>("FRONTEND_URL")
        .unwrap_or_else(|| "http://localhost:3000".to_owned());

    Cors {
        paths: vec!["*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only([frontend.trim_end_matches('/').to_owned()]),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: true,
    }
}
