//! An interactive terminal for the GPIO simulator.
//!
//! On a real terminal it shows a full-screen dashboard. When input or output
//! is piped it falls back to a plain line-by-line prompt.

mod app;
mod command;
mod controls;
mod dashboard;
mod format;
mod input;
mod view;

use std::io::IsTerminal;

/// Starts the dashboard on a real terminal, otherwise the plain prompt.
pub async fn run() -> std::io::Result<()> {
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        dashboard::run().await
    } else {
        app::run_plain().await
    }
}
