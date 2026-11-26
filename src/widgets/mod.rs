//! Custom widgets for the TUI

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Row, Table, TableState, Tabs, Widget, Wrap},
};
use std::str::FromStr;

use crate::core::state::{ActivePanel, FileEntry, Notification, NotificationLevel};
use crate::server::{Server, ServerStatus};
use crate::theme::ThemeColorsRatatui;

pub fn parse_hex_color(s: &str) -> Option<Color> {
    if let Some(hex) = s.strip_prefix('#') {
        if let Ok(rgb) = u32::from_str_radix(hex, 16) {
            return Some(Color::Rgb(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            ));
        }
    }
    None
}

pub struct ServerListWidget<'a> {
    pub servers: &'a [&'a Server],
    pub selected: Option<usize>,
    pub theme: &'a ThemeColorsRatatui,
    pub state: &'a mut ListState,
}

impl<'a> ServerListWidget<'a> {
    pub fn new(servers: &'a [&'a Server], selected: Option<usize>, theme: &'a ThemeColorsRatatui, state: &'a mut ListState) -> Self {
        Self { servers, selected, theme, state }
    }
}

impl<'a> Widget for ServerListWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let items: Vec<ListItem> = self.servers.iter().enumerate().map(|(i, server)| {
            let status_color = server.status.color();
            let status_style = Style::default().fg(parse_hex_color(status_color).unwrap_or(Color::White));
            
            let name_style = if Some(i) == self.selected {
                Style::default().fg(self.theme.selection_text).bg(self.theme.selection).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(self.theme.text)
            };

            let mut spans = vec![
                Span::styled(format!("{} ", server.status.icon()), status_style),
                Span::styled(&server.name, name_style),
                Span::styled(format!(" ({})", server.server_type.display_name()), Style::default().fg(self.theme.text_muted)),
            ];

            if server.status == ServerStatus::Running {
                spans.push(Span::styled(
                    format!(" [{}/{}]", server.players_online, server.players_max),
                    Style::default().fg(self.theme.success),
                ));
            }

            ListItem::new(Line::from(spans))
        }).collect();

        let list = List::new(items)
            .block(Block::default()
                .title(" Servers ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD)))
            .highlight_style(Style::default().bg(self.theme.selection).fg(self.theme.selection_text))
            .highlight_symbol("► ");

        ratatui::widgets::StatefulWidget::render(list, area, buf, self.state);
    }
}

pub struct ServerDetailWidget<'a> {
    pub server: &'a Server,
    pub theme: &'a ThemeColorsRatatui,
}

impl<'a> ServerDetailWidget<'a> {
    pub fn new(server: &'a Server, theme: &'a ThemeColorsRatatui) -> Self {
        Self { server, theme }
    }
}

