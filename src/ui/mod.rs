//! Main UI runner and event handling

use anyhow::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Row, Table, TableState, Tabs, Wrap},
    Terminal,
};
use std::io;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::core::app::App;
use crate::core::state::{AppState, ActivePanel, UIState};
use crate::core::events::{Event, KeyAction};
use crate::theme::Theme;
use crate::widgets::{parse_hex_color, *};

pub async fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    let mut last_tick = std::time::Instant::now();
    let tick_rate = std::time::Duration::from_millis(100);

    loop {
        // Handle events
        if let Some(event) = app.event_rx().recv().await {
            app.handle_event(event).await?;
        }

        // Render
        terminal.draw(|f| render_ui(f, app))?;

        // Check for quit
        let state_arc = app.state();
        let state = state_arc.read().await;
        if state.ui_state.show_help {
            // Keep running
        }
        drop(state);

        // Tick
        if last_tick.elapsed() >= tick_rate {
            let _ = app.event_tx().send(Event::Tick);
            last_tick = std::time::Instant::now();
        }
    }
}

fn render_ui(f: &mut ratatui::Frame, app: &App) {
    let state_arc = app.state();
    let state = state_arc.blocking_read();
    let theme = state.theme.to_ratatui_colors();
    let area = f.area();

    // Main layout
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Tab bar
            Constraint::Min(0),    // Main content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    // Render tab bar
    render_tab_bar(f, main_layout[0], &state, &theme);

    // Render main content
    render_main_content(f, main_layout[1], app, &state, &theme);

    // Render status bar
    render_status_bar(f, main_layout[2], &state, &theme);

    // Render overlays
    if state.ui_state.show_help {
        render_help_overlay(f, area, &theme);
    }

    if state.ui_state.show_file_browser {
        if let Some(browser) = &state.file_browser {
            render_file_browser_overlay(f, area, browser, &theme);
        }
    }

    if state.ui_state.show_server_creator {
        if let Some(creation) = &state.server_creation {
            render_server_creator_overlay(f, area, creation, &theme);
        }
    }

    if state.ui_state.show_theme_selector {
        render_theme_selector_overlay(f, area, &theme);
    }

    // Render notifications
    render_notifications(f, area, &state, &theme);
}

fn render_tab_bar(f: &mut ratatui::Frame, area: Rect, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let tabs = vec![
        " Servers ",
        " Details ",
        " Console ",
        " Mods ",
        " Plugins ",
        " Worlds ",
        " Backups ",
        " Settings ",
        " Help ",
    ];

    let tab_widget = TabBarWidget::new(
        tabs.iter().map(|s| s.to_string()).collect(),
        state.current_tab,
        theme.clone(),
    );
    f.render_widget(tab_widget, area);
}

fn render_main_content(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    match state.current_tab {
        0 => render_servers_tab(f, area, app, state, theme),
        1 => render_details_tab(f, area, app, state, theme),
        2 => render_console_tab(f, area, app, state, theme),
        3 => render_mods_tab(f, area, app, state, theme),
        4 => render_plugins_tab(f, area, app, state, theme),
        5 => render_worlds_tab(f, area, app, state, theme),
        6 => render_backups_tab(f, area, app, state, theme),
        7 => render_settings_tab(f, area, app, state, theme),
        8 => render_help_tab(f, area, app, state, theme),
        _ => render_servers_tab(f, area, app, state, theme),
    }
}

