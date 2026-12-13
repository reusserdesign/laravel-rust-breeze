//! The installer, which scaffolds a Breeze stack into a Laravel for Rust application.
//!
//! [`install`] is what `breeze:install` and the `breeze` command line tool run. It writes files and
//! edits the application's own, and doesn't need a running application.

mod package_json;
mod patch;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

/// The stub files, as `(path in stubs/, contents)`.
const STUBS: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/stubs.rs"));

/// The crate's name in an application's `Cargo.toml`.
pub const CRATE_NAME: &str = "laravel-rust-breeze";

/// A stack `breeze:install` offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stack {
    /// Inertia pages written in React and TypeScript.
    React,
    /// Inertia pages written in Vue and TypeScript.
    Vue,
    /// Server-rendered `MiniJinja` views with Alpine.js, the counterpart of Breeze's Blade stack.
    Html,
    /// JSON endpoints for a separate frontend, such as a Next.js or Nuxt application.
    Api,
}

impl Stack {
    /// Every stack, in the order the installer offers them.
    pub const ALL: [Self; 4] = [Self::React, Self::Vue, Self::Html, Self::Api];

    /// The stack's name, as the installer takes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::React => "react",
            Self::Vue => "vue",
            Self::Html => "html",
            Self::Api => "api",
        }
    }

    const fn is_inertia(self) -> bool {
        matches!(self, Self::React | Self::Vue)
    }
}

impl fmt::Display for Stack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Stack {
    type Err = io::Error;

    /// Parses a stack's name. `blade` is accepted as an alias of `html`.
    fn from_str(name: &str) -> io::Result<Self> {
        match name {
            "react" => Ok(Self::React),
            "vue" => Ok(Self::Vue),
            "html" | "blade" => Ok(Self::Html),
            "api" => Ok(Self::Api),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid stack `{name}`: choose react, vue, html, or api"),
            )),
        }
    }
}

/// What to install, and where.
#[derive(Debug, Clone)]
pub struct Options {
    /// The stack to install.
    pub stack: Stack,
    /// Keep Tailwind's `dark:` classes in the scaffolded pages.
    pub dark: bool,
    /// The application's root directory, the one with `Cargo.toml`.
    pub dir: PathBuf,
    /// Skip `npm install` and `npm run build`.
    pub skip_npm: bool,
    /// The version requirement of this crate that the application's `Cargo.toml` gets when it
    /// doesn't list the crate yet. `None` means this crate's own minor version, such as `0.3`.
    pub version: Option<String>,
}

impl Options {
    /// Options to install `stack` into the application in `dir`.
    pub fn new(stack: Stack, dir: impl Into<PathBuf>) -> Self {
        Self {
            stack,
            dark: false,
            dir: dir.into(),
            skip_npm: false,
            version: None,
        }
    }
}

/// Receives the installer's progress.
pub trait Logger {
    /// A step that finished.
    fn step(&mut self, message: &str);
    /// Something the user should fix by hand.
    fn warn(&mut self, message: &str);
    /// A command that is about to run.
    fn info(&mut self, message: &str);
}

/// A [`Logger`] that discards every message.
#[derive(Debug, Default)]
pub struct Discard;

impl Logger for Discard {
    fn step(&mut self, _: &str) {}
    fn warn(&mut self, _: &str) {}
    fn info(&mut self, _: &str) {}
}

/// Scaffolds a Breeze stack into the application in `options.dir`.
///
/// # Errors
///
/// Returns an error when the directory isn't a Laravel for Rust application, or when a file can't
/// be read, written, or updated.
pub fn install(options: &Options, log: &mut dyn Logger) -> io::Result<()> {
    if !options.dir.join("Cargo.toml").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "{} has no Cargo.toml: run the installer from your application's root directory",
                options.dir.display()
            ),
        ));
    }

    Installer { options, log }.run()
}

/// The commands to run once the installer finishes.
#[must_use]
pub fn next_steps(stack: Stack) -> String {
    let last = if stack == Stack::Api {
        "Set FRONTEND_URL in .env to your frontend's URL"
    } else {
        "npm run dev"
    };

    format!("  laravel migrate\n  {last}")
}

struct Installer<'a> {
    options: &'a Options,
    log: &'a mut dyn Logger,
}