impl<'a> Widget for ServerDetailWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let status_color = self.server.status.color();
        let status_style = Style::default().fg(parse_hex_color(status_color).unwrap_or(Color::White));

        let lines = vec![
            Line::from(vec![
                Span::styled("Name: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(&self.server.name, Style::default().fg(self.theme.text).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("Type: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(self.server.server_type.display_name(), Style::default().fg(self.theme.primary)),
                Span::styled(" | ", Style::default().fg(self.theme.text_muted)),
                Span::styled("Version: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(&self.server.version, Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Status: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(format!("{} {}", self.server.status.icon(), self.server.status), status_style.add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("Directory: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(self.server.directory.to_string_lossy().to_string(), Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Port: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(self.server.config.port.to_string(), Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Max Players: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(self.server.config.max_players.to_string(), Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Online Mode: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(if self.server.config.online_mode { "Yes" } else { "No" }, Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Gamemode: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(format!("{:?}", self.server.config.gamemode), Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Difficulty: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(format!("{:?}", self.server.config.difficulty), Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("World: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(&self.server.config.level_name, Style::default().fg(self.theme.text)),
            ]),
            Line::from(vec![
                Span::styled("Java: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(format!("{:?}", self.server.java_version), Style::default().fg(self.theme.text)),
            ]),
        ];

        let paragraph = Paragraph::new(lines)
            .block(Block::default()
                .title(" Server Details ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD)))
            .wrap(Wrap { trim: true });

        paragraph.render(area, buf);
    }
}

pub struct ConsoleWidget<'a> {
    pub logs: &'a [String],
    pub theme: &'a ThemeColorsRatatui,
    pub follow: bool,
    pub filter: &'a str,
    pub scroll_offset: usize,
}

impl<'a> ConsoleWidget<'a> {
    pub fn new(logs: &'a [String], theme: &'a ThemeColorsRatatui, follow: bool, filter: &'a str, scroll_offset: usize) -> Self {
        Self { logs, theme, follow, filter, scroll_offset }
    }
}

impl<'a> Widget for ConsoleWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let filtered_logs: Vec<&String> = if self.filter.is_empty() {
            self.logs.iter().collect()
        } else {
            self.logs.iter().filter(|l| l.to_lowercase().contains(&self.filter.to_lowercase())).collect()
        };

        let visible_height = area.height.saturating_sub(2) as usize;
        let start = if self.follow && filtered_logs.len() > visible_height {
            filtered_logs.len().saturating_sub(visible_height)
        } else {
            self.scroll_offset.min(filtered_logs.len().saturating_sub(visible_height))
        };

        let lines: Vec<Line> = filtered_logs[start..].iter().take(visible_height).map(|log| {
            let style = if log.contains("[ERR]") || log.contains("ERROR") || log.contains("Error") {
                Style::default().fg(self.theme.log_error)
            } else if log.contains("WARN") || log.contains("Warn") {
                Style::default().fg(self.theme.log_warn)
            } else if log.contains("DEBUG") || log.contains("Debug") {
                Style::default().fg(self.theme.log_debug)
            } else if log.contains("INFO") || log.contains("Info") {
                Style::default().fg(self.theme.log_info)
            } else {
                Style::default().fg(self.theme.text)
            };
            Line::styled(log.clone(), style)
        }).collect();

        let paragraph = Paragraph::new(lines)
            .block(Block::default()
                .title(" Console ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD)))
            .wrap(Wrap { trim: false })
            .scroll((start as u16, 0));

        paragraph.render(area, buf);
    }
}

pub struct TabBarWidget {
    pub tabs: Vec<String>,
    pub selected: usize,
    pub theme: ThemeColorsRatatui,
}

impl TabBarWidget {
    pub fn new(tabs: Vec<String>, selected: usize, theme: ThemeColorsRatatui) -> Self {
        Self { tabs, selected, theme }
    }
}

impl Widget for TabBarWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let tab_widget = Tabs::new(self.tabs)
            .select(self.selected)
            .block(Block::default().borders(Borders::NONE))
            .style(Style::default().fg(self.theme.text_muted))
            .highlight_style(Style::default().fg(self.theme.selection_text).bg(self.theme.selection).add_modifier(Modifier::BOLD))
            .divider(Span::styled(" │ ", Style::default().fg(self.theme.border)));

        tab_widget.render(area, buf);
    }
}

pub struct StatusBarWidget {
    pub server_count: usize,
    pub running_count: usize,
    pub selected_server: Option<String>,
    pub theme: ThemeColorsRatatui,
    pub current_time: String,
}

impl StatusBarWidget {
    pub fn new(server_count: usize, running_count: usize, selected_server: Option<String>, theme: ThemeColorsRatatui) -> Self {
        let current_time = chrono::Local::now().format("%H:%M:%S").to_string();
        Self { server_count, running_count, selected_server, theme, current_time }
    }
}

impl Widget for StatusBarWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let left = Line::from(vec![
            Span::styled(" Servers: ", Style::default().fg(self.theme.text_muted)),
            Span::styled(self.server_count.to_string(), Style::default().fg(self.theme.text).add_modifier(Modifier::BOLD)),
            Span::styled(" | Running: ", Style::default().fg(self.theme.text_muted)),
            Span::styled(self.running_count.to_string(), Style::default().fg(self.theme.success).add_modifier(Modifier::BOLD)),
        ]);

        let center = if let Some(name) = self.selected_server {
            Line::from(vec![
                Span::styled(" Selected: ", Style::default().fg(self.theme.text_muted)),
                Span::styled(name, Style::default().fg(self.theme.primary).add_modifier(Modifier::BOLD)),
            ])
        } else {
            Line::from("")
        };

        let right = Line::from(vec![
            Span::styled(self.current_time, Style::default().fg(self.theme.text_muted)),
        ]);

        let layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(40),
                Constraint::Percentage(20),
                Constraint::Percentage(40),
            ])
            .split(area);

        Paragraph::new(left).render(layout[0], buf);
        Paragraph::new(center).alignment(ratatui::layout::Alignment::Center).render(layout[1], buf);
        Paragraph::new(right).alignment(ratatui::layout::Alignment::Right).render(layout[2], buf);
    }
}

pub struct NotificationWidget<'a> {
    pub notifications: &'a [Notification],
    pub theme: &'a ThemeColorsRatatui,
}

impl<'a> NotificationWidget<'a> {
    pub fn new(notifications: &'a [Notification], theme: &'a ThemeColorsRatatui) -> Self {
        Self { notifications, theme }
    }
}

impl<'a> Widget for NotificationWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let visible_count = (area.height as usize).min(self.notifications.len());
        let start = self.notifications.len().saturating_sub(visible_count);

        for (i, notification) in self.notifications[start..].iter().enumerate() {
            let y = area.y + i as u16;
            if y >= area.y + area.height {
                break;
            }

            let level_color = match notification.level {
                NotificationLevel::Info => self.theme.log_info,
                NotificationLevel::Success => self.theme.success,
                NotificationLevel::Warning => self.theme.warning,
                NotificationLevel::Error => self.theme.error,
            };

            let level_style = Style::default().fg(level_color).add_modifier(Modifier::BOLD);
            let title_style = Style::default().fg(self.theme.text).add_modifier(Modifier::BOLD);
            let msg_style = Style::default().fg(self.theme.text);

            let line = Line::from(vec![
                Span::styled(format!("[{}] ", notification.level as u8), level_style),
                Span::styled(&notification.title, title_style),
                Span::styled(": ", Style::default().fg(self.theme.text_muted)),
                Span::styled(&notification.message, msg_style),
                Span::styled(format!(" ({})", notification.timestamp.format("%H:%M:%S")), Style::default().fg(self.theme.text_muted)),
            ]);

            buf.set_line(y, area.x, &line, area.width);
        }
    }
}

