//! Theme system for the TUI

use anyhow::Result;
use ratatui::style::{Color, Style, Modifier};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub author: String,
    pub description: String,
    pub colors: ThemeColors,
    pub styles: ThemeStyles,
    pub widgets: WidgetStyles,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub background: String,
    pub foreground: String,
    pub primary: String,
    pub secondary: String,
    pub accent: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub border: String,
    pub border_focused: String,
    pub title: String,
    pub subtitle: String,
    pub text: String,
    pub text_muted: String,
    pub selection: String,
    pub selection_text: String,
    pub scrollbar: String,
    pub scrollbar_thumb: String,
    pub log_info: String,
    pub log_warn: String,
    pub log_error: String,
    pub log_debug: String,
    pub server_running: String,
    pub server_stopped: String,
    pub server_starting: String,
    pub server_stopping: String,
    pub server_error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThemeStyles {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub blink: bool,
    pub reverse: bool,
    pub strikethrough: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetStyles {
    pub block: BlockStyle,
    pub list: ListStyle,
    pub table: TableStyle,
    pub input: InputStyle,
    pub button: ButtonStyle,
    pub tab: TabStyle,
    pub gauge: GaugeStyle,
    pub sparkline: SparklineStyle,
    pub canvas: CanvasStyle,
    pub paragraph: ParagraphStyle,
    pub scrollbar: ScrollbarStyle,
    pub tree: TreeStyle,
    pub tabs: TabsStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockStyle {
    pub border_style: StyleDef,
    pub border_focused_style: StyleDef,
    pub title_style: StyleDef,
    pub title_focused_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStyle {
    pub item_style: StyleDef,
    pub selected_style: StyleDef,
    pub highlight_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableStyle {
    pub header_style: StyleDef,
    pub row_style: StyleDef,
    pub row_alt_style: StyleDef,
    pub selected_style: StyleDef,
    pub column_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputStyle {
    pub style: StyleDef,
    pub placeholder_style: StyleDef,
    pub cursor_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonStyle {
    pub normal_style: StyleDef,
    pub focused_style: StyleDef,
    pub pressed_style: StyleDef,
    pub disabled_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabStyle {
    pub normal_style: StyleDef,
    pub selected_style: StyleDef,
    pub separator_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GaugeStyle {
    pub label_style: StyleDef,
    pub gauge_style: StyleDef,
    pub gauge_bg_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparklineStyle {
    pub style: StyleDef,
    pub baseline_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasStyle {
    pub background_style: StyleDef,
    pub point_style: StyleDef,
    pub line_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphStyle {
    pub style: StyleDef,
    pub wrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollbarStyle {
    pub track_style: StyleDef,
    pub thumb_style: StyleDef,
    pub begin_style: StyleDef,
    pub end_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeStyle {
    pub style: StyleDef,
    pub selected_style: StyleDef,
    pub indent_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsStyle {
    pub normal_style: StyleDef,
    pub selected_style: StyleDef,
    pub divider_style: StyleDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleDef {
    pub fg: Option<String>,
    pub bg: Option<String>,
    pub add_modifiers: Vec<String>,
    pub sub_modifiers: Vec<String>,
}

impl Default for Theme {
    fn default() -> Self {
        Self::tokyo_night()
    }
}

impl Theme {
    pub fn tokyo_night() -> Self {
        Self {
            name: "Tokyo Night".to_string(),
            author: "Terver Team".to_string(),
            description: "A dark theme inspired by Tokyo Night".to_string(),
            colors: ThemeColors {
                background: "#1a1b26".to_string(),
                foreground: "#c0caf5".to_string(),
                primary: "#7aa2f7".to_string(),
                secondary: "#bb9af7".to_string(),
                accent: "#f7768e".to_string(),
                success: "#9ece6a".to_string(),
                warning: "#e0af68".to_string(),
                error: "#f7768e".to_string(),
                border: "#3b4261".to_string(),
                border_focused: "#7aa2f7".to_string(),
                title: "#7aa2f7".to_string(),
                subtitle: "#bb9af7".to_string(),
                text: "#c0caf5".to_string(),
                text_muted: "#565f89".to_string(),
                selection: "#3d59a1".to_string(),
                selection_text: "#c0caf5".to_string(),
                scrollbar: "#1a1b26".to_string(),
                scrollbar_thumb: "#3b4261".to_string(),
                log_info: "#7aa2f7".to_string(),
                log_warn: "#e0af68".to_string(),
                log_error: "#f7768e".to_string(),
                log_debug: "#565f89".to_string(),
                server_running: "#9ece6a".to_string(),
                server_stopped: "#565f89".to_string(),
                server_starting: "#e0af68".to_string(),
                server_stopping: "#f7768e".to_string(),
                server_error: "#f7768e".to_string(),
            },
            styles: ThemeStyles {
                bold: false,
                italic: false,
                underline: false,
                blink: false,
                reverse: false,
                strikethrough: false,
            },
            widgets: WidgetStyles::tokyo_night(),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            name: "Catppuccin Mocha".to_string(),
            author: "Catppuccin Team".to_string(),
            description: "Soothing pastel theme".to_string(),
            colors: ThemeColors {
                background: "#1e1e2e".to_string(),
                foreground: "#cdd6f4".to_string(),
                primary: "#89b4fa".to_string(),
                secondary: "#cba6f7".to_string(),
                accent: "#f38ba8".to_string(),
                success: "#a6e3a1".to_string(),
                warning: "#f9e2af".to_string(),
                error: "#f38ba8".to_string(),
                border: "#313244".to_string(),
                border_focused: "#89b4fa".to_string(),
                title: "#89b4fa".to_string(),
                subtitle: "#cba6f7".to_string(),
                text: "#cdd6f4".to_string(),
                text_muted: "#6c7086".to_string(),
                selection: "#45475a".to_string(),
                selection_text: "#cdd6f4".to_string(),
                scrollbar: "#1e1e2e".to_string(),
                scrollbar_thumb: "#313244".to_string(),
                log_info: "#89b4fa".to_string(),
                log_warn: "#f9e2af".to_string(),
                log_error: "#f38ba8".to_string(),
                log_debug: "#6c7086".to_string(),
                server_running: "#a6e3a1".to_string(),
                server_stopped: "#6c7086".to_string(),
                server_starting: "#f9e2af".to_string(),
                server_stopping: "#f38ba8".to_string(),
                server_error: "#f38ba8".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::catppuccin_mocha(),
        }
    }

    pub fn dracula() -> Self {
        Self {
            name: "Dracula".to_string(),
            author: "Dracula Theme".to_string(),
            description: "Dark theme with purple accents".to_string(),
            colors: ThemeColors {
                background: "#282a36".to_string(),
                foreground: "#f8f8f2".to_string(),
                primary: "#bd93f9".to_string(),
                secondary: "#ff79c6".to_string(),
                accent: "#ff5555".to_string(),
                success: "#50fa7b".to_string(),
                warning: "#f1fa8c".to_string(),
                error: "#ff5555".to_string(),
                border: "#44475a".to_string(),
                border_focused: "#bd93f9".to_string(),
                title: "#bd93f9".to_string(),
                subtitle: "#ff79c6".to_string(),
                text: "#f8f8f2".to_string(),
                text_muted: "#6272a4".to_string(),
                selection: "#44475a".to_string(),
                selection_text: "#f8f8f2".to_string(),
                scrollbar: "#282a36".to_string(),
                scrollbar_thumb: "#44475a".to_string(),
                log_info: "#bd93f9".to_string(),
                log_warn: "#f1fa8c".to_string(),
                log_error: "#ff5555".to_string(),
                log_debug: "#6272a4".to_string(),
                server_running: "#50fa7b".to_string(),
                server_stopped: "#6272a4".to_string(),
                server_starting: "#f1fa8c".to_string(),
                server_stopping: "#ff5555".to_string(),
                server_error: "#ff5555".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::dracula(),
        }
    }

    pub fn nord() -> Self {
        Self {
            name: "Nord".to_string(),
            author: "Nord Theme".to_string(),
            description: "Arctic, north-bluish color palette".to_string(),
            colors: ThemeColors {
                background: "#2e3440".to_string(),
                foreground: "#d8dee9".to_string(),
                primary: "#88c0d0".to_string(),
                secondary: "#b48ead".to_string(),
                accent: "#bf616a".to_string(),
                success: "#a3be8c".to_string(),
                warning: "#ebcb8b".to_string(),
                error: "#bf616a".to_string(),
                border: "#3b4252".to_string(),
                border_focused: "#88c0d0".to_string(),
                title: "#88c0d0".to_string(),
                subtitle: "#b48ead".to_string(),
                text: "#d8dee9".to_string(),
                text_muted: "#4c566a".to_string(),
                selection: "#3b4252".to_string(),
                selection_text: "#d8dee9".to_string(),
                scrollbar: "#2e3440".to_string(),
                scrollbar_thumb: "#3b4252".to_string(),
                log_info: "#88c0d0".to_string(),
                log_warn: "#ebcb8b".to_string(),
                log_error: "#bf616a".to_string(),
                log_debug: "#4c566a".to_string(),
                server_running: "#a3be8c".to_string(),
                server_stopped: "#4c566a".to_string(),
                server_starting: "#ebcb8b".to_string(),
                server_stopping: "#bf616a".to_string(),
                server_error: "#bf616a".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::nord(),
        }
    }

    pub fn solarized_dark() -> Self {
        Self {
            name: "Solarized Dark".to_string(),
            author: "Ethan Schoonover".to_string(),
            description: "Precision colors for machines and people".to_string(),
            colors: ThemeColors {
                background: "#002b36".to_string(),
                foreground: "#839496".to_string(),
                primary: "#268bd2".to_string(),
                secondary: "#6c71c4".to_string(),
                accent: "#dc322f".to_string(),
                success: "#859900".to_string(),
                warning: "#b58900".to_string(),
                error: "#dc322f".to_string(),
                border: "#073642".to_string(),
                border_focused: "#268bd2".to_string(),
                title: "#268bd2".to_string(),
                subtitle: "#6c71c4".to_string(),
                text: "#839496".to_string(),
                text_muted: "#586e75".to_string(),
                selection: "#073642".to_string(),
                selection_text: "#839496".to_string(),
                scrollbar: "#002b36".to_string(),
                scrollbar_thumb: "#073642".to_string(),
                log_info: "#268bd2".to_string(),
                log_warn: "#b58900".to_string(),
                log_error: "#dc322f".to_string(),
                log_debug: "#586e75".to_string(),
                server_running: "#859900".to_string(),
                server_stopped: "#586e75".to_string(),
                server_starting: "#b58900".to_string(),
                server_stopping: "#dc322f".to_string(),
                server_error: "#dc322f".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::solarized_dark(),
        }
    }

    pub fn gruvbox() -> Self {
        Self {
            name: "Gruvbox".to_string(),
            author: "Morhetz".to_string(),
            description: "Retro groove color scheme".to_string(),
            colors: ThemeColors {
                background: "#282828".to_string(),
                foreground: "#ebdbb2".to_string(),
                primary: "#83a598".to_string(),
                secondary: "#d3869b".to_string(),
                accent: "#fb4934".to_string(),
                success: "#b8bb26".to_string(),
                warning: "#fabd2f".to_string(),
                error: "#fb4934".to_string(),
                border: "#3c3836".to_string(),
                border_focused: "#83a598".to_string(),
                title: "#83a598".to_string(),
                subtitle: "#d3869b".to_string(),
                text: "#ebdbb2".to_string(),
                text_muted: "#928374".to_string(),
                selection: "#3c3836".to_string(),
                selection_text: "#ebdbb2".to_string(),
                scrollbar: "#282828".to_string(),
                scrollbar_thumb: "#3c3836".to_string(),
                log_info: "#83a598".to_string(),
                log_warn: "#fabd2f".to_string(),
                log_error: "#fb4934".to_string(),
                log_debug: "#928374".to_string(),
                server_running: "#b8bb26".to_string(),
                server_stopped: "#928374".to_string(),
                server_starting: "#fabd2f".to_string(),
                server_stopping: "#fb4934".to_string(),
                server_error: "#fb4934".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::gruvbox(),
        }
    }

    pub fn rose_pine() -> Self {
        Self {
            name: "Rosé Pine".to_string(),
            author: "Rosé Pine Team".to_string(),
            description: "All natural pine, faux fur and a bit of soho vibes".to_string(),
            colors: ThemeColors {
                background: "#191724".to_string(),
                foreground: "#e0def4".to_string(),
                primary: "#9ccfd8".to_string(),
                secondary: "#c4a7e7".to_string(),
                accent: "#eb6f92".to_string(),
                success: "#31748f".to_string(),
                warning: "#f6c177".to_string(),
                error: "#eb6f92".to_string(),
                border: "#26233a".to_string(),
                border_focused: "#9ccfd8".to_string(),
                title: "#9ccfd8".to_string(),
                subtitle: "#c4a7e7".to_string(),
                text: "#e0def4".to_string(),
                text_muted: "#6e6a86".to_string(),
                selection: "#26233a".to_string(),
                selection_text: "#e0def4".to_string(),
                scrollbar: "#191724".to_string(),
                scrollbar_thumb: "#26233a".to_string(),
                log_info: "#9ccfd8".to_string(),
                log_warn: "#f6c177".to_string(),
                log_error: "#eb6f92".to_string(),
                log_debug: "#6e6a86".to_string(),
                server_running: "#31748f".to_string(),
                server_stopped: "#6e6a86".to_string(),
                server_starting: "#f6c177".to_string(),
                server_stopping: "#eb6f92".to_string(),
                server_error: "#eb6f92".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::rose_pine(),
        }
    }

    pub fn everforest() -> Self {
        Self {
            name: "Everforest".to_string(),
            author: "Everforest Team".to_string(),
            description: "Comfortable green theme".to_string(),
            colors: ThemeColors {
                background: "#2d353b".to_string(),
                foreground: "#d3c6aa".to_string(),
                primary: "#7fbbb3".to_string(),
                secondary: "#d699b6".to_string(),
                accent: "#e67e80".to_string(),
                success: "#a7c080".to_string(),
                warning: "#dbbc7f".to_string(),
                error: "#e67e80".to_string(),
                border: "#3d484d".to_string(),
                border_focused: "#7fbbb3".to_string(),
                title: "#7fbbb3".to_string(),
                subtitle: "#d699b6".to_string(),
                text: "#d3c6aa".to_string(),
                text_muted: "#7a8478".to_string(),
                selection: "#3d484d".to_string(),
                selection_text: "#d3c6aa".to_string(),
                scrollbar: "#2d353b".to_string(),
                scrollbar_thumb: "#3d484d".to_string(),
                log_info: "#7fbbb3".to_string(),
                log_warn: "#dbbc7f".to_string(),
                log_error: "#e67e80".to_string(),
                log_debug: "#7a8478".to_string(),
                server_running: "#a7c080".to_string(),
                server_stopped: "#7a8478".to_string(),
                server_starting: "#dbbc7f".to_string(),
                server_stopping: "#e67e80".to_string(),
                server_error: "#e67e80".to_string(),
            },
            styles: ThemeStyles::default(),
            widgets: WidgetStyles::everforest(),
        }
    }

    pub fn all_builtin() -> Vec<Self> {
        vec![
            Self::tokyo_night(),
            Self::catppuccin_mocha(),
            Self::dracula(),
            Self::nord(),
            Self::solarized_dark(),
            Self::gruvbox(),
            Self::rose_pine(),
            Self::everforest(),
        ]
    }

    pub async fn load(name: &str) -> Result<Self> {
        for theme in Self::all_builtin() {
            if theme.name.eq_ignore_ascii_case(name) {
                return Ok(theme);
            }
        }
        // Try loading from file
        let path = dirs::config_dir()
            .map(|p| p.join("terver").join("themes").join(format!("{}.toml", name)))
            .unwrap_or_else(|| PathBuf::from(format!("themes/{}.toml", name)));
        
        if path.exists() {
            let content = tokio::fs::read_to_string(&path).await?;
            let theme: Theme = toml::from_str(&content)?;
            return Ok(theme);
        }

        Ok(Self::default())
    }

    pub async fn save(&self, name: &str) -> Result<()> {
        let path = dirs::config_dir()
            .map(|p| p.join("terver").join("themes").join(format!("{}.toml", name)))
            .unwrap_or_else(|| PathBuf::from(format!("themes/{}.toml", name)));
        
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        let content = toml::to_string_pretty(self)?;
        tokio::fs::write(path, content).await?;
        Ok(())
    }

    pub fn to_ratatui_colors(&self) -> ThemeColorsRatatui {
        ThemeColorsRatatui {
            background: parse_color(&self.colors.background),
            foreground: parse_color(&self.colors.foreground),
            primary: parse_color(&self.colors.primary),
            secondary: parse_color(&self.colors.secondary),
            accent: parse_color(&self.colors.accent),
            success: parse_color(&self.colors.success),
            warning: parse_color(&self.colors.warning),
            error: parse_color(&self.colors.error),
            border: parse_color(&self.colors.border),
            border_focused: parse_color(&self.colors.border_focused),
            title: parse_color(&self.colors.title),
            subtitle: parse_color(&self.colors.subtitle),
            text: parse_color(&self.colors.text),
            text_muted: parse_color(&self.colors.text_muted),
            selection: parse_color(&self.colors.selection),
            selection_text: parse_color(&self.colors.selection_text),
            scrollbar: parse_color(&self.colors.scrollbar),
            scrollbar_thumb: parse_color(&self.colors.scrollbar_thumb),
            log_info: parse_color(&self.colors.log_info),
            log_warn: parse_color(&self.colors.log_warn),
            log_error: parse_color(&self.colors.log_error),
            log_debug: parse_color(&self.colors.log_debug),
            server_running: parse_color(&self.colors.server_running),
            server_stopped: parse_color(&self.colors.server_stopped),
            server_starting: parse_color(&self.colors.server_starting),
            server_stopping: parse_color(&self.colors.server_stopping),
            server_error: parse_color(&self.colors.server_error),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeColorsRatatui {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub border: Color,
    pub border_focused: Color,
    pub title: Color,
    pub subtitle: Color,
    pub text: Color,
    pub text_muted: Color,
    pub selection: Color,
    pub selection_text: Color,
    pub scrollbar: Color,
    pub scrollbar_thumb: Color,
    pub log_info: Color,
    pub log_warn: Color,
    pub log_error: Color,
    pub log_debug: Color,
    pub server_running: Color,
    pub server_stopped: Color,
    pub server_starting: Color,
    pub server_stopping: Color,
    pub server_error: Color,
}

fn parse_color(s: &str) -> Color {
    if let Some(hex) = s.strip_prefix('#') {
        if let Ok(rgb) = u32::from_str_radix(hex, 16) {
            return Color::Rgb(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            );
        }
    }
    Color::Reset
}

impl StyleDef {
    pub fn to_style(&self, theme: &ThemeColorsRatatui) -> Style {
        let mut style = Style::default();
        if let Some(fg) = &self.fg {
            style = style.fg(parse_color(fg));
        }
        if let Some(bg) = &self.bg {
            style = style.bg(parse_color(bg));
        }
        for modifier in &self.add_modifiers {
            if let Some(m) = parse_modifier(modifier) {
                style = style.add_modifier(m);
            }
        }
        for modifier in &self.sub_modifiers {
            if let Some(m) = parse_modifier(modifier) {
                style = style.remove_modifier(m);
            }
        }
        style
    }
}

fn parse_modifier(s: &str) -> Option<Modifier> {
    match s.to_lowercase().as_str() {
        "bold" => Some(Modifier::BOLD),
        "italic" => Some(Modifier::ITALIC),
        "underline" => Some(Modifier::UNDERLINED),
        "blink" => Some(Modifier::SLOW_BLINK),
        "reverse" => Some(Modifier::REVERSED),
        "strikethrough" | "crossed_out" => Some(Modifier::CROSSED_OUT),
        _ => None,
    }
}

impl Default for WidgetStyles {
    fn default() -> Self {
        Self::tokyo_night()
    }
}

impl WidgetStyles {
    fn tokyo_night() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#3b4261".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3d59a1".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: Some("#3d59a1".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#a9b1d6".to_string()), bg: Some("#1f2335".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3d59a1".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#1a1b26".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#565f89".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#1a1b26".to_string()), bg: Some("#7aa2f7".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3b4261".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#1a1b26".to_string()), bg: Some("#7aa2f7".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#1a1b26".to_string()), bg: Some("#bb9af7".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#565f89".to_string()), bg: Some("#1a1b26".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#565f89".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3b4261".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#3b4261".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#1a1b26".to_string()), bg: Some("#7aa2f7".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#3b4261".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#3b4261".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#1a1b26".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#f7768e".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#1a1b26".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#3b4261".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#7aa2f7".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#c0caf5".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3d59a1".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#565f89".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#565f89".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#c0caf5".to_string()), bg: Some("#3b4261".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#3b4261".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn catppuccin_mocha() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#313244".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#45475a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: Some("#45475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#bac2de".to_string()), bg: Some("#1e1e2e".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#45475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#1e1e2e".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#6c7086".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#1e1e2e".to_string()), bg: Some("#89b4fa".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#313244".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#1e1e2e".to_string()), bg: Some("#89b4fa".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#1e1e2e".to_string()), bg: Some("#cba6f7".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#6c7086".to_string()), bg: Some("#1e1e2e".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#6c7086".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#313244".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#313244".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#1e1e2e".to_string()), bg: Some("#89b4fa".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#313244".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#313244".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#1e1e2e".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#f38ba8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#1e1e2e".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#313244".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#89b4fa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#45475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#6c7086".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#6c7086".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#cdd6f4".to_string()), bg: Some("#313244".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#313244".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn dracula() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#44475a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#282a36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#282a36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#6272a4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#282a36".to_string()), bg: Some("#bd93f9".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#282a36".to_string()), bg: Some("#bd93f9".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#282a36".to_string()), bg: Some("#ff79c6".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#6272a4".to_string()), bg: Some("#282a36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#6272a4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#44475a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#282a36".to_string()), bg: Some("#bd93f9".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#44475a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#282a36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#ff5555".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#282a36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#bd93f9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#6272a4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#6272a4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#f8f8f2".to_string()), bg: Some("#44475a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#44475a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn nord() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#3b4252".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#2e3440".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#2e3440".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#4c566a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#2e3440".to_string()), bg: Some("#88c0d0".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#2e3440".to_string()), bg: Some("#88c0d0".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#2e3440".to_string()), bg: Some("#b48ead".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#4c566a".to_string()), bg: Some("#2e3440".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#4c566a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#3b4252".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#2e3440".to_string()), bg: Some("#88c0d0".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#3b4252".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#2e3440".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#bf616a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#2e3440".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#88c0d0".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#d8dee9".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#4c566a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#4c566a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d8dee9".to_string()), bg: Some("#3b4252".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#3b4252".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn solarized_dark() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#073642".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#268bd2".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#002b36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#002b36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#586e75".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#002b36".to_string()), bg: Some("#268bd2".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#002b36".to_string()), bg: Some("#268bd2".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#002b36".to_string()), bg: Some("#6c71c4".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#586e75".to_string()), bg: Some("#002b36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#586e75".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#073642".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#002b36".to_string()), bg: Some("#268bd2".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#073642".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#002b36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#dc322f".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#002b36".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#268bd2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#839496".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#586e75".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#586e75".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#839496".to_string()), bg: Some("#073642".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#073642".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn gruvbox() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#3c3836".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#83a598".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#282828".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#282828".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#928374".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#282828".to_string()), bg: Some("#83a598".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#282828".to_string()), bg: Some("#83a598".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#282828".to_string()), bg: Some("#d3869b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#928374".to_string()), bg: Some("#282828".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#928374".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#3c3836".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#282828".to_string()), bg: Some("#83a598".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#3c3836".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#282828".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#fb4934".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#282828".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#83a598".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#928374".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#928374".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#ebdbb2".to_string()), bg: Some("#3c3836".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#3c3836".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn rose_pine() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#26233a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#191724".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#191724".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#6e6a86".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#191724".to_string()), bg: Some("#9ccfd8".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#191724".to_string()), bg: Some("#9ccfd8".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#191724".to_string()), bg: Some("#c4a7e7".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#6e6a86".to_string()), bg: Some("#191724".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#6e6a86".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#26233a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#191724".to_string()), bg: Some("#9ccfd8".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#26233a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#191724".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#eb6f92".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#191724".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#9ccfd8".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#e0def4".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#6e6a86".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#6e6a86".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#e0def4".to_string()), bg: Some("#26233a".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#26233a".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }

    fn everforest() -> Self {
        Self {
            block: BlockStyle {
                border_style: StyleDef { fg: Some("#3d484d".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                border_focused_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                title_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                title_focused_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
            },
            list: ListStyle {
                item_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                highlight_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            table: TableStyle {
                header_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                row_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                row_alt_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#2d353b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                column_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            input: InputStyle {
                style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#2d353b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                placeholder_style: StyleDef { fg: Some("#7a8478".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                cursor_style: StyleDef { fg: Some("#2d353b".to_string()), bg: Some("#7fbbb3".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            button: ButtonStyle {
                normal_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                focused_style: StyleDef { fg: Some("#2d353b".to_string()), bg: Some("#7fbbb3".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                pressed_style: StyleDef { fg: Some("#2d353b".to_string()), bg: Some("#d699b6".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                disabled_style: StyleDef { fg: Some("#7a8478".to_string()), bg: Some("#2d353b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tab: TabStyle {
                normal_style: StyleDef { fg: Some("#7a8478".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                separator_style: StyleDef { fg: Some("#3d484d".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            gauge: GaugeStyle {
                label_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_style: StyleDef { fg: Some("#2d353b".to_string()), bg: Some("#7fbbb3".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                gauge_bg_style: StyleDef { fg: None, bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
            },
            sparkline: SparklineStyle {
                style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                baseline_style: StyleDef { fg: Some("#3d484d".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            canvas: CanvasStyle {
                background_style: StyleDef { fg: None, bg: Some("#2d353b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                point_style: StyleDef { fg: Some("#e67e80".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                line_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            paragraph: ParagraphStyle {
                style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                wrap: true,
            },
            scrollbar: ScrollbarStyle {
                track_style: StyleDef { fg: None, bg: Some("#2d353b".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                thumb_style: StyleDef { fg: None, bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                begin_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                end_style: StyleDef { fg: Some("#7fbbb3".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tree: TreeStyle {
                style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec![], sub_modifiers: vec![] },
                indent_style: StyleDef { fg: Some("#7a8478".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
            tabs: TabsStyle {
                normal_style: StyleDef { fg: Some("#7a8478".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
                selected_style: StyleDef { fg: Some("#d3c6aa".to_string()), bg: Some("#3d484d".to_string()), add_modifiers: vec!["bold".to_string()], sub_modifiers: vec![] },
                divider_style: StyleDef { fg: Some("#3d484d".to_string()), bg: None, add_modifiers: vec![], sub_modifiers: vec![] },
            },
        }
    }
}