impl Installer<'_> {
    fn run(&mut self) -> io::Result<()> {
        let stack = self.options.stack;
        let backend = match stack {
            Stack::React | Stack::Vue => "rust/inertia",
            Stack::Html => "rust/html",
            Stack::Api => "rust/api",
        };

        self.publish(backend, false)?;
        if stack != Stack::Api {
            self.publish("common", true)?;
            self.publish(stack.name(), true)?;
        }
        self.log.step("Published handlers, routes, and tests");

        if stack == Stack::Vue {
            self.remove_react_files();
        }

        let handlers = modules(backend, "src/http/handlers/");
        let handlers: Vec<&str> = handlers.iter().map(String::as_str).collect();
        self.patch("src/http/handlers/mod.rs", |src| Ok(patch::add_modules(src, &handlers)))?;
        self.patch("src/routes/mod.rs", |src| Ok(patch::add_modules(src, &["auth"])))?;
        self.patch("src/models/user.rs", patch::user_model)?;
        self.patch("src/app.rs", patch::register_provider)?;
        if stack.is_inertia() {
            self.patch("src/http/middleware/handle_inertia_requests.rs", patch::share_user)?;
        }
        let requirement = self.requirement();
        self.patch("Cargo.toml", |src| {
            Ok(patch::add_dependency(src, &requirement, stack == Stack::Html))
        })?;
        self.log.step("Updated Cargo.toml, src/app.rs, and src/models/user.rs");

        if stack == Stack::Api {
            self.add_env("FRONTEND_URL", "http://localhost:3000");
        } else {
            self.patch("package.json", |src| package_json::update(src, stack))?;
            self.patch("vite.config.ts", |src| patch::vite_config(src, stack))?;
            self.log.step("Updated package.json and vite.config.ts");

            if !self.options.skip_npm {
                self.npm();
            }
        }

        Ok(())
    }

    /// Writes the stubs under `stubs/{tree}`, removing the `dark:` classes of frontend files
    /// unless the user asked for dark mode.
    fn publish(&self, tree: &str, frontend: bool) -> io::Result<()> {
        let prefix = format!("{tree}/");
        for (name, contents) in STUBS {
            let Some(rel) = name.strip_prefix(&prefix) else {
                continue;
            };
            let mut contents = contents.to_vec();
            if frontend && !self.options.dark {
                contents = strip_dark_classes(&String::from_utf8_lossy(&contents)).into_bytes();
            }
            self.write(rel, &contents)?;
        }

        Ok(())
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.options.dir.join(rel)
    }

    fn write(&self, rel: &str, contents: &[u8]) -> io::Result<()> {
        let path = self.path(rel);
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory)?;
        }

        std::fs::write(path, contents)
    }

    /// Deletes the React files of a new application, which the Vue stack replaces.
    fn remove_react_files(&self) {
        for rel in [
            "resources/js/app.tsx",
            "resources/js/pages/Welcome.tsx",
            "resources/js/pages/Error.tsx",
        ] {
            let _ = std::fs::remove_file(self.path(rel));
        }
        let _ = std::fs::remove_dir_all(self.path("resources/js/welcome"));
    }

    /// Rewrites a file of the application with `change`. A missing file is skipped with a
    /// warning, so a customized application still installs.
    fn patch(&mut self, rel: &str, change: impl FnOnce(&str) -> io::Result<String>) -> io::Result<()> {
        let path = self.path(rel);
        let src = match std::fs::read_to_string(&path) {
            Ok(src) => src,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.log.warn(&format!("{rel} is missing, so it wasn't updated"));
                return Ok(());
            }
            Err(error) => return Err(error),
        };

        match change(&src) {
            Ok(out) if out == src => Ok(()),
            Ok(out) => std::fs::write(path, out),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                self.log.warn(&format!("{rel} wasn't updated: {error}"));
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    fn requirement(&self) -> String {
        self.options.version.clone().unwrap_or_else(|| {
            let version = env!("CARGO_PKG_VERSION");
            let mut parts = version.split('.');
            match (parts.next(), parts.next()) {
                (Some(major), Some(minor)) => format!("{major}.{minor}"),
                _ => version.to_owned(),
            }
        })
    }

    /// Adds a variable to `.env` and `.env.example` unless they set it.
    fn add_env(&self, name: &str, value: &str) {
        for rel in [".env", ".env.example"] {
            let path = self.path(rel);
            let Ok(mut src) = std::fs::read_to_string(&path) else {
                continue;
            };
            if src.lines().any(|line| line.starts_with(&format!("{name}="))) {
                continue;
            }
            if !src.is_empty() && !src.ends_with('\n') {
                src.push('\n');
            }
            src.push_str(&format!("\n{name}={value}\n"));
            let _ = std::fs::write(path, src);
        }
    }

    fn npm(&mut self) {
        if Command::new("npm").arg("--version").output().is_err() {
            self.log
                .warn("npm isn't installed: run npm install && npm run build yourself");
            return;
        }

        let mut commands: Vec<&[&str]> = vec![&["npm", "install"], &["npm", "run", "build"]];
        if !self.options.dark {
            // Removing the dark: classes shortens lines, so reformat the pages with the
            // application's formatter before building.
            commands.insert(1, &["npx", "--no-install", "vp", "fmt", "resources/js"]);
        }

        for args in commands {
            self.log.info(&format!("Running {}", args.join(" ")));
            let output = Command::new(args[0])
                .args(&args[1..])
                .current_dir(&self.options.dir)
                .output();
            let failed = match output {
                Ok(output) if output.status.success() => None,
                Ok(output) => Some(format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                )),
                Err(error) => Some(error.to_string()),
            };
            if let Some(output) = failed {
                self.log
                    .warn(&format!("{} failed:\n{}", args.join(" "), last_lines(&output, 20)));
                if args[0] == "npm" {
                    return;
                }
            }
        }
    }
}

