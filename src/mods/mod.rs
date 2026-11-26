//! Mod and plugin management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

use crate::server::{ServerType, ModLoader};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModManager {
    pub mods: Vec<ModInfo>,
    pub enabled_mods: HashMap<String, bool>,
    pub mod_directories: Vec<PathBuf>,
    pub auto_update: bool,
    pub update_channel: UpdateChannel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateChannel {
    Stable,
    Beta,
    Alpha,
}

impl Default for ModManager {
    fn default() -> Self {
        Self {
            mods: Vec::new(),
            enabled_mods: HashMap::new(),
            mod_directories: Vec::new(),
            auto_update: false,
            update_channel: UpdateChannel::Stable,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: ModLoader,
    pub minecraft_version: String,
    pub url: String,
    pub description: String,
    pub author: String,
    pub file_name: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub dependencies: Vec<ModDependency>,
    pub categories: Vec<String>,
    pub downloads: u64,
    pub follows: u64,
    pub date_created: String,
    pub date_modified: String,
    pub license: Option<String>,
    pub source_url: Option<String>,
    pub issues_url: Option<String>,
    pub wiki_url: Option<String>,
    pub donation_urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModDependency {
    pub id: String,
    pub version: String,
    pub dependency_type: DependencyType,
    pub optional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DependencyType {
    Required,
    Optional,
    Embedded,
    Incompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub url: String,
    pub description: String,
    pub author: String,
    pub file_name: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub depends: Vec<String>,
    pub soft_depends: Vec<String>,
    pub load_before: Vec<String>,
    pub load_after: Vec<String>,
    pub commands: Vec<PluginCommand>,
    pub permissions: Vec<PluginPermission>,
    pub main_class: String,
    pub api_version: String,
    pub load_order: LoadOrder,
    pub website: Option<String>,
    pub authors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginCommand {
    pub name: String,
    pub description: String,
    pub usage: String,
    pub permission: Option<String>,
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginPermission {
    pub name: String,
    pub description: String,
    pub default: PermissionDefault,
    pub children: HashMap<String, bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionDefault {
    True,
    False,
    Op,
    NotOp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoadOrder {
    Startup,
    PostWorld,
    Worldgen,
}

impl ModManager {
    pub async fn install_mod(&mut self, server_type: ServerType, version: &str, mod_info: &ModInfo) -> Result<PathBuf> {
        let mod_dir = self.get_mod_directory(server_type);
        tokio::fs::create_dir_all(&mod_dir).await?;
        
        let dest = mod_dir.join(&mod_info.file_name);
        self.download_file(&mod_info.url, &dest).await?;
        
        self.mods.push(mod_info.clone());
        self.enabled_mods.insert(mod_info.id.clone(), true);
        
        Ok(dest)
    }

    pub async fn remove_mod(&mut self, mod_id: &str) -> Result<()> {
        if let Some(mod_info) = self.mods.iter().find(|m| m.id == mod_id) {
            let mod_dir = self.get_mod_directory_for_loader(mod_info.loader);
            let file_path = mod_dir.join(&mod_info.file_name);
            if file_path.exists() {
                tokio::fs::remove_file(file_path).await?;
            }
        }
        self.mods.retain(|m| m.id != mod_id);
        self.enabled_mods.remove(mod_id);
        Ok(())
    }

    pub async fn update_mod(&mut self, mod_id: &str) -> Result<()> {
        if let Some(mod_info) = self.mods.iter().find(|m| m.id == mod_id).cloned() {
            let updated = self.fetch_latest_version(&mod_info).await?;
            self.remove_mod(mod_id).await?;
            self.install_mod(ServerType::Fabric, &mod_info.minecraft_version, &updated).await?;
        }
        Ok(())
    }

    pub fn enable_mod(&mut self, mod_id: &str) {
        self.enabled_mods.insert(mod_id.to_string(), true);
    }

    pub fn disable_mod(&mut self, mod_id: &str) {
        self.enabled_mods.insert(mod_id.to_string(), false);
    }

    pub fn is_enabled(&self, mod_id: &str) -> bool {
        self.enabled_mods.get(mod_id).copied().unwrap_or(true)
    }

    fn get_mod_directory(&self, server_type: ServerType) -> PathBuf {
        let base = dirs::home_dir().unwrap_or_default().join("Terver").join("mods");
        match server_type {
            ServerType::Fabric => base.join("fabric"),
            ServerType::Forge => base.join("forge"),
            ServerType::Quilt => base.join("quilt"),
            ServerType::NeoForge => base.join("neoforge"),
            _ => base.join("general"),
        }
    }

    fn get_mod_directory_for_loader(&self, loader: ModLoader) -> PathBuf {
        let base = dirs::home_dir().unwrap_or_default().join("Terver").join("mods");
        match loader {
            ModLoader::Fabric => base.join("fabric"),
            ModLoader::Forge => base.join("forge"),
            ModLoader::Quilt => base.join("quilt"),
            ModLoader::NeoForge => base.join("neoforge"),
        }
    }

    async fn download_file(&self, url: &str, dest: &PathBuf) -> Result<()> {
        let response = reqwest::get(url).await?;
        let bytes = response.bytes().await?;
        tokio::fs::write(dest, bytes).await?;
        Ok(())
    }

    async fn fetch_latest_version(&self, mod_info: &ModInfo) -> Result<ModInfo> {
        // Fetch from mod API (Modrinth, CurseForge, etc.)
        // Placeholder implementation
        Ok(mod_info.clone())
    }
}

pub async fn fetch_mods(server_type: &ServerType, version: &str) -> Result<Vec<ModInfo>> {
    let loader = match server_type {
        ServerType::Fabric => ModLoader::Fabric,
        ServerType::Forge => ModLoader::Forge,
        ServerType::Quilt => ModLoader::Quilt,
        ServerType::NeoForge => ModLoader::NeoForge,
        _ => return Ok(Vec::new()),
    };

    // Try Modrinth API first
    if let Ok(mods) = fetch_from_modrinth(loader, version).await {
        return Ok(mods);
    }

    // Fallback to CurseForge
    if let Ok(mods) = fetch_from_curseforge(loader, version).await {
        return Ok(mods);
    }

    Ok(Vec::new())
}

async fn fetch_from_modrinth(loader: ModLoader, version: &str) -> Result<Vec<ModInfo>> {
    let loader_str = match loader {
        ModLoader::Fabric => "fabric",
        ModLoader::Forge => "forge",
        ModLoader::Quilt => "quilt",
        ModLoader::NeoForge => "neoforge",
    };

    let url = format!(
        "https://api.modrinth.com/v2/project?query=&facets=[[\"categories:{}\",\"versions:{}\",\"loaders:{}\"]]&limit=50",
        "survival", version, loader_str
    );

    let response = reqwest::get(&url).await?;
    let json: serde_json::Value = response.json().await?;
    
    let mut mods = Vec::new();
    if let Some(hits) = json["hits"].as_array() {
        for hit in hits {
            if let Some(mod_info) = parse_modrinth_mod(hit, loader, version) {
                mods.push(mod_info);
            }
        }
    }
    
    Ok(mods)
}

fn parse_modrinth_mod(json: &serde_json::Value, loader: ModLoader, version: &str) -> Option<ModInfo> {
    Some(ModInfo {
        id: json["project_id"].as_str()?.to_string(),
        name: json["title"].as_str()?.to_string(),
        version: json["version"].as_str()?.to_string(),
        loader,
        minecraft_version: version.to_string(),
        url: format!("https://modrinth.com/mod/{}", json["slug"].as_str()?),
        description: json["description"].as_str().unwrap_or("").to_string(),
        author: json["author"].as_str().unwrap_or("Unknown").to_string(),
        file_name: format!("{}-{}.jar", json["slug"].as_str()?, json["version"].as_str()?),
        size: json["files"][0]["size"].as_u64().unwrap_or(0),
        sha256: json["files"][0]["hashes"]["sha256"].as_str().map(|s| s.to_string()),
        dependencies: Vec::new(),
        categories: json["categories"].as_array()?.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
        downloads: json["downloads"].as_u64().unwrap_or(0),
        follows: json["follows"].as_u64().unwrap_or(0),
        date_created: json["date_created"].as_str().unwrap_or("").to_string(),
        date_modified: json["date_modified"].as_str().unwrap_or("").to_string(),
        license: json["license"].as_str().map(|s| s.to_string()),
        source_url: json["source_url"].as_str().map(|s| s.to_string()),
        issues_url: json["issues_url"].as_str().map(|s| s.to_string()),
        wiki_url: json["wiki_url"].as_str().map(|s| s.to_string()),
        donation_urls: Vec::new(),
    })
}

async fn fetch_from_curseforge(loader: ModLoader, version: &str) -> Result<Vec<ModInfo>> {
    // CurseForge API requires API key
    // Placeholder implementation
    Ok(Vec::new())
}

pub async fn fetch_plugins(server_type: &ServerType, version: &str) -> Result<Vec<PluginInfo>> {
    match server_type {
        ServerType::Paper | ServerType::Spigot | ServerType::Purpur => {
            // Try SpigotMC or Hangar
            fetch_from_hangar(version).await
        }
        _ => Ok(Vec::new()),
    }
}

async fn fetch_from_hangar(version: &str) -> Result<Vec<PluginInfo>> {
    // Hangar API (PaperMC's plugin repository)
    let url = format!("https://hangar.papermc.io/api/v1/projects?platform=PAPER&versions={}", version);
    
    let response = reqwest::get(&url).await?;
    let json: serde_json::Value = response.json().await?;
    
    let mut plugins = Vec::new();
    if let Some(result) = json["result"].as_array() {
        for project in result {
            if let Some(plugin) = parse_hangar_plugin(project, version) {
                plugins.push(plugin);
            }
        }
    }
    
    Ok(plugins)
}

fn parse_hangar_plugin(json: &serde_json::Value, version: &str) -> Option<PluginInfo> {
    Some(PluginInfo {
        id: json["slug"].as_str()?.to_string(),
        name: json["name"].as_str()?.to_string(),
        version: json["versions"][0]["version"].as_str().unwrap_or("").to_string(),
        url: format!("https://hangar.papermc.io/plugins/{}/{}", json["namespace"].as_str()?, json["slug"].as_str()?),
        description: json["description"].as_str().unwrap_or("").to_string(),
        author: json["owner"]["name"].as_str().unwrap_or("Unknown").to_string(),
        file_name: format!("{}-{}.jar", json["slug"].as_str()?, json["versions"][0]["version"].as_str().unwrap_or("")),
        size: json["versions"][0]["file"]["size"].as_u64().unwrap_or(0),
        sha256: json["versions"][0]["file"]["hashes"]["sha256"].as_str().map(|s| s.to_string()),
        depends: Vec::new(),
        soft_depends: Vec::new(),
        load_before: Vec::new(),
        load_after: Vec::new(),
        commands: Vec::new(),
        permissions: Vec::new(),
        main_class: json["versions"][0]["main_class"].as_str().unwrap_or("").to_string(),
        api_version: version.to_string(),
        load_order: LoadOrder::Startup,
        website: json["website_url"].as_str().map(|s| s.to_string()),
        authors: vec![json["owner"]["name"].as_str().unwrap_or("Unknown").to_string()],
    })
}