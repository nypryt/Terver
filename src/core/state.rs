//! Application state management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::config::Config;
use crate::server::{Server, ServerType, ServerStatus, ServerConfig};
use crate::mods::{ModManager, ModInfo};
use crate::theme::Theme;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub servers: HashMap<Uuid, Server>,
    pub selected_server: Option<Uuid>,
    pub current_tab: usize,
    pub theme: Theme,
    pub config: Config,
    pub mod_manager: ModManager,
    pub ui_state: UIState,
    pub notifications: Vec<Notification>,
    pub file_browser: Option<FileBrowserState>,
    pub server_creation: Option<ServerCreationState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIState {
    pub show_help: bool,
    pub show_logs: bool,
    pub show_settings: bool,
    pub show_file_browser: bool,
    pub show_server_creator: bool,
    pub show_mod_manager: bool,
    pub show_theme_selector: bool,
    pub active_panel: ActivePanel,
    pub log_filter: String,
    pub sidebar_width: u16,
    pub split_ratio: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivePanel {
    ServerList,
    ServerDetails,
    Console,
    Mods,
    Plugins,
    Worlds,
    Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub title: String,
    pub message: String,
    pub level: NotificationLevel,
    pub timestamp: chrono::DateTime<chrono::Local>,
    pub dismissible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileBrowserState {
    pub current_path: PathBuf,
    pub selected_index: usize,
    pub entries: Vec<FileEntry>,
    pub mode: FileBrowserMode,
    pub target_field: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileBrowserMode {
    SelectDirectory,
    SelectFile,
    SelectImage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub modified: Option<chrono::DateTime<chrono::Local>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCreationState {
    pub step: CreationStep,
    pub name: String,
    pub server_type: ServerType,
    pub version: String,
    pub directory: PathBuf,
    pub icon_path: Option<PathBuf>,
    pub config: ServerConfig,
    pub available_versions: Vec<String>,
    pub selected_version_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreationStep {
    Name,
    Type,
    Version,
    Directory,
    Icon,
    Config,
    Confirm,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            servers: HashMap::new(),
            selected_server: None,
            current_tab: 0,
            theme: Theme::default(),
            config: Config::default(),
            mod_manager: ModManager::default(),
            ui_state: UIState::default(),
            notifications: Vec::new(),
            file_browser: None,
            server_creation: None,
        }
    }
}

impl Default for UIState {
    fn default() -> Self {
        Self {
            show_help: false,
            show_logs: true,
            show_settings: false,
            show_file_browser: false,
            show_server_creator: false,
            show_mod_manager: false,
            show_theme_selector: false,
            active_panel: ActivePanel::ServerList,
            log_filter: String::new(),
            sidebar_width: 40,
            split_ratio: 0.6,
        }
    }
}

impl AppState {
    pub fn add_notification(&mut self, title: String, message: String, level: NotificationLevel) {
        let notification = Notification {
            id: Uuid::new_v4(),
            title,
            message,
            level,
            timestamp: chrono::Local::now(),
            dismissible: true,
        };
        self.notifications.push(notification);
        if self.notifications.len() > 50 {
            self.notifications.remove(0);
        }
    }

    pub fn dismiss_notification(&mut self, id: Uuid) {
        self.notifications.retain(|n| n.id != id);
    }

    pub fn get_selected_server(&self) -> Option<&Server> {
        self.selected_server.and_then(|id| self.servers.get(&id))
    }

    pub fn get_selected_server_mut(&mut self) -> Option<&mut Server> {
        if let Some(id) = self.selected_server {
            self.servers.get_mut(&id)
        } else {
            None
        }
    }

    pub fn select_server(&mut self, id: Uuid) {
        self.selected_server = Some(id);
    }

    pub fn select_next_server(&mut self) {
        let ids: Vec<Uuid> = self.servers.keys().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let current_index = self.selected_server
            .and_then(|id| ids.iter().position(|&x| x == id))
            .unwrap_or(0);
        let next_index = (current_index + 1) % ids.len();
        self.selected_server = Some(ids[next_index]);
    }

    pub fn select_prev_server(&mut self) {
        let ids: Vec<Uuid> = self.servers.keys().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let current_index = self.selected_server
            .and_then(|id| ids.iter().position(|&x| x == id))
            .unwrap_or(0);
        let prev_index = if current_index == 0 { ids.len() - 1 } else { current_index - 1 };
        self.selected_server = Some(ids[prev_index]);
    }
}