fn render_servers_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let servers: Vec<&crate::server::Server> = state.servers.values().collect();
    let mut list_state = ratatui::widgets::ListState::default();
    if let Some(selected) = state.selected_server {
        list_state.select(servers.iter().position(|s| s.id == selected));
    }

    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(state.ui_state.sidebar_width),
            Constraint::Min(0),
        ])
        .split(area);

    // Server list
    let server_list = ServerListWidget::new(&servers, list_state.selected(), theme, &mut list_state);
    f.render_widget(server_list, layout[0]);

    // Server details or welcome
    if let Some(server) = state.get_selected_server() {
        let detail = ServerDetailWidget::new(server, theme);
        f.render_widget(detail, layout[1]);
    } else {
        let welcome = Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Welcome to Terver!", Style::default().fg(theme.title).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(theme.text_muted)),
                Span::styled("Ctrl+N", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
                Span::styled(" to create a new server", Style::default().fg(theme.text_muted)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(theme.text_muted)),
                Span::styled("Alt+1-9", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
                Span::styled(" to switch tabs", Style::default().fg(theme.text_muted)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(theme.text_muted)),
                Span::styled("F1", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
                Span::styled(" for help", Style::default().fg(theme.text_muted)),
            ]),
        ])
        .block(Block::default()
            .title(" Welcome ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .alignment(ratatui::layout::Alignment::Center)
        .wrap(Wrap { trim: true });
        f.render_widget(welcome, layout[1]);
    }
}

fn render_details_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    if let Some(server) = state.get_selected_server() {
        let detail = ServerDetailWidget::new(server, theme);
        f.render_widget(detail, area);
    } else {
        let msg = Paragraph::new("No server selected")
            .block(Block::default()
                .title(" Server Details ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(msg, area);
    }
}

fn render_console_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let logs = if let Some(id) = state.selected_server {
        app.log_buffer(id).unwrap_or_default()
    } else {
        Vec::new()
    };

    let console = ConsoleWidget::new(
        &logs,
        theme,
        state.ui_state.show_logs,
        &state.ui_state.log_filter,
        0,
    );
    f.render_widget(console, area);
}

