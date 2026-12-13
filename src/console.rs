//! The `breeze:install` command.

use laravel::console::{Choice, Console, clap};

use crate::install::{self, Logger, Options, Stack};

/// Install the Breeze handlers, routes, pages, and tests.
#[derive(clap::Parser)]
#[command(name = "breeze:install")]
pub struct Install {
    /// The stack to install: react, vue, html, or api.
    stack: Option<String>,

    /// Install dark mode support.
    #[arg(long)]
    dark: bool,

    /// Don't run npm install and npm run build.
    #[arg(long)]
    skip_npm: bool,
}

#[laravel::console::command]
impl Install {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let mut dark = self.dark;
        let stack = match self.stack {
            Some(stack) => stack.parse::<Stack>()?,
            None => {
                let stack = console
                    .choice(
                        "Which Breeze stack would you like to install?",
                        [
                            Choice::new(Stack::React, "React with Inertia"),
                            Choice::new(Stack::Vue, "Vue with Inertia"),
                            Choice::new(Stack::Html, "Server-rendered HTML with Alpine"),
                            Choice::new(Stack::Api, "API only"),
                        ],
                    )
                    .default(Stack::React)
                    .await?;
                if stack != Stack::Api && !dark {
                    dark = console
                        .confirm("Would you like dark mode support?")
                        .default(false)
                        .await?;
                }
                stack
            }
        };

        let options = Options {
            stack,
            dark,
            dir: laravel::config().app.base_path.clone(),
            skip_npm: self.skip_npm,
            version: None,
        };
        install::install(&options, &mut ConsoleLogger(console))?;

        console.success("Breeze scaffolding installed successfully.");
        console.note("Next steps", install::next_steps(stack));

        Ok(())
    }
}

struct ConsoleLogger<'a>(&'a mut Console);

impl Logger for ConsoleLogger<'_> {
    fn step(&mut self, message: &str) {
        self.0.step(message);
    }

    fn warn(&mut self, message: &str) {
        self.0.warn(message);
    }

    fn info(&mut self, message: &str) {
        self.0.info(message);
    }
}
