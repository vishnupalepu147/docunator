mod app;
mod error;
mod file_manager;
mod markdown;
mod scanner;
mod search;
mod tree_builder;
mod ui;
mod ui_callbacks;

use anyhow::Result;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

slint::include_modules!();

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .init();

    tracing::info!("Starting Docunator v{}", env!("CARGO_PKG_VERSION"));

    // Create and run the application
    let app = app::App::new()?;
    app.run()?;

    Ok(())
}
