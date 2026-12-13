//! The `breeze` command line tool, which installs Laravel Breeze into a Laravel for Rust
//! application without registering the crate first:
//!
//! ```shell
//! cargo install laravel-rust-breeze
//! breeze install react
//! ```
//!
//! It does the same as running `breeze:install` in an application that already registered the
//! provider.

use std::path::PathBuf;
use std::process::ExitCode;

use laravel_breeze::install::{self, Logger, Options, Stack};

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("breeze: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut args = args.into_iter();
    if args.next().as_deref() != Some("install") {
        return Err(usage());
    }

    let mut options = Options::new(Stack::React, PathBuf::from("."));
    let mut stack = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dark" => options.dark = true,
            "--skip-npm" => options.skip_npm = true,
            "--dir" => options.dir = args.next().ok_or_else(usage)?.into(),
            _ if arg.starts_with("--dir=") => options.dir = arg["--dir=".len()..].into(),
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}\n{}", usage())),
            _ if stack.is_none() => stack = Some(arg.parse::<Stack>().map_err(|error| error.to_string())?),
            _ => return Err(usage()),
        }
    }
    options.stack = stack.ok_or_else(usage)?;

    install::install(&options, &mut Terminal).map_err(|error| error.to_string())?;

    println!(
        "\n  Breeze scaffolding installed successfully.\n\n  Next steps:\n{}",
        install::next_steps(options.stack)
    );

    Ok(())
}

fn usage() -> String {
    let stacks: Vec<&str> = Stack::ALL.iter().map(|stack| stack.name()).collect();

    format!(
        "usage: breeze install [--dark] [--skip-npm] [--dir path] <{}>",
        stacks.join("|")
    )
}

struct Terminal;

impl Logger for Terminal {
    fn step(&mut self, message: &str) {
        println!("  ◇ {message}");
    }

    fn warn(&mut self, message: &str) {
        println!("  ▲ {message}");
    }

    fn info(&mut self, message: &str) {
        println!("  ● {message}");
    }
}
