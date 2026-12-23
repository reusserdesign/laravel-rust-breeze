//! Scaffolds each stack into a copy of `testdata/app`, the files of a new Laravel for Rust
//! application that the installer reads or changes, and checks what it published and patched.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::testing::prelude::*;
use laravel_breeze::install::{self, Discard, Options, Stack};

/// Copies `testdata/app` into a new temporary directory, naming `Cargo.toml.txt` `Cargo.toml`.
fn fixture() -> Fixture {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "breeze-install-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    copy(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/app")), &dir);

    Fixture(dir)
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace("Cargo.toml.txt", "Cargo.toml");
        if path.is_dir() {
            copy(&path, &to.join(name));
        } else {
            std::fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

struct Fixture(PathBuf);

impl Fixture {
    fn install(&self, stack: Stack, dark: bool) {
        let mut options = Options::new(stack, &self.0);
        options.dark = dark;
        options.skip_npm = true;
        install::install(&options, &mut Discard).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.0.join(rel)).unwrap_or_else(|error| panic!("{rel}: {error}"))
    }

    fn exists(&self, rel: &str) -> bool {
        self.0.join(rel).exists()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn assert_contains(haystack: &str, needle: &str, what: &str) {
    assert!(
        haystack.contains(needle),
        "{what} doesn't contain {needle:?}:\n{haystack}"
    );
}

#[test]
fn installing_react_publishes_the_stack_and_patches_the_application() {
    let app = fixture();
    app.install(Stack::React, false);

    let sessions = app.read("src/http/handlers/sessions.rs");
    assert_contains(&sessions, "inertia::render(\"auth/Login\"", "sessions.rs");
    assert_contains(
        &sessions,
        "format!(\"login:user:{}|{network}\", user.id)",
        "sessions.rs",
    );
    for rel in [
        "src/http/handlers/dashboard.rs",
        "src/http/handlers/passwords.rs",
        "src/http/handlers/profile.rs",
        "src/http/handlers/registrations.rs",
        "src/http/handlers/verification.rs",
        "src/routes/auth.rs",
        "tests/authentication.rs",
        "tests/profile.rs",
        "resources/js/pages/auth/Login.tsx",
        "resources/js/layouts/AuthenticatedLayout.tsx",
    ] {
        assert!(app.exists(rel), "{rel} wasn't published");
    }
    assert_contains(&app.read("src/routes/web.rs"), "profile::edit", "web.rs");
    assert_contains(
        &app.read("resources/views/app.html"),
        "vite_react_refresh()",
        "app.html",
    );

    assert_eq!(
        app.read("src/http/handlers/mod.rs"),
        "pub mod dashboard;\npub mod passwords;\npub mod profile;\npub mod registrations;\npub mod sessions;\npub mod verification;\npub mod welcome;\n"
    );
    assert_eq!(
        app.read("src/routes/mod.rs"),
        "pub mod api;\npub mod auth;\npub mod channels;\npub mod web;\n"
    );

    let user = app.read("src/models/user.rs");
    assert_contains(
        &user,
        "use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};",
        "user.rs",
    );
    assert_contains(&user, "use laravel::mail::Address;", "user.rs");
    assert_contains(&user, "#[derive(Authenticatable, MustVerifyEmail)]", "user.rs");
    assert_contains(&user, "impl From<&User> for Address {", "user.rs");

    let bootstrap = app.read("src/app.rs");
    assert_contains(
        &bootstrap,
        "    Application::configure()\n        .with_providers(|providers| {\n            providers.add(laravel_breeze::Breeze);\n        })\n",
        "app.rs",
    );

    let middleware = app.read("src/http/middleware/handle_inertia_requests.rs");
    assert_contains(
        &middleware,
        "auth => json!({ \"user\": request.user::<User>().await? }),",
        "handle_inertia_requests.rs",
    );
    assert_contains(&middleware, "use serde_json::json;", "handle_inertia_requests.rs");
    assert_contains(&middleware, "use crate::models::User;", "handle_inertia_requests.rs");

    let version = env!("CARGO_PKG_VERSION").rsplitn(2, '.').nth(1).unwrap().to_owned();
    assert_contains(
        &app.read("Cargo.toml"),
        &format!("laravel-rust-breeze = \"{version}\"\n"),
        "Cargo.toml",
    );

    let package: serde_json::Value = serde_json::from_str(&app.read("package.json")).unwrap();
    assert_eq!(package["dependencies"]["@headlessui/react"], "^2.2.10");
    assert_eq!(package["devDependencies"]["@tailwindcss/forms"], "^0.5.11");

    let login = app.read("resources/js/pages/auth/Login.tsx");
    assert!(!login.contains("dark:"), "the dark: classes weren't removed");
}

#[test]
fn installing_twice_changes_nothing_more() {
    let app = fixture();
    app.install(Stack::React, false);
    let files = [
        "Cargo.toml",
        "src/app.rs",
        "src/models/user.rs",
        "src/http/handlers/mod.rs",
        "src/http/middleware/handle_inertia_requests.rs",
        "package.json",
    ];
    let first: Vec<String> = files.iter().map(|rel| app.read(rel)).collect();

    app.install(Stack::React, false);

    for (rel, before) in files.iter().zip(first) {
        assert_eq!(app.read(rel), before, "{rel} changed");
    }
}

#[test]
fn dark_mode_keeps_the_dark_classes() {
    let app = fixture();
    app.install(Stack::React, true);

    assert_contains(&app.read("resources/js/pages/auth/Login.tsx"), "dark:", "Login.tsx");
}

#[test]
fn a_missing_file_is_skipped() {
    let app = fixture();
    std::fs::remove_file(app.0.join("src/http/middleware/handle_inertia_requests.rs")).unwrap();

    app.install(Stack::React, false);

    assert!(app.exists("src/http/handlers/sessions.rs"));
}

#[test]
fn a_directory_without_cargo_toml_is_refused() {
    let dir = std::env::temp_dir().join(format!("breeze-empty-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let error = install::install(&Options::new(Stack::React, &dir), &mut Discard).unwrap_err();

    assert!(error.to_string().contains("has no Cargo.toml"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[laravel::test]
async fn the_install_command_runs_through_the_application() {
    let app = fixture();
    let application = Application::configure()
        .for_testing(&app.0)
        .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
        .with_providers(|providers| {
            providers.add(laravel_breeze::Breeze);
        })
        .create();

    application
        .command("breeze:install react --skip-npm")
        .await
        .assert_successful()
        .assert_error_output_contains("Breeze scaffolding installed successfully.");

    assert!(app.exists("src/http/handlers/sessions.rs"));
}

#[test]
fn installing_vue_replaces_the_react_entry_point_and_pages() {
    let app = fixture();
    app.install(Stack::Vue, false);

    assert!(app.exists("resources/js/app.ts"));
    assert!(app.exists("resources/js/pages/Error.vue"));
    for rel in [
        "resources/js/app.tsx",
        "resources/js/pages/Welcome.tsx",
        "resources/js/pages/Error.tsx",
        "resources/js/welcome",
    ] {
        assert!(!app.exists(rel), "{rel} wasn't removed");
    }

    let vite = app.read("vite.config.ts");
    assert_contains(&vite, "import vue from '@vitejs/plugin-vue';", "vite.config.ts");
    assert_contains(&vite, "input: 'resources/js/app.ts'", "vite.config.ts");
    assert!(!vite.contains("react"), "vite.config.ts still uses React:\n{vite}");

    let package = app.read("package.json");
    assert_contains(&package, "\"vue\": \"^3.5.47\"", "package.json");
    assert!(!package.contains("\"react\""), "package.json still has React");
}

#[test]
fn installing_html_publishes_views_and_the_minijinja_feature() {
    let app = fixture();
    app.install(Stack::Html, false);

    assert_contains(
        &app.read("src/http/handlers/sessions.rs"),
        "view(\"auth.login\"",
        "sessions.rs",
    );
    assert_contains(
        &app.read("resources/views/layouts/navigation.html"),
        "route_is(",
        "navigation.html",
    );
    assert!(app.exists("resources/js/breeze.ts"));
    assert!(app.exists("tests/welcome.rs"));

    assert_contains(
        &app.read("vite.config.ts"),
        "input: ['resources/js/app.tsx', 'resources/css/app.css', 'resources/js/breeze.ts'],",
        "vite.config.ts",
    );
    assert_contains(&app.read("Cargo.toml"), "features = [\"minijinja\"]", "Cargo.toml");
    assert_contains(&app.read("package.json"), "\"alpinejs\": \"^3.17.6\"", "package.json");
    assert!(
        !app.read("src/http/middleware/handle_inertia_requests.rs")
            .contains("auth =>"),
        "the html stack doesn't share the user with Inertia pages"
    );
}

#[test]
fn installing_api_publishes_json_handlers_and_the_frontend_url() {
    let app = fixture();
    app.install(Stack::Api, false);

    assert!(app.exists("src/http/handlers/users.rs"));
    assert!(!app.exists("resources/js/pages/auth/Login.tsx"));
    assert_contains(&app.read("src/config/cors.rs"), "credentials: true", "cors.rs");
    assert_contains(
        &app.read(".env.example"),
        "\nFRONTEND_URL=http://localhost:3000\n",
        ".env.example",
    );
    assert_contains(&app.read("src/http/handlers/mod.rs"), "pub mod users;", "mod.rs");
    assert!(!app.read("package.json").contains("headlessui"));
}

#[test]
fn the_breeze_binary_installs_a_stack() {
    let app = fixture();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_breeze"))
        .args(["install", "api", "--skip-npm", "--dir"])
        .arg(&app.0)
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_contains(
        &String::from_utf8_lossy(&output.stdout),
        "Breeze scaffolding installed successfully.",
        "the output",
    );
    assert!(app.exists("src/http/handlers/users.rs"));

    let usage = std::process::Command::new(env!("CARGO_BIN_EXE_breeze"))
        .output()
        .unwrap();
    assert!(!usage.status.success());
    assert_contains(
        &String::from_utf8_lossy(&usage.stderr),
        "usage: breeze install",
        "the usage",
    );
}