fn render_mods_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    if let Some(server) = state.get_selected_server() {
        if !server.server_type.supports_mods() {
            let msg = Paragraph::new(format!("{} does not support mods", server.server_type.display_name()))
                .block(Block::default()
                    .title(" Mods ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.border))
                    .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
                .alignment(ratatui::layout::Alignment::Center);
            f.render_widget(msg, area);
            return;
        }

        let mods = &state.mod_manager.mods;
        let mut list_state = ratatui::widgets::ListState::default();

        let items: Vec<ListItem> = mods.iter().enumerate().map(|(i, mod_info)| {
            let enabled = state.mod_manager.is_enabled(&mod_info.id);
            let style = if enabled {
                Style::default().fg(theme.text)
            } else {
                Style::default().fg(theme.text_muted)
            };

            let status = if enabled { "✓" } else { "✗" };
            let status_color = if enabled { theme.success } else { theme.text_muted };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{} ", status), Style::default().fg(status_color)),
                Span::styled(&mod_info.name, style.add_modifier(Modifier::BOLD)),
                Span::styled(format!(" v{}", mod_info.version), Style::default().fg(theme.text_muted)),
                Span::styled(format!(" ({})", mod_info.loader as u8), Style::default().fg(theme.text_muted)),
            ]))
        }).collect();

        let list = List::new(items)
            .block(Block::default()
                .title(" Mods ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
            .highlight_style(Style::default().bg(theme.selection).fg(theme.selection_text))
            .highlight_symbol("► ");

        f.render_stateful_widget(list, area, &mut list_state);
    } else {
        let msg = Paragraph::new("No server selected")
            .block(Block::default()
                .title(" Mods ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(msg, area);
    }
}

fn render_plugins_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    if let Some(server) = state.get_selected_server() {
        if !server.server_type.supports_plugins() {
            let msg = Paragraph::new(format!("{} does not support plugins", server.server_type.display_name()))
                .block(Block::default()
                    .title(" Plugins ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.border))
                    .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
                .alignment(ratatui::layout::Alignment::Center);
            f.render_widget(msg, area);
            return;
        }

        let msg = Paragraph::new("Plugin management coming soon...")
            .block(Block::default()
                .title(" Plugins ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(msg, area);
    } else {
        let msg = Paragraph::new("No server selected")
            .block(Block::default()
                .title(" Plugins ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(msg, area);
    }
}

fn render_worlds_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let msg = Paragraph::new("World management coming soon...")
        .block(Block::default()
            .title(" Worlds ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(msg, area);
}

fn render_backups_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let msg = Paragraph::new("Backup management coming soon...")
        .block(Block::default()
            .title(" Backups ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(msg, area);
}

fn render_settings_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let config = &state.config;
    
    let items: Vec<(&str, String)> = vec![
        ("Theme", config.theme.clone()),
        ("Servers Directory", config.servers_directory.display().to_string()),
        ("Max Log Lines", config.max_log_lines.to_string()),
        ("Log Timestamps", config.log_timestamps.to_string()),
        ("Show Line Numbers", config.show_line_numbers.to_string()),
        ("Sidebar Width", config.sidebar_default_width.to_string()),
        ("Split Ratio", format!("{:.1}", config.split_default_ratio)),
        ("Auto Check Updates", config.auto_check_updates.to_string()),
        ("Backup Enabled", config.backup.enabled.to_string()),
        ("Backup Interval (hours)", config.backup.interval_hours.to_string()),
        ("Max Backups", config.backup.max_backups.to_string()),
        ("Backup Compression", config.backup.compression.to_string()),
    ];

    let rows: Vec<Row> = items.iter().map(|(key, value)| {
        let cells: Vec<ratatui::widgets::Cell> = vec![
            Span::styled(*key, Style::default().fg(theme.text_muted)).into(),
            Span::styled(value.as_str(), Style::default().fg(theme.text)).into(),
        ];
        Row::new(cells)
    }).collect();

    let widths = [Constraint::Percentage(40), Constraint::Percentage(60)];
    let table = Table::new(rows, widths)
        .block(Block::default()
            .title(" Settings ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .style(Style::default().fg(theme.text))
        .highlight_style(Style::default().bg(theme.selection).fg(theme.selection_text));

    f.render_widget(table, area);
}

fn render_help_tab(f: &mut ratatui::Frame, area: Rect, app: &App, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let help_text = vec![
        Line::from(vec![
            Span::styled("Terver - Keyboard Shortcuts", Style::default().fg(theme.title).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Navigation:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Tab / Shift+Tab", Style::default().fg(theme.accent)),
            Span::styled(" - Next/Previous panel", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Left/Right", Style::default().fg(theme.accent)),
            Span::styled(" - Previous/Next panel", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Alt+1-9", Style::default().fg(theme.accent)),
            Span::styled(" - Switch to tab 1-9", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Up/Down", Style::default().fg(theme.accent)),
            Span::styled(" - Previous/Next server", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Server Control:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+S", Style::default().fg(theme.accent)),
            Span::styled(" - Start server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+X", Style::default().fg(theme.accent)),
            Span::styled(" - Stop server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+R", Style::default().fg(theme.accent)),
            Span::styled(" - Restart server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+K", Style::default().fg(theme.accent)),
            Span::styled(" - Kill server", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Server Management:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+N", Style::default().fg(theme.accent)),
            Span::styled(" - Create new server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+D", Style::default().fg(theme.accent)),
            Span::styled(" - Delete server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+E", Style::default().fg(theme.accent)),
            Span::styled(" - Edit server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Shift+D", Style::default().fg(theme.accent)),
            Span::styled(" - Duplicate server", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+O", Style::default().fg(theme.accent)),
            Span::styled(" - Open server directory", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+L", Style::default().fg(theme.accent)),
            Span::styled(" - Open server logs", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+B", Style::default().fg(theme.accent)),
            Span::styled(" - Backup server", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Mods & Plugins:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+M", Style::default().fg(theme.accent)),
            Span::styled(" - Install mod", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+U", Style::default().fg(theme.accent)),
            Span::styled(" - Update mods", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Shift+M", Style::default().fg(theme.accent)),
            Span::styled(" - Remove mod", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Configuration:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+,", Style::default().fg(theme.accent)),
            Span::styled(" - Edit config", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Shift+S", Style::default().fg(theme.accent)),
            Span::styled(" - Save config", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Themes & UI:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+T", Style::default().fg(theme.accent)),
            Span::styled(" - Next theme", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Shift+T", Style::default().fg(theme.accent)),
            Span::styled(" - Previous theme", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+F", Style::default().fg(theme.accent)),
            Span::styled(" - Open file browser", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+/", Style::default().fg(theme.accent)),
            Span::styled(" - Log filter", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Shift+C", Style::default().fg(theme.accent)),
            Span::styled(" - Clear logs", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  F5", Style::default().fg(theme.accent)),
            Span::styled(" - Refresh", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  /", Style::default().fg(theme.accent)),
            Span::styled(" - Search", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+P", Style::default().fg(theme.accent)),
            Span::styled(" - Command palette", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("File Browser:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  ↑/↓", Style::default().fg(theme.accent)),
            Span::styled(" - Navigate", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Enter", Style::default().fg(theme.accent)),
            Span::styled(" - Enter directory / Select file", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Backspace", Style::default().fg(theme.accent)),
            Span::styled(" - Go to parent directory", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Space", Style::default().fg(theme.accent)),
            Span::styled(" - Select file", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Esc", Style::default().fg(theme.accent)),
            Span::styled(" - Close file browser", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("General:", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  F1 / Ctrl+H", Style::default().fg(theme.accent)),
            Span::styled(" - Toggle help", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+Q", Style::default().fg(theme.accent)),
            Span::styled(" - Quit", Style::default().fg(theme.text)),
        ]),
    ];

    let paragraph = Paragraph::new(help_text)
        .block(Block::default()
            .title(" Help ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .wrap(Wrap { trim: true })
        .scroll((0, 0));

    f.render_widget(paragraph, area);
}

fn render_status_bar(f: &mut ratatui::Frame, area: Rect, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    let running_count = state.servers.values().filter(|s| s.status == crate::server::ServerStatus::Running).count();
    let selected_name = state.get_selected_server().map(|s| s.name.clone());

    let status_bar = StatusBarWidget::new(
        state.servers.len(),
        running_count,
        selected_name,
        theme.clone(),
    );
    f.render_widget(status_bar, area);
}

fn render_help_overlay(f: &mut ratatui::Frame, area: Rect, theme: &crate::theme::ThemeColorsRatatui) {
    let overlay_area = centered_rect(80, 80, area);
    f.render_widget(ratatui::widgets::Clear, overlay_area);
    
    let help_text = vec![
        Line::from(vec![
            Span::styled("Terver Help (Press F1 or Esc to close)", Style::default().fg(theme.title).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("See the Help tab (Alt+9) for complete keyboard shortcuts."),
    ];

    let paragraph = Paragraph::new(help_text)
        .block(Block::default()
            .title(" Help ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border_focused))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, overlay_area);
}

fn render_file_browser_overlay(f: &mut ratatui::Frame, area: Rect, browser: &crate::core::state::FileBrowserState, theme: &crate::theme::ThemeColorsRatatui) {
    let overlay_area = centered_rect(80, 80, area);
    f.render_widget(ratatui::widgets::Clear, overlay_area);

    let file_browser = FileBrowserWidget::new(
        &browser.entries,
        browser.selected_index,
        &browser.current_path,
        theme,
    );
    f.render_widget(file_browser, overlay_area);
}

fn render_server_creator_overlay(f: &mut ratatui::Frame, area: Rect, creation: &crate::core::state::ServerCreationState, theme: &crate::theme::ThemeColorsRatatui) {
    let overlay_area = centered_rect(80, 80, area);
    f.render_widget(ratatui::widgets::Clear, overlay_area);

    let steps = ["Name", "Type", "Version", "Directory", "Icon", "Config", "Confirm"];
    let current_step = creation.step as usize;

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Create New Server", Style::default().fg(theme.title).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
    ];

    for (i, step) in steps.iter().enumerate() {
        let style = if i == current_step {
            Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)
        } else if i < current_step {
            Style::default().fg(theme.success)
        } else {
            Style::default().fg(theme.text_muted)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("  {} {}", if i == current_step { "►" } else { " " }, step), style),
        ]));
    }

    lines.push(Line::from(""));

    match creation.step {
        crate::core::state::CreationStep::Name => {
            lines.push(Line::from(vec![
                Span::styled("Server Name: ", Style::default().fg(theme.text_muted)),
                Span::styled(&creation.name, Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
                Span::styled("█", Style::default().fg(theme.primary)),
            ]));
        }
        crate::core::state::CreationStep::Type => {
            lines.push(Line::from(vec![
                Span::styled("Server Type: ", Style::default().fg(theme.text_muted)),
                Span::styled(creation.server_type.display_name(), Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
            ]));
        }
        crate::core::state::CreationStep::Version => {
            lines.push(Line::from(vec![
                Span::styled("Version: ", Style::default().fg(theme.text_muted)),
                Span::styled(&creation.version, Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
            ]));
        }
        crate::core::state::CreationStep::Directory => {
            lines.push(Line::from(vec![
                Span::styled("Directory: ", Style::default().fg(theme.text_muted)),
                Span::styled(creation.directory.display().to_string(), Style::default().fg(theme.text)),
            ]));
        }
        crate::core::state::CreationStep::Icon => {
            lines.push(Line::from(vec![
                Span::styled("Icon: ", Style::default().fg(theme.text_muted)),
                Span::styled(creation.icon_path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "(none)".to_string()), Style::default().fg(theme.text)),
            ]));
        }
        crate::core::state::CreationStep::Config => {
            lines.push(Line::from(vec![
                Span::styled("Max Players: ", Style::default().fg(theme.text_muted)),
                Span::styled(creation.config.max_players.to_string(), Style::default().fg(theme.text)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Port: ", Style::default().fg(theme.text_muted)),
                Span::styled(creation.config.port.to_string(), Style::default().fg(theme.text)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("World Name: ", Style::default().fg(theme.text_muted)),
                Span::styled(&creation.config.level_name, Style::default().fg(theme.text)),
            ]));
        }
        crate::core::state::CreationStep::Confirm => {
            lines.push(Line::from("Press Enter to create the server"));
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(Block::default()
            .title(" Create Server ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border_focused))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, overlay_area);
}

fn render_theme_selector_overlay(f: &mut ratatui::Frame, area: Rect, theme: &crate::theme::ThemeColorsRatatui) {
    let overlay_area = centered_rect(60, 60, area);
    f.render_widget(ratatui::widgets::Clear, overlay_area);

    let themes = Theme::all_builtin();
    let items: Vec<ListItem> = themes.iter().map(|t| {
        ListItem::new(Line::from(vec![
            Span::styled(&t.name, Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
            Span::styled(format!(" - {}", t.description), Style::default().fg(theme.text_muted)),
        ]))
    }).collect();

    let list = List::new(items)
        .block(Block::default()
            .title(" Select Theme ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border_focused))
            .title_style(Style::default().fg(theme.title).add_modifier(Modifier::BOLD)))
        .highlight_style(Style::default().bg(theme.selection).fg(theme.selection_text))
        .highlight_symbol("► ");

    let mut state = ratatui::widgets::ListState::default();
    f.render_stateful_widget(list, overlay_area, &mut state);
}

fn render_notifications(f: &mut ratatui::Frame, area: Rect, state: &AppState, theme: &crate::theme::ThemeColorsRatatui) {
    if state.notifications.is_empty() {
        return;
    }

    let notification_area = Rect {
        x: area.x + 2,
        y: area.y + 2,
        width: (area.width as f32 * 0.4).min(60.0) as u16,
        height: (state.notifications.len() as u16).min(10) * 3,
    };

    if notification_area.width > 0 && notification_area.height > 0 {
        let notifications = NotificationWidget::new(&state.notifications, theme);
        f.render_widget(notifications, notification_area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}