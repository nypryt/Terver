//! Terver - Terminal-based Minecraft Server Hosting Manager
//! A cool, feature-rich TUI for managing Minecraft servers

mod ui;
mod core;
mod config;
mod server;
mod mods;
mod theme;
mod widgets;
mod utils;
mod api;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::Terminal;
use std::io;
use tracing_subscriber::{fmt, EnvFilter};

use crate::core::app::App;
use crate::ui::run_app;

#[derive(Parser, Debug)]
#[command(name = "terver", version, about = "Terminal-based Minecraft Server Hosting Manager")]
struct Args {
    /// Run in headless mode (no TUI)
    #[arg(short, long)]
    headless: bool,

    /// Config file path
    #[arg(short, long)]
    config: Option<String>,

    /// Server to start directly
    #[arg(short, long)]
    server: Option<String>,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    let filter = if args.debug {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };
    fmt().with_env_filter(filter).init();

    // Load configuration
    let config_path = args.config.unwrap_or_else(|| {
        dirs::config_dir()
            .map(|p| p.join("terver").join("config.toml"))
            .unwrap_or_else(|| std::path::PathBuf::from("config.toml"))
            .to_string_lossy()
            .to_string()
    });

    let config = config::Config::load(&config_path).await?;

    // Initialize app
    let mut app = App::new(config).await?;

    if args.headless {
        if let Some(server_name) = args.server {
            app.start_server_headless(&server_name).await?;
        }
    } else {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = ratatui::backend::CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Run the app
        let result = run_app(&mut terminal, &mut app).await;

        // Restore terminal
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

        result?;
    }

    Ok(())
}