/// The modules a stub tree publishes in `directory`, such as `sessions` for
/// `src/http/handlers/sessions.rs`.
fn modules(tree: &str, directory: &str) -> Vec<String> {
    let prefix = format!("{tree}/{directory}");
    STUBS
        .iter()
        .filter_map(|(name, _)| name.strip_prefix(&prefix))
        .filter_map(|rel| rel.strip_suffix(".rs"))
        .filter(|module| !module.contains('/') && *module != "mod")
        .map(str::to_owned)
        .collect()
}

/// Removes Tailwind's `dark:` classes, each with the whitespace before it.
fn strip_dark_classes(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(at) = rest.find("dark:") {
        let (before, after) = rest.split_at(at);
        match before.chars().next_back() {
            Some(space) if space.is_whitespace() => {
                out.push_str(&before[..before.len() - space.len_utf8()]);
                let end = after
                    .find(|c: char| c.is_whitespace() || "\"'`{}<>".contains(c))
                    .unwrap_or(after.len());
                rest = &after[end..];
            }
            _ => {
                out.push_str(before);
                out.push_str("dark:");
                rest = &after["dark:".len()..];
            }
        }
    }
    out.push_str(rest);

    out
}

fn last_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.trim_end().lines().collect();

    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// An error for a file the installer can't update, which it reports as a warning.
fn unpatchable(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// Whether `path` is a directory with a Laravel for Rust application in it.
#[must_use]
pub fn is_application(path: &Path) -> bool {
    std::fs::read_to_string(path.join("Cargo.toml")).is_ok_and(|manifest| manifest.contains("laravel-rust"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_classes_are_removed_with_the_space_before_them() {
        assert_eq!(
            strip_dark_classes(r#"<div class="bg-white dark:bg-gray-800 shadow">"#),
            r#"<div class="bg-white shadow">"#
        );
        assert_eq!(
            strip_dark_classes("'text-gray-500 dark:text-gray-400'"),
            "'text-gray-500'"
        );
        assert_eq!(strip_dark_classes("keep dark:"), "keep");
        assert_eq!(strip_dark_classes("nodark:here"), "nodark:here");
    }

    #[test]
    fn stacks_parse_their_names_and_the_blade_alias() {
        for stack in Stack::ALL {
            assert_eq!(stack.name().parse::<Stack>().unwrap(), stack);
        }
        assert_eq!("blade".parse::<Stack>().unwrap(), Stack::Html);
        assert!("livewire".parse::<Stack>().is_err());
    }
}
