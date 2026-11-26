//! Utility functions

use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;

pub fn find_java(java_version: Option<crate::server::JavaVersion>) -> Result<PathBuf> {
    // Try to find Java in standard locations
    let java_home = std::env::var("JAVA_HOME").ok().map(PathBuf::from);
    
    if let Some(java_home) = java_home {
        let java_exe = java_home.join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
        if java_exe.exists() {
            return Ok(java_exe);
        }
    }

    // Try common installation paths
    let common_paths = if cfg!(windows) {
        vec![
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\Program Files (x86)\Java"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\Microsoft\jdk"),
            PathBuf::from(r"C:\Program Files\Amazon Corretto"),
            PathBuf::from(r"C:\Program Files\BellSoft\LibericaJDK"),
        ]
    } else {
        vec![
            PathBuf::from("/usr/lib/jvm"),
            PathBuf::from("/usr/java"),
            PathBuf::from("/Library/Java/JavaVirtualMachines"),
            PathBuf::from("/opt/java"),
        ]
    };

    for base_path in common_paths {
        if base_path.exists() {
            if let Ok(entries) = std::fs::read_dir(&base_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let java_exe = path.join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
                        if java_exe.exists() {
                            // Check version if specified
                            if let Some(required) = java_version {
                                if check_java_version(&java_exe, required)? {
                                    return Ok(java_exe);
                                }
                            } else {
                                return Ok(java_exe);
                            }
                        }
                    }
                }
            }
        }
    }

    // Fallback to system PATH
    let java_exe = if cfg!(windows) { "java.exe" } else { "java" };
    if let Ok(output) = Command::new("where").arg(java_exe).output() {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout);
            if let Some(first) = path.lines().next() {
                return Ok(PathBuf::from(first.trim()));
            }
        }
    }

    Err(anyhow::anyhow!("Java not found. Please install Java or set JAVA_HOME"))
}

fn check_java_version(java_exe: &PathBuf, required: crate::server::JavaVersion) -> Result<bool> {
    let output = Command::new(java_exe)
        .arg("-version")
        .output()?;
    
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version_line = stderr.lines().next().unwrap_or("");
    
    // Parse version like "openjdk version "21.0.1" 2023-10-17"
    if let Some(start) = version_line.find('"') {
        if let Some(end) = version_line[start+1..].find('"') {
            let version_str = &version_line[start+1..start+1+end];
            let major = version_str.split('.').next().unwrap_or("").parse::<u32>().unwrap_or(0);
            
            let required_major = match required {
                crate::server::JavaVersion::Java8 => 8,
                crate::server::JavaVersion::Java11 => 11,
                crate::server::JavaVersion::Java16 => 16,
                crate::server::JavaVersion::Java17 => 17,
                crate::server::JavaVersion::Java21 => 21,
                crate::server::JavaVersion::Java22 => 22,
                crate::server::JavaVersion::Java23 => 23,
                crate::server::JavaVersion::Auto => return Ok(true),
            };
            
            return Ok(major >= required_major);
        }
    }
    
    Ok(false)
}

pub fn get_available_memory() -> Result<u64> {
    #[cfg(target_os = "linux")]
    {
        let content = std::fs::read_to_string("/proc/meminfo")?;
        for line in content.lines() {
            if line.starts_with("MemAvailable:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return Ok(parts[1].parse::<u64>()? * 1024); // Convert KB to bytes
                }
            }
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        use std::mem;
        use windows_sys::Win32::System::SystemInformation::GlobalMemoryStatusEx;
        use windows_sys::Win32::System::SystemInformation::MEMORYSTATUSEX;
        
        let mut mem_info: MEMORYSTATUSEX = unsafe { mem::zeroed() };
        mem_info.dwLength = mem::size_of::<MEMORYSTATUSEX>() as u32;
        
        unsafe {
            if GlobalMemoryStatusEx(&mut mem_info) != 0 {
                return Ok(mem_info.ullAvailPhys);
            }
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("sysctl").args(["-n", "hw.memsize"]).output()?;
        if output.status.success() {
            let mem = String::from_utf8_lossy(&output.stdout).trim().parse::<u64>()?;
            return Ok(mem);
        }
    }
    
    // Default fallback
    Ok(8 * 1024 * 1024 * 1024) // 8GB
}

pub fn format_uptime(start_time: chrono::DateTime<chrono::Local>) -> String {
    let now = chrono::Local::now();
    let duration = now.signed_duration_since(start_time);
    format_duration(duration)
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

pub fn validate_server_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(anyhow::anyhow!("Server name cannot be empty"));
    }
    if name.len() > 64 {
        return Err(anyhow::anyhow!("Server name too long (max 64 characters)"));
    }
    if name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) {
        return Err(anyhow::anyhow!("Server name contains invalid characters"));
    }
    Ok(())
}

pub fn validate_port(port: u16) -> Result<()> {
    if port == 0 {
        return Err(anyhow::anyhow!("Port cannot be 0"));
    }
    Ok(())
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
        .collect()
}

pub async fn copy_dir_all(src: &PathBuf, dst: &PathBuf) -> Result<()> {
    tokio::fs::create_dir_all(dst).await?;
    let mut entries = tokio::fs::read_dir(src).await?;
    while let Some(entry) = entries.next_entry().await? {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            Box::pin(copy_dir_all(&src_path, &dst_path)).await?;
        } else {
            tokio::fs::copy(&src_path, &dst_path).await?;
        }
    }
    Ok(())
}

pub fn get_default_java_args(server_type: &crate::server::ServerType, version: &str) -> Vec<String> {
    let mut args = vec![
        "-Xms1G".to_string(),
        "-Xmx2G".to_string(),
    ];

    // Add server-type specific args
    match server_type {
        crate::server::ServerType::Paper | crate::server::ServerType::Purpur => {
            args.extend(vec![
                "-Dpaper.playerconnection.keepalive=60".to_string(),
                "-Dpaper.max-auto-save-chunks-per-tick=24".to_string(),
            ]);
        }
        crate::server::ServerType::Fabric | crate::server::ServerType::Quilt => {
            args.push("-Dfabric.loaded=true".to_string());
        }
        crate::server::ServerType::Forge | crate::server::ServerType::NeoForge => {
            args.push("-Dforge.loaded=true".to_string());
        }
        _ => {}
    }

    // Version-specific args
    if version.starts_with("1.21") || version.starts_with("1.20.5") || version.starts_with("1.20.6") {
        args.push("--add-modules=jdk.incubator.vector".to_string());
    }

    args
}

pub fn parse_motd(motd: &str) -> String {
    // Convert legacy color codes to MiniMessage format
    motd.replace('§', "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0.0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(chrono::Duration::seconds(30)), "30s");
        assert_eq!(format_duration(chrono::Duration::minutes(5)), "5m 0s");
        assert_eq!(format_duration(chrono::Duration::hours(2)), "2h 0m 0s");
        assert_eq!(format_duration(chrono::Duration::days(1)), "1d 0h 0m");
    }

    #[test]
    fn test_validate_server_name() {
        assert!(validate_server_name("My Server").is_ok());
        assert!(validate_server_name("").is_err());
        assert!(validate_server_name("a".repeat(65).as_str()).is_err());
        assert!(validate_server_name("Server<name>").is_err());
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test/file"), "test_file");
        assert_eq!(sanitize_filename("name*"), "name_");
        assert_eq!(sanitize_filename("normal"), "normal");
    }
}