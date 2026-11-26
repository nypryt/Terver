//! Actions that can be performed in the application

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

use crate::core::state::{AppState, FileBrowserMode, CreationStep};
use crate::mods::{ModInfo, PluginInfo};
use crate::server::{ModLoader, ServerType, ServerConfig};

#[derive(Debug, Clone)]
pub enum Action {
    // App lifecycle
    Quit,
    Refresh,
    Tick,

    // Navigation
    TabNext,
    TabPrev,
    TabSelect(usize),
    PanelNext,
    PanelPrev,
    PanelSelect(crate::core::state::ActivePanel),

    // Server management
    ServerSelectNext,
    ServerSelectPrev,
    ServerSelect(Uuid),
    ServerStart(Uuid),
    ServerStop(Uuid),
    ServerRestart(Uuid),
    ServerKill(Uuid),
    ServerCreate(ServerCreationData),
    ServerDelete(Uuid),
    ServerEdit(Uuid, ServerConfig),
    ServerDuplicate(Uuid),
    ServerOpenDir(Uuid),
    ServerOpenLogs(Uuid),
    ServerBackup(Uuid),
    ServerRestore(Uuid, PathBuf),

    // Server creation wizard
    ServerCreationStart,
    ServerCreationStep(CreationStep),
    ServerCreationSetName(String),
    ServerCreationSetType(ServerType),
    ServerCreationSetVersion(String),
    ServerCreationSetDirectory(PathBuf),
    ServerCreationSetIcon(PathBuf),
    ServerCreationSetConfig(ServerConfig),
    ServerCreationConfirm,
    ServerCreationCancel,

    // Mod management
    ModInstall(Uuid, ModInfo),
    ModUpdate(Uuid, String),
    ModRemove(Uuid, String),
    ModEnable(Uuid, String),
    ModDisable(Uuid, String),
    ModOpenDir(Uuid),
    ModRefresh(Uuid),

    // Plugin management
    PluginInstall(Uuid, PluginInfo),
    PluginUpdate(Uuid, String),
    PluginRemove(Uuid, String),
    PluginEnable(Uuid, String),
    PluginDisable(Uuid, String),
    PluginOpenDir(Uuid),

    // World management
    WorldCreate(Uuid, WorldCreationData),
    WorldDelete(Uuid, String),
    WorldRename(Uuid, String, String),
    WorldBackup(Uuid, String),
    WorldRestore(Uuid, String, PathBuf),
    WorldSetActive(Uuid, String),

    // Configuration
    ConfigEdit,
    ConfigSave,
    ConfigReset,
    ConfigLoad(PathBuf),
    ConfigExport(PathBuf),

    // Theme
    ThemeNext,
    ThemePrev,
    ThemeSelect(String),
    ThemeCustomize(ThemeCustomization),
    ThemeSave(String),
    ThemeDelete(String),

    // File browser
    FileBrowserOpen(FileBrowserMode, String),
    FileBrowserClose,
    FileBrowserNavigate(PathBuf),
    FileBrowserSelect(PathBuf),
    FileBrowserRefresh,

    // Logs
    LogFilter(String),
    LogClear,
    LogFollow(bool),
    LogSearch(String),
    LogExport(PathBuf),

    // UI
    SidebarToggle,
    SidebarResizeInc,
    SidebarResizeDec,
    SplitResize(f32),
    HelpToggle,
    SettingsToggle,
    Search(String),
    CommandPalette,

    // Notifications
    NotificationAdd(String, String, crate::core::state::NotificationLevel),
    NotificationDismiss(Uuid),
    NotificationClear,

    // Backup/Restore
    BackupCreate(Uuid),
    BackupList(Uuid),
    BackupRestore(Uuid, String),
    BackupDelete(Uuid, String),

    // Updates
    UpdateCheck,
    UpdateApply,
    UpdateCancel,

    // Custom
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCreationData {
    pub name: String,
    pub server_type: ServerType,
    pub version: String,
    pub directory: PathBuf,
    pub icon_path: Option<PathBuf>,
    pub config: ServerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldCreationData {
    pub name: String,
    pub seed: Option<String>,
    pub generator: WorldGenerator,
    pub gamemode: GameMode,
    pub difficulty: Difficulty,
    pub hardcore: bool,
    pub allow_commands: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldGenerator {
    Default,
    Flat,
    LargeBiomes,
    Amplified,
    SingleBiome,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Peaceful,
    Easy,
    Normal,
    Hard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeCustomization {
    pub name: String,
    pub base_theme: String,
    pub colors: ThemeColors,
    pub styles: ThemeStyles,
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