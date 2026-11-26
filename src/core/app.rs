//! Main application logic

use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

use crate::config::Config;
use crate::core::state::{AppState, UIState, ActivePanel, FileBrowserState, FileBrowserMode, FileEntry, ServerCreationState, CreationStep, Notification, NotificationLevel};
use crate::core::events::{Event, KeyAction};
use crate::core::actions::Action;
use crate::server::{Server, ServerType, ServerStatus, ServerConfig, JavaVersion};
use crate::mods::{ModManager, ModInfo};
use crate::server::ModLoader;
use crate::theme::Theme;
use crate::api::{VersionManifest, ServerTypeInfo};

pub struct App {
    state: Arc<RwLock<AppState>>,
    event_tx: mpsc::UnboundedSender<Event>,
    event_rx: mpsc::UnboundedReceiver<Event>,
    action_tx: mpsc::UnboundedSender<Action>,
    action_rx: mpsc::UnboundedReceiver<Action>,
    server_handles: HashMap<Uuid, tokio::process::Child>,
    log_buffers: HashMap<Uuid, Vec<String>>,
    version_manifest: Option<VersionManifest>,
    server_types: Vec<ServerTypeInfo>,
}

impl App {
    pub async fn new(config: Config) -> Result<Self> {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let (action_tx, action_rx) = mpsc::unbounded_channel();

        let mut app = Self {
            state: Arc::new(RwLock::new(AppState {
                config: config.clone(),
                theme: Theme::load(&config.theme).await.unwrap_or_default(),
                ..Default::default()
            })),
            event_tx,
            event_rx,
            action_tx,
            action_rx,
            server_handles: HashMap::new(),
            log_buffers: HashMap::new(),
            version_manifest: None,
            server_types: Vec::new(),
        };

        // Load servers from config
        app.load_servers().await?;

        // Fetch version manifest and server types
        app.refresh_version_data().await?;

        // Start event loop
        app.start_event_loop().await;

        Ok(app)
    }

    async fn load_servers(&mut self) -> Result<()> {
        let servers = self.state.read().await.config.servers.clone();
        let mut state = self.state.write().await;
        for server in servers {
            state.servers.insert(server.id, server);
        }
        Ok(())
    }

    async fn refresh_version_data(&mut self) -> Result<()> {
        // Fetch Minecraft version manifest
        if let Ok(manifest) = crate::api::fetch_version_manifest().await {
            self.version_manifest = Some(manifest);
        }

        // Fetch server type info
        if let Ok(types) = crate::api::fetch_server_types().await {
            self.server_types = types;
        }

        Ok(())
    }

