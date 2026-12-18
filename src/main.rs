mod cli;
mod commands;
mod config;
mod editor;
mod filter;
#[cfg(test)]
#[path = "../tests/common/guard.rs"]
mod guard;
mod repository;
mod terminal;
mod theme;
mod toast;
mod todo;
mod tui;
mod view;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use ratatui::crossterm::style::force_color_output;
use time::{Date, OffsetDateTime};

use cli::Cli;
use theme::Theme;

/// Entry point for the todo CLI application.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let path = todo_path();
    let no_color = config::no_color(std::env::var_os("NO_COLOR"));

    let home = std::env::home_dir();
    let (theme, icons, programs) = match config::read(
        &config::path(std::env::var_os("XDG_CONFIG_HOME"), home.clone()),
        no_color,
        home.as_deref(),
    ) {
        Ok(read) => read,
        Err(message) => {
            if cli.command.is_some() {
                return fail(&message, None);
            }

            return fail(&message, Some(&config::choose(no_color, None)));
        }
    };

    if no_color && theme != Theme::NONE {
        force_color_output(true);
    }

    let Some(command) = cli.command else {
        let (text, todos) = match repository::load(&path) {
            Ok(loaded) => loaded,
            Err(e) => {
                let message = format!("could not read {}: {e}", path.display());
                return fail(&message, Some(&theme));
            }
        };

        return match terminal::run(todos, text, &path, theme, icons, programs) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    };

    commands::run(command, path, theme)
}

/// Prints the error, shows it full screen when a theme is given, and returns the failure exit code.
fn fail(message: &str, screen_theme: Option<&Theme>) -> ExitCode {
    eprintln!("{message}");

    if let Some(theme) = screen_theme {
        let _ = terminal::show_error(message, theme);
    }

    ExitCode::FAILURE
}

/// Returns the current date in the local timezone, or UTC if local time is unavailable.
fn today() -> Date {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc()).date()
}

/// Returns the path to the todo.txt file, either from the TODO_FILE environment variable or defaulting to the home directory's.
fn todo_path() -> PathBuf {
    if let Some(path) = std::env::var_os("TODO_FILE") {
        return PathBuf::from(path);
    }

    std::env::home_dir().unwrap_or_default().join("todo.txt")
}
