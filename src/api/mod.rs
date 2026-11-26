//! API clients for fetching Minecraft versions and server information

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub id: String,
    pub version_type: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
    pub sha1: String,
    pub compliance_level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDetail {
    pub id: String,
    pub asset_index: AssetIndex,
    pub assets: String,
    pub compliance_level: u32,
    pub downloads: VersionDownloads,
    pub java_version: JavaVersionInfo,
    pub libraries: Vec<Library>,
    pub main_class: String,
    pub minimum_launcher_version: u32,
    pub release_time: String,
    pub time: String,
    pub version_type: String,
    pub arguments: VersionArguments,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndex {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDownloads {
    pub client: Option<DownloadInfo>,
    pub server: Option<DownloadInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadInfo {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaVersionInfo {
    pub component: String,
    pub major_version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    pub downloads: LibraryDownloads,
    pub rules: Option<Vec<LibraryRule>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<DownloadInfo>,
    pub classifiers: HashMap<String, DownloadInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryRule {
    pub action: String,
    pub os: Option<LibraryOs>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryOs {
    pub name: String,
    pub version: Option<String>,
    pub arch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionArguments {
    pub game: Vec<Argument>,
    pub jvm: Vec<Argument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Argument {
    Simple(String),
    Complex(ComplexArgument),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplexArgument {
    pub rules: Vec<LibraryRule>,
    pub value: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerTypeInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub website: String,
    pub api_url: String,
    pub supports_plugins: bool,
    pub supports_mods: bool,
    pub recommended_java: String,
    pub versions: Vec<String>,
}

pub async fn fetch_version_manifest() -> Result<VersionManifest> {
    let url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    let response = reqwest::get(url).await?;
    let manifest: VersionManifest = response.json().await?;
    Ok(manifest)
}

pub async fn fetch_version_detail(version_id: &str) -> Result<VersionDetail> {
    let manifest = fetch_version_manifest().await?;
    if let Some(version) = manifest.versions.iter().find(|v| v.id == version_id) {
        let response = reqwest::get(&version.url).await?;
        let detail: VersionDetail = response.json().await?;
        Ok(detail)
    } else {
        Err(anyhow::anyhow!("Version not found: {}", version_id))
    }
}

pub async fn fetch_server_types() -> Result<Vec<ServerTypeInfo>> {
    let mut types = Vec::new();

    // Vanilla
    types.push(ServerTypeInfo {
        id: "vanilla".to_string(),
        name: "Vanilla".to_string(),
        description: "Official Minecraft server from Mojang".to_string(),
        website: "https://www.minecraft.net/en-us/download/server".to_string(),
        api_url: "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json".to_string(),
        supports_plugins: false,
        supports_mods: false,
        recommended_java: "Auto".to_string(),
        versions: Vec::new(),
    });

    // Paper
    if let Ok(versions) = fetch_paper_versions().await {
        types.push(ServerTypeInfo {
            id: "paper".to_string(),
            name: "Paper".to_string(),
            description: "High performance Spigot fork with additional fixes and features".to_string(),
            website: "https://papermc.io".to_string(),
            api_url: "https://api.papermc.io/v2/projects/paper".to_string(),
            supports_plugins: true,
            supports_mods: false,
            recommended_java: "21".to_string(),
            versions,
        });
    }

    // Spigot
    types.push(ServerTypeInfo {
        id: "spigot".to_string(),
        name: "Spigot".to_string(),
        description: "Modified Minecraft server with plugin support".to_string(),
        website: "https://www.spigotmc.org".to_string(),
        api_url: "https://hub.spigotmc.org/versions".to_string(),
        supports_plugins: true,
        supports_mods: false,
        recommended_java: "17".to_string(),
        versions: Vec::new(),
    });

    // Purpur
    if let Ok(versions) = fetch_purpur_versions().await {
        types.push(ServerTypeInfo {
            id: "purpur".to_string(),
            name: "Purpur".to_string(),
            description: "Paper fork with more features and customization".to_string(),
            website: "https://purpurmc.org".to_string(),
            api_url: "https://api.purpurmc.org/v2/purpur".to_string(),
            supports_plugins: true,
            supports_mods: false,
            recommended_java: "21".to_string(),
            versions,
        });
    }

    // Fabric
    if let Ok(versions) = fetch_fabric_versions().await {
        types.push(ServerTypeInfo {
            id: "fabric".to_string(),
            name: "Fabric".to_string(),
            description: "Lightweight mod loader for Minecraft".to_string(),
            website: "https://fabricmc.net".to_string(),
            api_url: "https://meta.fabricmc.net/v2/versions/game".to_string(),
            supports_plugins: false,
            supports_mods: true,
            recommended_java: "21".to_string(),
            versions,
        });
    }

    // Forge
    types.push(ServerTypeInfo {
        id: "forge".to_string(),
        name: "Forge".to_string(),
        description: "Modding API for Minecraft".to_string(),
        website: "https://files.minecraftforge.net".to_string(),
        api_url: "https://maven.minecraftforge.net".to_string(),
        supports_plugins: false,
        supports_mods: true,
        recommended_java: "21".to_string(),
        versions: Vec::new(),
    });

    // Quilt
    if let Ok(versions) = fetch_quilt_versions().await {
        types.push(ServerTypeInfo {
            id: "quilt".to_string(),
            name: "Quilt".to_string(),
            description: "Mod loader forked from Fabric".to_string(),
            website: "https://quiltmc.org".to_string(),
            api_url: "https://meta.quiltmc.org/v3/versions/game".to_string(),
            supports_plugins: false,
            supports_mods: true,
            recommended_java: "21".to_string(),
            versions,
        });
    }

    // NeoForge
    types.push(ServerTypeInfo {
        id: "neoforge".to_string(),
        name: "NeoForge".to_string(),
        description: "Community-driven Forge fork".to_string(),
        website: "https://neoforged.net".to_string(),
        api_url: "https://maven.neoforged.net".to_string(),
        supports_plugins: false,
        supports_mods: true,
        recommended_java: "21".to_string(),
        versions: Vec::new(),
    });

    // Mohist
    types.push(ServerTypeInfo {
        id: "mohist".to_string(),
        name: "Mohist".to_string(),
        description: "Forge + Paper hybrid server".to_string(),
        website: "https://mohistmc.com".to_string(),
        api_url: "https://mohistmc.com/api/v2/projects/mohist".to_string(),
        supports_plugins: true,
        supports_mods: true,
        recommended_java: "21".to_string(),
        versions: Vec::new(),
    });

    // Arclight
    types.push(ServerTypeInfo {
        id: "arclight".to_string(),
        name: "Arclight".to_string(),
        description: "Forge on Paper - hybrid server".to_string(),
        website: "https://arclight.org".to_string(),
        api_url: "https://api.arclight.org/v2/projects/arclight".to_string(),
        supports_plugins: true,
        supports_mods: true,
        recommended_java: "21".to_string(),
        versions: Vec::new(),
    });

    Ok(types)
}

async fn fetch_paper_versions() -> Result<Vec<String>> {
    let url = "https://api.papermc.io/v2/projects/paper";
    let response = reqwest::get(url).await?;
    let json: serde_json::Value = response.json().await?;
    
    if let Some(versions) = json["versions"].as_array() {
        Ok(versions.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
    } else {
        Ok(Vec::new())
    }
}

async fn fetch_purpur_versions() -> Result<Vec<String>> {
    let url = "https://api.purpurmc.org/v2/purpur";
    let response = reqwest::get(url).await?;
    let json: serde_json::Value = response.json().await?;
    
    if let Some(versions) = json["versions"].as_array() {
        Ok(versions.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
    } else {
        Ok(Vec::new())
    }
}

async fn fetch_fabric_versions() -> Result<Vec<String>> {
    let url = "https://meta.fabricmc.net/v2/versions/game";
    let response = reqwest::get(url).await?;
    let json: serde_json::Value = response.json().await?;
    
    if let Some(versions) = json.as_array() {
        Ok(versions.iter()
            .filter_map(|v| v["version"].as_str().map(|s| s.to_string()))
            .collect())
    } else {
        Ok(Vec::new())
    }
}

async fn fetch_quilt_versions() -> Result<Vec<String>> {
    let url = "https://meta.quiltmc.org/v3/versions/game";
    let response = reqwest::get(url).await?;
    let json: serde_json::Value = response.json().await?;
    
    if let Some(versions) = json.as_array() {
        Ok(versions.iter()
            .filter_map(|v| v["version"].as_str().map(|s| s.to_string()))
            .collect())
    } else {
        Ok(Vec::new())
    }
}

pub async fn get_server_download_url(server_type: &str, version: &str) -> Result<String> {
    match server_type {
        "vanilla" => {
            let manifest = fetch_version_manifest().await?;
            if let Some(v) = manifest.versions.iter().find(|v| v.id == version) {
                let detail = fetch_version_detail(version).await?;
                if let Some(server) = detail.downloads.server {
                    return Ok(server.url);
                }
            }
            Err(anyhow::anyhow!("Vanilla server not found for version {}", version))
        }
        "paper" => {
            Ok(format!("https://api.papermc.io/v2/projects/paper/versions/{}/builds/latest/downloads/paper-{}-latest.jar", version, version))
        }
        "purpur" => {
            Ok(format!("https://api.purpurmc.org/v2/purpur/{}/latest/download", version))
        }
        "fabric" => {
            // Fabric requires installer
            Ok(format!("https://meta.fabricmc.net/v2/versions/loader/{}/latest/profile/json", version))
        }
        "forge" => {
            Ok(format!("https://maven.minecraftforge.net/net/minecraftforge/forge/{}/latest/forge-{}-latest-installer.jar", version, version))
        }
        "quilt" => {
            Ok(format!("https://meta.quiltmc.org/v3/versions/loader/{}/latest/profile/json", version))
        }
        "neoforge" => {
            Ok(format!("https://maven.neoforged.net/releases/net/neoforged/neoforge/{}/latest/neoforge-{}-latest-installer.jar", version, version))
        }
        "mohist" => {
            Ok(format!("https://mohistmc.com/api/v2/projects/mohist/versions/{}/builds/latest/downloads/mohist-{}-latest.jar", version, version))
        }
        "arclight" => {
            Ok(format!("https://api.arclight.org/v2/projects/arclight/versions/{}/builds/latest/downloads/arclight-{}-latest.jar", version, version))
        }
        _ => Err(anyhow::anyhow!("Unknown server type: {}", server_type)),
    }
}