    async fn start_event_loop(&self) {
        let event_tx = self.event_tx.clone();
        let state = self.state.clone();

        // Tick event every 100ms
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
            loop {
                interval.tick().await;
                if event_tx.send(Event::Tick).is_err() {
                    break;
                }
            }
        });

        // Crossterm event reader
        let event_tx = self.event_tx.clone();
        tokio::spawn(async move {
            use crossterm::event::{Event as CrosstermEvent, EventStream};
            use futures::StreamExt;
            let mut reader = EventStream::new();
            while let Some(event) = reader.next().await {
                match event {
                    Ok(CrosstermEvent::Key(key)) => {
                        if event_tx.send(Event::Key(key)).is_err() {
                            break;
                        }
                    }
                    Ok(CrosstermEvent::Mouse(mouse)) => {
                        if event_tx.send(Event::Mouse(mouse)).is_err() {
                            break;
                        }
                    }
                    Ok(CrosstermEvent::Resize(w, h)) => {
                        if event_tx.send(Event::Resize(w, h)).is_err() {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        });
    }

    pub async fn handle_event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Key(key) => {
                if let Some(action) = KeyAction::from_key_event(key) {
                    self.handle_action(action).await?;
                }
            }
            Event::Mouse(_) => {
                // Handle mouse events
            }
            Event::Resize(w, h) => {
                // Handle resize
            }
            Event::Tick => {
                self.tick().await?;
            }
            Event::ServerOutput(id, output) => {
                self.handle_server_output(id, output).await?;
            }
            Event::ServerStatusChanged(id, status) => {
                self.handle_server_status_changed(id, status).await?;
            }
            Event::ServerStarted(id) => {
                self.handle_server_started(id).await?;
            }
            Event::ServerStopped(id) => {
                self.handle_server_stopped(id).await?;
            }
            Event::ServerError(id, error) => {
                self.handle_server_error(id, error).await?;
            }
            Event::FileBrowserUpdate(entries) => {
                self.handle_file_browser_update(entries).await?;
            }
            Event::ModListUpdate(mods) => {
                self.handle_mod_list_update(mods).await?;
            }
            Event::VersionListUpdate(versions) => {
                self.handle_version_list_update(versions).await?;
            }
            Event::Notification(notification) => {
                self.state.write().await.add_notification(notification.title, notification.message, notification.level);
            }
            Event::Custom(cmd) => {
                self.handle_custom_command(cmd).await?;
            }
            Event::Quit => {
                self.shutdown().await?;
            }
        }
        Ok(())
    }

    async fn handle_action(&mut self, action: KeyAction) -> Result<()> {
        use KeyAction::*;
        match action {
            Quit => {
                self.shutdown().await?;
            }
            Help => {
                self.toggle_help().await;
            }
            TabNext => {
                self.next_tab().await;
            }
            TabPrev => {
                self.prev_tab().await;
            }
            TabSelect(idx) => {
                self.select_tab(idx).await;
            }
            PanelNext => {
                self.next_panel().await;
            }
            PanelPrev => {
                self.prev_panel().await;
            }
            PanelSelect(panel) => {
                self.select_panel(panel).await;
            }
            ServerSelectNext => {
                self.select_next_server().await;
            }
            ServerSelectPrev => {
                self.select_prev_server().await;
            }
            ServerStart => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.start_server(id).await?;
                }
            }
            ServerStop => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.stop_server(id).await?;
                }
            }
            ServerRestart => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.restart_server(id).await?;
                }
            }
            ServerKill => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.kill_server(id).await?;
                }
            }
            ServerCreate => {
                self.open_server_creator().await;
            }
            ServerDelete => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.delete_server(id).await?;
                }
            }
            ServerEdit => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.edit_server(id).await?;
                }
            }
            ServerDuplicate => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.duplicate_server(id).await?;
                }
            }
            ServerOpenDir => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.open_server_dir(id).await?;
                }
            }
            ServerOpenLogs => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.open_server_logs(id).await?;
                }
            }
            ServerBackup => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.backup_server(id).await?;
                }
            }
            ServerRestore => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.show_restore_dialog(id).await?;
                }
            }
            ModInstall => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.open_mod_browser(id).await?;
                }
            }
            ModUpdate => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.update_mods(id).await?;
                }
            }
            ModRemove => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.remove_mod_dialog(id).await?;
                }
            }
            ModEnable => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.enable_mod_dialog(id).await?;
                }
            }
            ModDisable => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.disable_mod_dialog(id).await?;
                }
            }
            ModOpenDir => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.open_mods_dir(id).await?;
                }
            }
            ConfigEdit => {
                self.open_config_editor().await;
            }
            ConfigSave => {
                self.save_config().await?;
            }
            ConfigReset => {
                self.reset_config().await?;
            }
            ThemeNext => {
                self.next_theme().await;
            }
            ThemePrev => {
                self.prev_theme().await;
            }
            ThemeSelect => {
                self.open_theme_selector().await;
            }
            FileBrowserOpen(mode, target) => {
                self.open_file_browser(mode, target).await?;
            }
            FileBrowserClose => {
                self.close_file_browser().await;
            }
            FileBrowserUp => {
                self.file_browser_up().await;
            }
            FileBrowserDown => {
                self.file_browser_down().await;
            }
            FileBrowserEnter => {
                self.file_browser_enter().await?;
            }
            FileBrowserBack => {
                self.file_browser_back().await?;
            }
            FileBrowserSelect => {
                self.file_browser_select().await?;
            }
            LogFilter => {
                self.open_log_filter().await;
            }
            LogClear => {
                self.clear_logs().await;
            }
            LogFollow => {
                self.toggle_log_follow().await;
            }
            LogSearch => {
                self.open_log_search().await;
            }
            SplitResizeLeft => {
                self.resize_split(-0.05).await;
            }
            SplitResizeRight => {
                self.resize_split(0.05).await;
            }
            SplitResizeUp => {
                self.resize_sidebar(-5).await;
            }
            SplitResizeDown => {
                self.resize_sidebar(5).await;
            }
            SidebarToggle => {
                self.toggle_sidebar().await;
            }
            SidebarResizeInc => {
                self.resize_sidebar(5).await;
            }
            SidebarResizeDec => {
                self.resize_sidebar(-5).await;
            }
            Search => {
                self.open_search().await;
            }
            CommandPalette => {
                self.open_command_palette().await;
            }
            Refresh => {
                self.refresh_all().await?;
            }
            Backup => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.backup_server(id).await?;
                }
            }
            Restore => {
                let id = { self.state.read().await.selected_server };
                if let Some(id) = id {
                    self.show_restore_dialog(id).await?;
                }
            }
            UpdateCheck => {
                self.check_updates().await?;
            }
            UpdateApply => {
                self.apply_updates().await?;
            }
        }
        Ok(())
    }

    async fn tick(&mut self) -> Result<()> {
        // Update server statuses
        // Process log buffers
        // Check for completed processes
        Ok(())
    }

    async fn handle_server_output(&mut self, id: Uuid, output: String) -> Result<()> {
        self.log_buffers.entry(id).or_default().push(output);
        if let Some(server) = self.state.write().await.servers.get_mut(&id) {
            server.last_output = Some(chrono::Local::now());
        }
        Ok(())
    }

    async fn handle_server_status_changed(&mut self, id: Uuid, status: ServerStatus) -> Result<()> {
        if let Some(server) = self.state.write().await.servers.get_mut(&id) {
            server.status = status;
        }
        Ok(())
    }

    async fn handle_server_started(&mut self, id: Uuid) -> Result<()> {
        self.state.write().await.add_notification(
            "Server Started".to_string(),
            format!("Server {} is now running", id),
            NotificationLevel::Success,
        );
        Ok(())
    }

    async fn handle_server_stopped(&mut self, id: Uuid) -> Result<()> {
        self.state.write().await.add_notification(
            "Server Stopped".to_string(),
            format!("Server {} has stopped", id),
            NotificationLevel::Info,
        );
        Ok(())
    }

    async fn handle_server_error(&mut self, id: Uuid, error: String) -> Result<()> {
        self.state.write().await.add_notification(
            "Server Error".to_string(),
            format!("Server {}: {}", id, error),
            NotificationLevel::Error,
        );
        Ok(())
    }

    async fn handle_file_browser_update(&mut self, entries: Vec<FileEntry>) -> Result<()> {
        if let Some(browser) = self.state.write().await.file_browser.as_mut() {
            browser.entries = entries;
        }
        Ok(())
    }

    async fn handle_mod_list_update(&mut self, mods: Vec<ModInfo>) -> Result<()> {
        self.state.write().await.mod_manager.mods = mods;
        Ok(())
    }

    async fn handle_version_list_update(&mut self, versions: Vec<String>) -> Result<()> {
        if let Some(creation) = self.state.write().await.server_creation.as_mut() {
            creation.available_versions = versions;
        }
        Ok(())
    }

    async fn handle_custom_command(&mut self, cmd: String) -> Result<()> {
        // Handle custom commands
        Ok(())
    }

    // Helper methods for UI state management
    async fn toggle_help(&mut self) {
        self.state.write().await.ui_state.show_help = !self.state.read().await.ui_state.show_help;
    }

    async fn next_tab(&mut self) {
        let mut state = self.state.write().await;
        state.current_tab = (state.current_tab + 1) % 9;
    }

    async fn prev_tab(&mut self) {
        let mut state = self.state.write().await;
        state.current_tab = if state.current_tab == 0 { 8 } else { state.current_tab - 1 };
    }

    async fn select_tab(&mut self, idx: usize) {
        if idx < 9 {
            self.state.write().await.current_tab = idx;
        }
    }

    async fn next_panel(&mut self) {
        let mut state = self.state.write().await;
        let panels = [
            ActivePanel::ServerList,
            ActivePanel::ServerDetails,
            ActivePanel::Console,
            ActivePanel::Mods,
            ActivePanel::Plugins,
            ActivePanel::Worlds,
            ActivePanel::Settings,
        ];
        let current = state.ui_state.active_panel;
        if let Some(pos) = panels.iter().position(|&p| p == current) {
            state.ui_state.active_panel = panels[(pos + 1) % panels.len()];
        }
    }

    async fn prev_panel(&mut self) {
        let mut state = self.state.write().await;
        let panels = [
            ActivePanel::ServerList,
            ActivePanel::ServerDetails,
            ActivePanel::Console,
            ActivePanel::Mods,
            ActivePanel::Plugins,
            ActivePanel::Worlds,
            ActivePanel::Settings,
        ];
        let current = state.ui_state.active_panel;
        if let Some(pos) = panels.iter().position(|&p| p == current) {
            state.ui_state.active_panel = panels[if pos == 0 { panels.len() - 1 } else { pos - 1 }];
        }
    }

    async fn select_panel(&mut self, panel: ActivePanel) {
        self.state.write().await.ui_state.active_panel = panel;
    }

    async fn select_next_server(&mut self) {
        self.state.write().await.select_next_server();
    }

    async fn select_prev_server(&mut self) {
        self.state.write().await.select_prev_server();
    }

    // Server management
    async fn start_server(&mut self, id: Uuid) -> Result<()> {
        let server = {
            let state = self.state.read().await;
            state.servers.get(&id).cloned()
        };
        if let Some(server) = server {
            crate::server::start_server(server, self.event_tx.clone()).await?;
        }
        Ok(())
    }

    async fn stop_server(&mut self, id: Uuid) -> Result<()> {
        crate::server::stop_server(id, self.event_tx.clone()).await?;
        Ok(())
    }

    async fn restart_server(&mut self, id: Uuid) -> Result<()> {
        self.stop_server(id).await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        self.start_server(id).await?;
        Ok(())
    }

    async fn kill_server(&mut self, id: Uuid) -> Result<()> {
        crate::server::kill_server(id, self.event_tx.clone()).await?;
        Ok(())
    }

    async fn delete_server(&mut self, id: Uuid) -> Result<()> {
        self.state.write().await.servers.remove(&id);
        self.state.write().await.selected_server = None;
        self.save_servers().await?;
        Ok(())
    }

    async fn edit_server(&mut self, id: Uuid) -> Result<()> {
        // Open server editor
        Ok(())
    }

    async fn duplicate_server(&mut self, id: Uuid) -> Result<()> {
        let server = {
            let state = self.state.read().await;
            state.servers.get(&id).cloned()
        };
        if let Some(mut server) = server {
            server.id = Uuid::new_v4();
            server.name = format!("{} (Copy)", server.name);
            self.state.write().await.servers.insert(server.id, server.clone());
            self.save_servers().await?;
        }
        Ok(())
    }

    async fn open_server_dir(&mut self, id: Uuid) -> Result<()> {
        let dir = {
            let state = self.state.read().await;
            state.servers.get(&id).map(|s| s.directory.clone())
        };
        if let Some(dir) = dir {
            #[cfg(target_os = "windows")]
            std::process::Command::new("explorer").arg(&dir).spawn()?;
            #[cfg(target_os = "macos")]
            std::process::Command::new("open").arg(&dir).spawn()?;
            #[cfg(target_os = "linux")]
            std::process::Command::new("xdg-open").arg(&dir).spawn()?;
        }
        Ok(())
    }

    async fn open_server_logs(&mut self, id: Uuid) -> Result<()> {
        self.state.write().await.ui_state.show_logs = true;
        self.state.write().await.ui_state.active_panel = ActivePanel::Console;
        Ok(())
    }

    async fn backup_server(&mut self, id: Uuid) -> Result<()> {
        crate::server::backup_server(id).await?;
        self.state.write().await.add_notification(
            "Backup Created".to_string(),
            "Server backup completed successfully".to_string(),
            NotificationLevel::Success,
        );
        Ok(())
    }

    async fn show_restore_dialog(&mut self, id: Uuid) -> Result<()> {
        // Show restore dialog
        Ok(())
    }

    // Server creation
    async fn open_server_creator(&mut self) {
        let versions = self.get_available_versions().await;
        self.state.write().await.server_creation = Some(ServerCreationState {
            step: CreationStep::Name,
            name: String::new(),
            server_type: ServerType::Vanilla,
            version: versions.first().cloned().unwrap_or_default(),
            directory: dirs::home_dir().unwrap_or_default().join("Terver").join("servers"),
            icon_path: None,
            config: ServerConfig::default(),
            available_versions: versions,
            selected_version_index: 0,
        });
        self.state.write().await.ui_state.show_server_creator = true;
    }

    async fn get_available_versions(&self) -> Vec<String> {
        if let Some(manifest) = &self.version_manifest {
            manifest.versions.iter()
                .filter(|v| v.version_type == "release")
                .map(|v| v.id.clone())
                .collect()
        } else {
            vec!["1.21.4".to_string(), "1.21.3".to_string(), "1.21.2".to_string()]
        }
    }

    // Mod management
    async fn open_mod_browser(&mut self, id: Uuid) -> Result<()> {
        self.state.write().await.ui_state.show_mod_manager = true;
        self.state.write().await.ui_state.active_panel = ActivePanel::Mods;
        // Fetch mods for server type
        if let Some(server) = self.state.read().await.servers.get(&id) {
            let mods = crate::mods::fetch_mods(&server.server_type, &server.version).await?;
            self.state.write().await.mod_manager.mods = mods;
        }
        Ok(())
    }

    async fn update_mods(&mut self, id: Uuid) -> Result<()> {
        // Update mods
        Ok(())
    }

    async fn remove_mod_dialog(&mut self, id: Uuid) -> Result<()> {
        Ok(())
    }

    async fn enable_mod_dialog(&mut self, id: Uuid) -> Result<()> {
        Ok(())
    }

    async fn disable_mod_dialog(&mut self, id: Uuid) -> Result<()> {
        Ok(())
    }

    async fn open_mods_dir(&mut self, id: Uuid) -> Result<()> {
        let dir = {
            let state = self.state.read().await;
            state.servers.get(&id).map(|s| s.directory.join("mods"))
        };
        if let Some(dir) = dir {
            #[cfg(target_os = "windows")]
            std::process::Command::new("explorer").arg(&dir).spawn()?;
            #[cfg(target_os = "macos")]
            std::process::Command::new("open").arg(&dir).spawn()?;
            #[cfg(target_os = "linux")]
            std::process::Command::new("xdg-open").arg(&dir).spawn()?;
        }
        Ok(())
    }

    // Config
    async fn open_config_editor(&mut self) {
        self.state.write().await.ui_state.show_settings = true;
        self.state.write().await.ui_state.active_panel = ActivePanel::Settings;
    }

    async fn save_config(&mut self) -> Result<()> {
        let state = self.state.read().await;
        state.config.save().await?;
        self.state.write().await.add_notification(
            "Config Saved".to_string(),
            "Configuration saved successfully".to_string(),
            NotificationLevel::Success,
        );
        Ok(())
    }

    async fn reset_config(&mut self) -> Result<()> {
        let mut state = self.state.write().await;
        state.config = Config::default();
        state.config.save().await?;
        state.add_notification(
            "Config Reset".to_string(),
            "Configuration reset to defaults".to_string(),
            NotificationLevel::Warning,
        );
        Ok(())
    }

    // Theme
    async fn next_theme(&mut self) {
        // Cycle to next theme
    }

    async fn prev_theme(&mut self) {
        // Cycle to previous theme
    }

    async fn open_theme_selector(&mut self) {
        self.state.write().await.ui_state.show_theme_selector = true;
    }

    // File browser
    async fn open_file_browser(&mut self, mode: FileBrowserMode, target: String) -> Result<()> {
        let home = dirs::home_dir().unwrap_or_default();
        let entries = Self::read_directory(&home).await?;
        self.state.write().await.file_browser = Some(FileBrowserState {
            current_path: home,
            selected_index: 0,
            entries,
            mode,
            target_field: if target.is_empty() { None } else { Some(target) },
        });
        self.state.write().await.ui_state.show_file_browser = true;
        Ok(())
    }

    async fn close_file_browser(&mut self) {
        self.state.write().await.file_browser = None;
        self.state.write().await.ui_state.show_file_browser = false;
    }

    async fn file_browser_up(&mut self) {
        let mut state = self.state.write().await;
        if let Some(browser) = state.file_browser.as_mut() {
            if browser.selected_index > 0 {
                browser.selected_index -= 1;
            }
        }
    }

    async fn file_browser_down(&mut self) {
        let mut state = self.state.write().await;
        if let Some(browser) = state.file_browser.as_mut() {
            if browser.selected_index + 1 < browser.entries.len() {
                browser.selected_index += 1;
            }
        }
    }

    async fn file_browser_enter(&mut self) -> Result<()> {
        let (path, is_dir) = {
            let state = self.state.read().await;
            if let Some(browser) = &state.file_browser {
                if let Some(entry) = browser.entries.get(browser.selected_index) {
                    (entry.path.clone(), entry.is_dir)
                } else {
                    return Ok(());
                }
            } else {
                return Ok(());
            }
        };

        if is_dir {
            let entries = Self::read_directory(&path).await?;
            self.state.write().await.file_browser.as_mut().map(|b| {
                b.current_path = path;
                b.entries = entries;
                b.selected_index = 0;
            });
        } else {
            self.file_browser_select().await?;
        }
        Ok(())
    }

    async fn file_browser_back(&mut self) -> Result<()> {
        let parent = {
            let state = self.state.read().await;
            if let Some(browser) = &state.file_browser {
                browser.current_path.parent().map(|p| p.to_path_buf())
            } else {
                None
            }
        };

        if let Some(parent) = parent {
            let entries = Self::read_directory(&parent).await?;
            self.state.write().await.file_browser.as_mut().map(|b| {
                b.current_path = parent;
                b.entries = entries;
                b.selected_index = 0;
            });
        }
        Ok(())
    }

    async fn file_browser_select(&mut self) -> Result<()> {
        let (path, mode, target) = {
            let state = self.state.read().await;
            if let Some(browser) = &state.file_browser {
                if let Some(entry) = browser.entries.get(browser.selected_index) {
                    (entry.path.clone(), browser.mode, browser.target_field.clone())
                } else {
                    return Ok(());
                }
            } else {
                return Ok(());
            }
        };

        // Apply the selected path to the target field
        if let Some(target_field) = target {
            self.apply_file_browser_selection(&target_field, path).await?;
        }

        self.close_file_browser().await;
        Ok(())
    }

    async fn apply_file_browser_selection(&mut self, field: &str, path: PathBuf) -> Result<()> {
        let mut state = self.state.write().await;
        match field {
            "server_directory" => {
                if let Some(creation) = state.server_creation.as_mut() {
                    creation.directory = path;
                }
            }
            "server_icon" => {
                if let Some(creation) = state.server_creation.as_mut() {
                    creation.icon_path = Some(path);
                }
            }
            "config_directory" => {
                state.config.servers_directory = path;
            }
            _ => {}
        }
        Ok(())
    }

    async fn read_directory(path: &PathBuf) -> Result<Vec<FileEntry>> {
        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(path).await?;
        while let Some(entry) = dir.next_entry().await? {
            let metadata = entry.metadata().await?;
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = metadata.is_dir();
            let size = if metadata.is_file() { Some(metadata.len()) } else { None };
            let modified = metadata.modified().ok().map(|t| chrono::DateTime::<chrono::Local>::from(t));
            entries.push(FileEntry {
                name,
                path: entry.path(),
                is_dir,
                size,
                modified,
            });
        }
        entries.sort_by(|a, b| {
            match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.cmp(&b.name),
            }
        });
        Ok(entries)
    }

    // Logs
    async fn open_log_filter(&mut self) {
        // Open log filter dialog
    }

    async fn clear_logs(&mut self) {
        if let Some(id) = self.state.read().await.selected_server {
            self.log_buffers.remove(&id);
        }
    }

    async fn toggle_log_follow(&mut self) {
        // Toggle log follow
    }

    async fn open_log_search(&mut self) {
        // Open log search
    }

    // UI
    async fn resize_split(&mut self, delta: f32) {
        let mut state = self.state.write().await;
        state.ui_state.split_ratio = (state.ui_state.split_ratio + delta).clamp(0.2, 0.8);
    }

    async fn resize_sidebar(&mut self, delta: i16) {
        let mut state = self.state.write().await;
        state.ui_state.sidebar_width = (state.ui_state.sidebar_width as i16 + delta).clamp(20, 80) as u16;
    }

    async fn toggle_sidebar(&mut self) {
        let mut state = self.state.write().await;
        state.ui_state.sidebar_width = if state.ui_state.sidebar_width > 20 { 0 } else { 40 };
    }

    async fn open_search(&mut self) {
        // Open search dialog
    }

    async fn open_command_palette(&mut self) {
        // Open command palette
    }

    async fn refresh_all(&mut self) -> Result<()> {
        self.refresh_version_data().await?;
        self.load_servers().await?;
        self.state.write().await.add_notification(
            "Refreshed".to_string(),
            "All data refreshed".to_string(),
            NotificationLevel::Info,
        );
        Ok(())
    }

    async fn check_updates(&mut self) -> Result<()> {
        // Check for updates
        Ok(())
    }

    async fn apply_updates(&mut self) -> Result<()> {
        // Apply updates
        Ok(())
    }

    async fn save_servers(&self) -> Result<()> {
        let mut state = self.state.write().await;
        let servers: Vec<Server> = state.servers.values().cloned().collect();
        state.config.servers = servers;
        state.config.save().await?;
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        // Stop all servers
        for id in self.server_handles.keys().cloned().collect::<Vec<_>>() {
            self.kill_server(id).await?;
        }
        self.save_servers().await?;
        Ok(())
    }

    pub async fn start_server_headless(&mut self, server_name: &str) -> Result<()> {
        let id = {
            let state = self.state.read().await;
            state.servers.values()
                .find(|s| s.name == server_name)
                .map(|s| s.id)
        };
        if let Some(id) = id {
            self.start_server(id).await?;
            // Wait for server to stop
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                let state = self.state.read().await;
                if let Some(server) = state.servers.get(&id) {
                    if server.status == ServerStatus::Stopped {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        Ok(())
    }

    pub fn state(&self) -> Arc<RwLock<AppState>> {
        self.state.clone()
    }

    pub fn event_tx(&self) -> mpsc::UnboundedSender<Event> {
        self.event_tx.clone()
    }

    pub fn event_rx(&mut self) -> &mut mpsc::UnboundedReceiver<Event> {
        &mut self.event_rx
    }

    pub fn version_manifest(&self) -> Option<&VersionManifest> {
        self.version_manifest.as_ref()
    }

    pub fn server_types(&self) -> &[ServerTypeInfo] {
        &self.server_types
    }

    pub fn log_buffer(&self, id: Uuid) -> Option<Vec<String>> {
        self.log_buffers.get(&id).cloned()
    }
}