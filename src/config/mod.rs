//! Configuration management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

use crate::server::{Server, ServerConfig};
use crate::theme::Theme;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    pub servers: Vec<Server>,
    pub servers_directory: PathBuf,
    pub java_directory: Option<PathBuf>,
    pub theme: String,
    pub auto_check_updates: bool,
    auto_start_servers: Vec<Uuid>,
    pub max_log_lines: usize,
    pub log_timestamps: bool,
    pub show_line_numbers: bool,
    pub sidebar_default_width: u16,
    pub split_default_ratio: f32,
    pub keybindings: Keybindings,
    pub notifications: NotificationConfig,
    pub backup: BackupConfig,
    pub network: NetworkConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keybindings {
    pub quit: String,
    pub help: String,
    pub tab_next: String,
    pub tab_prev: String,
    pub panel_next: String,
    pub panel_prev: String,
    pub server_start: String,
    pub server_stop: String,
    pub server_restart: String,
    pub server_kill: String,
    pub server_create: String,
    pub server_delete: String,
    pub server_edit: String,
    pub server_duplicate: String,
    pub server_open_dir: String,
    pub server_open_logs: String,
    pub server_backup: String,
    pub mod_install: String,
    pub mod_update: String,
    pub mod_remove: String,
    pub config_edit: String,
    pub config_save: String,
    pub theme_next: String,
    pub theme_prev: String,
    pub file_browser: String,
    pub log_filter: String,
    pub log_clear: String,
    pub search: String,
    pub command_palette: String,
    pub refresh: String,
    pub backup: String,
    pub update_check: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    pub enabled: bool,
    pub duration_ms: u64,
    pub max_visible: usize,
    pub sound: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    pub enabled: bool,
    pub interval_hours: u64,
    pub max_backups: usize,
    pub compression: bool,
    pub include_worlds: bool,
    pub include_plugins: bool,
    pub include_mods: bool,
    pub include_config: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub proxy: Option<String>,
    pub timeout_seconds: u64,
    pub retry_attempts: u32,
    pub user_agent: String,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let terver_dir = home.join("Terver");
        
        Self {
            version: 1,
            servers: Vec::new(),
            servers_directory: terver_dir.join("servers"),
            java_directory: None,
            theme: "tokyo-night".to_string(),
            auto_check_updates: true,
            auto_start_servers: Vec::new(),
            max_log_lines: 10000,
            log_timestamps: true,
            show_line_numbers: false,
            sidebar_default_width: 40,
            split_default_ratio: 0.6,
            keybindings: Keybindings::default(),
            notifications: NotificationConfig::default(),
            backup: BackupConfig::default(),
            network: NetworkConfig::default(),
        }
    }
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            quit: "Ctrl+Q".to_string(),
            help: "F1".to_string(),
            tab_next: "Tab".to_string(),
            tab_prev: "Shift+Tab".to_string(),
            panel_next: "Ctrl+Right".to_string(),
            panel_prev: "Ctrl+Left".to_string(),
            server_start: "Ctrl+S".to_string(),
            server_stop: "Ctrl+X".to_string(),
            server_restart: "Ctrl+R".to_string(),
            server_kill: "Ctrl+K".to_string(),
            server_create: "Ctrl+N".to_string(),
            server_delete: "Ctrl+D".to_string(),
            server_edit: "Ctrl+E".to_string(),
            server_duplicate: "Ctrl+Shift+D".to_string(),
            server_open_dir: "Ctrl+O".to_string(),
            server_open_logs: "Ctrl+L".to_string(),
            server_backup: "Ctrl+B".to_string(),
            mod_install: "Ctrl+M".to_string(),
            mod_update: "Ctrl+U".to_string(),
            mod_remove: "Ctrl+Shift+M".to_string(),
            config_edit: "Ctrl+,".to_string(),
            config_save: "Ctrl+Shift+S".to_string(),
            theme_next: "Ctrl+T".to_string(),
            theme_prev: "Ctrl+Shift+T".to_string(),
            file_browser: "Ctrl+F".to_string(),
            log_filter: "Ctrl+/".to_string(),
            log_clear: "Ctrl+Shift+C".to_string(),
            search: "/".to_string(),
            command_palette: "Ctrl+P".to_string(),
            refresh: "F5".to_string(),
            backup: "Ctrl+Shift+B".to_string(),
            update_check: "Ctrl+Shift+U".to_string(),
        }
    }
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            duration_ms: 5000,
            max_visible: 5,
            sound: false,
        }
    }
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_hours: 6,
            max_backups: 10,
            compression: true,
            include_worlds: true,
            include_plugins: true,
            include_mods: true,
            include_config: true,
        }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy: None,
            timeout_seconds: 30,
            retry_attempts: 3,
            user_agent: "Terver/0.1.0".to_string(),
        }
    }
}

impl Config {
    pub async fn load(path: &str) -> Result<Self> {
        let path = PathBuf::from(path);
        if path.exists() {
            let content = tokio::fs::read_to_string(&path).await?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            let config = Config::default();
            config.save_to(&path).await?;
            Ok(config)
        }
    }

    pub async fn save(&self) -> Result<()> {
        let path = dirs::config_dir()
            .map(|p| p.join("terver").join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("config.toml"));
        self.save_to(&path).await
    }

    async fn save_to(&self, path: &PathBuf) -> Result<()> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let content = toml::to_string_pretty(self)?;
        tokio::fs::write(path, content).await?;
        Ok(())
    }

    pub fn get_server(&self, id: Uuid) -> Option<&Server> {
        self.servers.iter().find(|s| s.id == id)
    }

    pub fn get_server_mut(&mut self, id: Uuid) -> Option<&mut Server> {
        self.servers.iter_mut().find(|s| s.id == id)
    }

    pub fn add_server(&mut self, server: Server) {
        self.servers.push(server);
    }

    pub fn remove_server(&mut self, id: Uuid) -> bool {
        let len = self.servers.len();
        self.servers.retain(|s| s.id != id);
        self.servers.len() != len
    }
}