pub struct FileBrowserWidget<'a> {
    pub entries: &'a [FileEntry],
    pub selected: usize,
    pub current_path: &'a std::path::Path,
    pub theme: &'a ThemeColorsRatatui,
}

impl<'a> FileBrowserWidget<'a> {
    pub fn new(entries: &'a [FileEntry], selected: usize, current_path: &'a std::path::Path, theme: &'a ThemeColorsRatatui) -> Self {
        Self { entries, selected, current_path, theme }
    }
}

impl<'a> Widget for FileBrowserWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let items: Vec<ListItem> = self.entries.iter().enumerate().map(|(i, entry)| {
            let style = if i == self.selected {
                Style::default().fg(self.theme.selection_text).bg(self.theme.selection).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(self.theme.text)
            };

            let icon = if entry.is_dir { "📁 " } else { "📄 " };
            let size = entry.size.map(|s| format!(" ({})", format_bytes(s))).unwrap_or_default();
            let modified = entry.modified.map(|m| format!(" [{}]", m.format("%Y-%m-%d %H:%M"))).unwrap_or_default();

            ListItem::new(Line::from(vec![
                Span::styled(icon, style),
                Span::styled(&entry.name, style),
                Span::styled(size, Style::default().fg(self.theme.text_muted)),
                Span::styled(modified, Style::default().fg(self.theme.text_muted)),
            ]))
        }).collect();

        let list = List::new(items)
            .block(Block::default()
                .title(format!(" {} ", self.current_path.display()))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD)))
            .highlight_style(Style::default().bg(self.theme.selection).fg(self.theme.selection_text));

        list.render(area, buf);
    }
}

pub struct GaugeWidget {
    pub label: String,
    pub value: f64,
    pub max: f64,
    pub theme: ThemeColorsRatatui,
}

impl GaugeWidget {
    pub fn new(label: String, value: f64, max: f64, theme: ThemeColorsRatatui) -> Self {
        Self { label, value, max, theme }
    }
}

impl Widget for GaugeWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let ratio = if self.max > 0.0 { (self.value / self.max).clamp(0.0, 1.0) } else { 0.0 };
        let gauge = Gauge::default()
            .block(Block::default()
                .title(self.label)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title)))
            .gauge_style(Style::default().fg(self.theme.foreground).bg(self.theme.primary))
            .ratio(ratio)
            .label(format!("{:.1}%", ratio * 100.0));

        gauge.render(area, buf);
    }
}

pub struct ServerTableWidget<'a> {
    pub servers: &'a [&'a Server],
    pub selected: Option<usize>,
    pub theme: &'a ThemeColorsRatatui,
    pub state: &'a mut TableState,
}

impl<'a> ServerTableWidget<'a> {
    pub fn new(servers: &'a [&'a Server], selected: Option<usize>, theme: &'a ThemeColorsRatatui, state: &'a mut TableState) -> Self {
        Self { servers, selected, theme, state }
    }
}

impl<'a> Widget for ServerTableWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let header = Row::new(vec![
            "Status", "Name", "Type", "Version", "Port", "Players", "Uptime"
        ])
        .style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD))
        .height(1);

        let rows: Vec<Row> = self.servers.iter().enumerate().map(|(i, server)| {
            let status_color = server.status.color();
            let style = if Some(i) == self.selected {
                Style::default().fg(self.theme.selection_text).bg(self.theme.selection)
            } else {
                Style::default().fg(self.theme.text)
            };

            let status_cell = format!("{} {}", server.status.icon(), server.status);
            let players = format!("{}/{}", server.players_online, server.players_max);
            let uptime = format_duration(server.uptime);

            Row::new(vec![
                status_cell,
                server.name.clone(),
                server.server_type.display_name().to_string(),
                server.version.clone(),
                server.config.port.to_string(),
                players,
                uptime,
            ])
            .style(style)
            .height(1)
        }).collect();

        let widths = [
            Constraint::Length(12),
            Constraint::Min(20),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(12),
            Constraint::Length(12),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .block(Block::default()
                .title(" Servers ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(self.theme.border))
                .title_style(Style::default().fg(self.theme.title).add_modifier(Modifier::BOLD)))
            .highlight_style(Style::default().bg(self.theme.selection).fg(self.theme.selection_text))
            .highlight_symbol("► ");

        ratatui::widgets::StatefulWidget::render(table, area, buf, self.state);
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.1} {}", size, UNITS[unit])
}

fn format_duration(duration: chrono::Duration) -> String {
    let total_seconds = duration.num_seconds();
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}