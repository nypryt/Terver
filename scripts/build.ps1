#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Terver Cross-Platform Build Script
.DESCRIPTION
    Builds Terver for Windows (x64, ARM64), Linux (x64, ARM64), macOS (x64, ARM64)
    Creates both portable packages and installers with Terms & Conditions.
.NOTES
    Author: KiloAI-Nypr
    Organization: Nypr Studioz
#>

param(
    [string]$Version = "1.0.0",
    [switch]$Clean,
    [switch]$PortableOnly,
    [switch]$InstallerOnly,
    [string[]]$Targets = @("windows-x64", "windows-arm64", "linux-x64", "linux-arm64", "macos-x64", "macos-arm64"),
    [string]$OutputDir = "BUILDS"
)

$ErrorActionPreference = "Stop"

# Colors for output
$GREEN = [ConsoleColor]::Green
$YELLOW = [ConsoleColor]::Yellow
$RED = [ConsoleColor]::Red
$CYAN = [ConsoleColor]::Cyan

function Write-Log {
    param([string]$Message, [ConsoleColor]$Color = [ConsoleColor]::White)
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] $Message" -ForegroundColor $Color
}

function Write-ErrorLog {
    param([string]$Message)
    Write-Log "ERROR: $Message" -Color $RED
}

function Write-Success {
    param([string]$Message)
    Write-Log "SUCCESS: $Message" -Color $GREEN
}

function Write-Warning {
    param([string]$Message)
    Write-Log "WARNING: $Message" -Color $YELLOW
}

function Check-Tool {
    param([string]$Tool, [string]$InstallHint)
    if (-not (Get-Command $Tool -ErrorAction SilentlyContinue)) {
        Write-ErrorLog "$Tool not found. $InstallHint"
        return $false
    }
    return $true
}

# Check required tools
Write-Log "Checking build tools..." -Color $CYAN
$hasRust = Check-Tool "cargo" "Install Rust from https://rustup.rs/"
$hasNsis = Check-Tool "makensis" "Install NSIS from https://nsis.sourceforge.io/"
$hasWix = Check-Tool "candle" "Install WiX Toolset from https://wixtoolset.org/"
$hasDocker = Check-Tool "docker" "Install Docker for cross-compilation"

if (-not $hasRust) { exit 1 }

# Setup directories
$rootDir = Get-Location
$buildDir = Join-Path $rootDir $OutputDir
$versionDir = Join-Path $buildDir "V$Version"

if ($Clean -and (Test-Path $buildDir)) {
    Write-Log "Cleaning build directory..." -Color $YELLOW
    Remove-Item $buildDir -Recurse -Force
}

New-Item -ItemType Directory -Path $versionDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $versionDir "portable") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $versionDir "installer") -Force | Out-Null

# Rust targets mapping
$rustTargets = @{
    "windows-x64"   = "x86_64-pc-windows-msvc"
    "windows-arm64" = "aarch64-pc-windows-msvc"
    "linux-x64"     = "x86_64-unknown-linux-gnu"
    "linux-arm64"   = "aarch64-unknown-linux-gnu"
    "macos-x64"     = "x86_64-apple-darwin"
    "macos-arm64"   = "aarch64-apple-darwin"
}

$exeNames = @{
    "windows-x64"   = "terver.exe"
    "windows-arm64" = "terver.exe"
    "linux-x64"     = "terver"
    "linux-arm64"   = "terver"
    "macos-x64"     = "terver"
    "macos-arm64"   = "terver"
}

$installerNames = @{
    "windows-x64"   = "terver_installer_win64.exe"
    "windows-arm64" = "terver_installer_winarm.exe"
    "linux-x64"     = "terver_installer_linux64.sh"
    "linux-arm64"   = "terver_installer_linuxarm.sh"
    "macos-x64"     = "terver_installer_macos_intel.dmg"
    "macos-arm64"   = "terver_installer_macos_arm.dmg"
}

$portableNames = @{
    "windows-x64"   = "terver_portable_win64.zip"
    "windows-arm64" = "terver_portable_winarm.zip"
    "linux-x64"     = "terver_portable_linux64.tar.gz"
    "linux-arm64"   = "terver_portable_linuxarm.tar.gz"
    "macos-x64"     = "terver_portable_macos_intel.tar.gz"
    "macos-arm64"   = "terver_portable_macos_arm.tar.gz"
}

# Add Rust targets
Write-Log "Adding Rust targets..." -Color $CYAN
foreach ($target in $Targets) {
    if ($rustTargets.ContainsKey($target)) {
        $rustTarget = $rustTargets[$target]
        cargo rustc --target $rustTarget --print=file-names 2>$null | Out-Null
        if ($LASTEXITCODE -ne 0) {
            Write-Log "Adding target: $rustTarget" -Color $YELLOW
            rustup target add $rustTarget
        }
    }
}

# Build for each target
Write-Log "Starting builds for $($Targets.Count) targets..." -Color $CYAN

foreach ($target in $Targets) {
    if (-not $rustTargets.ContainsKey($target)) {
        Write-Warning "Unknown target: $target"
        continue
    }

    $rustTarget = $rustTargets[$target]
    $exeName = $exeNames[$target]
    
    Write-Log "Building for $target ($rustTarget)..." -Color $CYAN
    
    $buildArgs = @("build", "--release", "--target", $rustTarget)
    if ($target -like "windows-*") {
        $buildArgs += "--features", "windows-console"
    }
    
    $result = cargo @buildArgs 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-ErrorLog "Build failed for $target:`n$result"
        continue
    }
    
    Write-Success "Build completed for $target"
    
    # Copy binary
    $srcExe = Join-Path $rootDir "target" $rustTarget "release" $exeName
    if (-not (Test-Path $srcExe)) {
        Write-ErrorLog "Binary not found at $srcExe"
        continue
    }
    
    # Portable package
    if (-not $InstallerOnly) {
        Create-PortablePackage -Target $target -SourceExe $srcExe -Version $Version -OutputDir $versionDir
    }
    
    # Installer
    if (-not $PortableOnly) {
        Create-Installer -Target $target -SourceExe $srcExe -Version $Version -OutputDir $versionDir
    }
}

Write-Log "Build process completed!" -Color $GREEN
Write-Log "Output directory: $versionDir" -Color $CYAN

function Create-PortablePackage {
    param(
        [string]$Target,
        [string]$SourceExe,
        [string]$Version,
        [string]$OutputDir
    )
    
    $portableDir = Join-Path $OutputDir "portable"
    $packageName = "terver-$Target-v$Version"
    $stagingDir = Join-Path $portableDir $packageName
    
    Write-Log "Creating portable package for $Target..." -Color $CYAN
    
    # Clean and create staging
    if (Test-Path $stagingDir) { Remove-Item $stagingDir -Recurse -Force }
    New-Item -ItemType Directory -Path $stagingDir -Force | Out-Null
    
    # Copy binary
    $exeName = $exeNames[$Target]
    Copy-Item $SourceExe -Destination (Join-Path $stagingDir $exeName)
    
    # Copy README and LICENSE
    Copy-Item (Join-Path $rootDir "README.md") -Destination $stagingDir
    Copy-Item (Join-Path $rootDir "LICENSE") -Destination $stagingDir
    
    # Create config template
    $configTemplate = @"
# Terver Configuration
# Place this file in your config directory:
# Windows: %APPDATA%\terver\config.toml
# Linux/macOS: ~/.config/terver/config.toml

theme = "tokyo-night"
servers_directory = ""  # Auto-detected
max_log_lines = 10000
auto_check_updates = true
log_timestamps = true
sidebar_default_width = 40
split_default_ratio = 0.6

[backup]
enabled = true
interval_hours = 6
max_backups = 10
compression = true
include_worlds = true
include_plugins = true
include_mods = true
include_config = true
"@
    Set-Content -Path (Join-Path $stagingDir "config.example.toml") -Value $configTemplate -Encoding UTF8
    
    # Package
    if ($Target -like "windows-*") {
        Compress-Archive -Path $stagingDir\* -DestinationPath (Join-Path $portableDir $portableNames[$Target]) -Force
    } else {
        Set-Location $stagingDir
        tar -czf (Join-Path $portableDir $portableNames[$Target]) .
        Set-Location $rootDir
    }
    
    # Cleanup staging
    Remove-Item $stagingDir -Recurse -Force
    
    Write-Success "Portable package: $($portableNames[$Target])"
}

function Create-Installer {
    param(
        [string]$Target,
        [string]$SourceExe,
        [string]$Version,
        [string]$OutputDir
    )
    
    $installerDir = Join-Path $OutputDir "installer"
    $installerName = $installerNames[$Target]
    $installerPath = Join-Path $installerDir $installerName
    
    Write-Log "Creating installer for $Target..." -Color $CYAN
    
    switch -Regex ($Target) {
        "windows-.*" {
            Create-WindowsInstaller -Target $Target -SourceExe $SourceExe -Version $Version -OutputPath $installerPath
        }
        "linux-.*" {
            Create-LinuxInstaller -Target $Target -SourceExe $SourceExe -Version $Version -OutputPath $installerPath
        }
        "macos-.*" {
            Create-MacOSInstaller -Target $Target -SourceExe $SourceExe -Version $Version -OutputPath $installerPath
        }
    }
}

function Create-WindowsInstaller {
    param(
        [string]$Target,
        [string]$SourceExe,
        [string]$Version,
        [string]$OutputPath
    )
    
    if (-not $hasNsis) {
        Write-Warning "NSIS not found, skipping Windows installer"
        return
    }
    
    $nsisScript = @"
; Terver NSIS Installer Script
!include "MUI2.nsh"
!include "LogicLib.nsh"

Name "Terver"
OutFile "$OutputPath"
InstallDir "\$PROGRAMFILES\Terver"
InstallDirRegKey HKCU "Software\Terver" ""
RequestExecutionLevel admin

; MUI Settings
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${rootDir}\LICENSE"
Page custom ShowTOCPage LeaveTOCPage
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

Var TOC_ACCEPTED
Var STARTMENU_CHECKBOX
Var DESKTOP_CHECKBOX
Var PATH_CHECKBOX

Function ShowTOCPage
    !insertmacro MUI_HEADER_TEXT "Terms and Conditions" "Please read and accept the Terms and Conditions to continue."
    
    nsDialogs::Create 1018
    Pop \$0
    
    ; License text display
    \${NSD_CreateText} 0 0 100% 60% ""
    Pop \$1
    \${NSD_SetText} \$1 "\$(LICENSE_TEXT)"
    \${NSD_SetStyle} \$1 \${WS_VSCROLL} \${WS_VSCROLL} \${WS_HSCROLL}
    
    ; Checkbox for acceptance
    \${NSD_CreateCheckbox} 0 65% 100% 12u "I accept the Terms and Conditions (type 'y' to accept)"
    Pop \$2
    \${NSD_OnClick} \$2 OnTOCCheckbox
    
    ; Buttons
    \${NSD_CreateButton} 30% 85% 40% 12u "Accept (y)"
    Pop \$3
    \${NSD_OnClick} \$3 OnAcceptClick
    
    \${NSD_CreateButton} 70% 85% 30% 12u "Decline (n)"
    Pop \$4
    \${NSD_OnClick} \$4 OnDeclineClick
    
    nsDialogs::Show
FunctionEnd

Function OnTOCCheckbox
    Pop \$0
    \${NSD_GetState} \$0 \$1
    \${If} \$1 == \${BST_CHECKED}
        StrCpy \$TOC_ACCEPTED 1
        \${NSD_Enable} \$3
    \${Else}
        StrCpy \$TOC_ACCEPTED 0
        \${NSD_Disable} \$3
    \${EndIf}
FunctionEnd

Function OnAcceptClick
    \${If} \$TOC_ACCEPTED == 1
        Abort
    \${Else}
        MessageBox MB_ICONWARNING "You must accept the Terms and Conditions to continue."
    \${EndIf}
FunctionEnd

Function OnDeclineClick
    MessageBox MB_YESNO "Are you sure you want to cancel the installation?" IDYES +2
    Abort
    Quit
FunctionEnd

Function LeaveTOCPage
    \${If} \$TOC_ACCEPTED != 1
        Abort
    \${EndIf}
FunctionEnd

Section "MainSection" SEC_MAIN
    SetOutPath \$INSTDIR
    File "${SourceExe}"
    File "${rootDir}\README.md"
    File "${rootDir}\LICENSE"
    File "${rootDir}\config.example.toml"
    
    ; Create uninstaller
    WriteUninstaller "\$INSTDIR\uninstall.exe"
    
    ; Add to PATH
    \${If} \$PATH_CHECKBOX == \${BST_CHECKED}
        ; System PATH (requires admin)
        ReadRegStr \$0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
        StrCpy \$1 \$INSTDIR
        \${IfNot} \$0 \$1 ""
            StrCpy \$0 "\$0;\$1"
            WriteRegStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" \$0
            SendMessage \${HWND_BROADCAST} \${WM_WININICHANGE} 0 "STR:Environment"
        \${EndIf}
    \${EndIf}
    
    ; Start Menu
    \${If} \$STARTMENU_CHECKBOX == \${BST_CHECKED}
        CreateDirectory "\$SMPROGRAMS\Terver"
        CreateShortCut "\$SMPROGRAMS\Terver\Terver.lnk" "\$INSTDIR\terver.exe"
        CreateShortCut "\$SMPROGRAMS\Terver\Uninstall.lnk" "\$INSTDIR\uninstall.exe"
    \${EndIf}
    
    ; Desktop Shortcut
    \${If} \$DESKTOP_CHECKBOX == \${BST_CHECKED}
        CreateShortCut "\$DESKTOP\Terver.lnk" "\$INSTDIR\terver.exe"
    \${EndIf}
    
    ; Registry
    WriteRegStr HKCU "Software\Terver" "" \$INSTDIR
    WriteRegStr HKCU "Software\Terver" "Version" "$Version"
SectionEnd

Section -AdditionalIcons
    WriteIniStr \$INSTDIR\uninstall.exe "Field 1" "Terver" "Terver"
    WriteIniStr \$INSTDIR\uninstall.exe "Field 2" "Uninstall" "uninstall.exe"
SectionEnd

Function .onInit
    ; License text for TOC page
    StrCpy \$LICENSE_TEXT ""
    FileOpen \$0 "${rootDir}\LICENSE" r
    \${While} 1
        FileRead \$0 \$1
        \${If} \$1 == ""
            Break
        \${EndIf}
        StrCpy \$LICENSE_TEXT "\$LICENSE_TEXT\$1\$\r\$\n"
    \${EndWhile}
    FileClose \$0
FunctionEnd

Section Uninstall
    ; Remove from PATH
    ReadRegStr \$0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    StrCpy \$1 \$INSTDIR
    \${If} \$0 \$1 ""
        StrCpy \$0 \$0 \$1 ""
        StrCpy \$0 \$0 ";" 0
        WriteRegStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" \$0
        SendMessage \${HWND_BROADCAST} \${WM_WININICHANGE} 0 "STR:Environment"
    \${EndIf}
    
    ; Remove shortcuts
    Delete "\$SMPROGRAMS\Terver\*.*"
    RMDir "\$SMPROGRAMS\Terver"
    Delete "\$DESKTOP\Terver.lnk"
    
    ; Remove files
    Delete "\$INSTDIR\*.*"
    RMDir \$INSTDIR
    
    ; Registry
    DeleteRegKey HKCU "Software\Terver"
SectionEnd
"@
    
    $nsisPath = Join-Path $installerDir "installer.nsi"
    Set-Content -Path $nsisPath -Value $nsisScript -Encoding UTF8
    
    Write-Log "Running NSIS..." -Color $CYAN
    $result = & makensis $nsisPath 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-ErrorLog "NSIS failed:`n$result"
    } else {
        Write-Success "Windows installer: $installerName"
    }
}

function Create-LinuxInstaller {
    param(
        [string]$Target,
        [string]$SourceExe,
        [string]$Version,
        [string]$OutputPath
    )
    
    $installerScript = @"
#!/bin/bash
# Terver Linux Installer
# Version: $Version
# Target: $Target

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

INSTALL_DIR="/opt/terver"
BIN_DIR="/usr/local/bin"
DESKTOP_DIR="/usr/share/applications"
ICON_DIR="/usr/share/icons/hicolor/256x256/apps"

echo -e "\${CYAN}=============================================="
echo -e "    Terver - Minecraft Server Manager"
echo -e "    Version: $Version"
echo -e "    Target: $Target"
echo -e "==============================================\${NC}"
echo ""

# Terms and Conditions
echo -e "\${YELLOW}TERMS AND CONDITIONS\${NC}"
echo ""
cat << 'EOF'
# Terms and Conditions

**Effective Date:** November 26, 2026  
**Organization:** Nypr Studioz

## 1. Acceptance of Terms

By accessing, downloading, using, or contributing to projects published by Nypr Studioz, you agree to these Terms and Conditions.

If you do not agree with these terms, please discontinue use of the applicable project.

## 2. Ownership and Copyright

Unless otherwise stated, original projects, source code, documentation, designs, and other materials published by Nypr Studioz remain the property of their respective owners.

**Nypr copyright 2026 all rights reserved.**

Third party libraries, dependencies, assets, and tools remain subject to their respective licenses and ownership rights.

## 3. Permitted Use

You may use Nypr Studioz projects according to the license provided with each individual repository.

You must not:
- Claim ownership of work that you did not create.
- Remove copyright or attribution notices where prohibited.
- Redistribute or modify projects in violation of their applicable licenses.
- Use projects for unlawful purposes.

## 4. Contributions

Contributions, including code, documentation, and bug reports, may be submitted through the appropriate repository.

By submitting a contribution, you confirm that:
- You have the right to submit the contribution.
- Your contribution does not knowingly violate another party's rights.
- You understand that the repository's contribution terms and license apply.

## 5. Third Party Services

Some projects may integrate with external services, APIs, software, or platforms.

Nypr Studioz does not own or control these third party services and is not responsible for their availability, policies, or changes.

Users are responsible for following the applicable third party terms.

## 6. Disclaimer

Projects are provided "AS IS", without warranties of any kind, express or implied, to the extent permitted by applicable law.

Nypr Studioz does not guarantee that projects will always be available, error free, secure, or compatible with every system.

Users are responsible for evaluating software before using it in their environments.

## 7. Limitation of Liability

To the extent permitted by applicable law, Nypr Studioz and its contributors shall not be liable for damages arising from the use, inability to use, or misuse of its projects.

Nothing in these terms excludes liability that cannot legally be excluded.

## 8. Changes to These Terms

Nypr Studioz reserves the right to update these Terms and Conditions when necessary.

Updated versions will be published in the relevant repository. Continued use after an update constitutes acceptance where permitted by applicable law.

## 9. Contact

For questions regarding these Terms and Conditions, please contact Nypr Studioz through its official GitHub presence.

---

<p align="center">
  <sub>Nypr copyright 2026 all rights reserved</sub>
</p>
EOF
echo ""

# Require explicit 'y' to continue
read -p "Do you accept these Terms and Conditions? Type 'y' to accept, anything else to cancel: " ACCEPT
if [[ "\$ACCEPT" != "y" && "\$ACCEPT" != "Y" ]]; then
    echo -e "\${RED}Installation cancelled. You must type 'y' to accept.\${NC}"
    exit 1
fi

echo -e "\${GREEN}Terms accepted. Proceeding with installation...\${NC}"
echo ""

# Check for root
if [[ \$EUID -ne 0 ]]; then
    echo -e "\${YELLOW}This installer requires root privileges for system-wide installation.\${NC}"
    echo -e "\${YELLOW}Re-running with sudo...\${NC}"
    exec sudo "\$0" "\$@"
fi

# Create directories
echo "Creating directories..."
mkdir -p "\$INSTALL_DIR"
mkdir -p "\$BIN_DIR"
mkdir -p "\$DESKTOP_DIR"
mkdir -p "\$ICON_DIR"

# Copy binary
echo "Installing terver binary..."
cp "$(basename $SourceExe)" "\$INSTALL_DIR/terver"
chmod +x "\$INSTALL_DIR/terver"

# Create symlink in PATH
echo "Adding to PATH..."
ln -sf "\$INSTALL_DIR/terver" "\$BIN_DIR/terver"

# Copy documentation
cp "${rootDir}/README.md" "\$INSTALL_DIR/"
cp "${rootDir}/LICENSE" "\$INSTALL_DIR/"
cp "${rootDir}/config.example.toml" "\$INSTALL_DIR/"

# Create desktop entry
cat > "\$DESKTOP_DIR/terver.desktop" << EOF
[Desktop Entry]
Name=Terver
Comment=Minecraft Server Hosting Manager
Exec=terver
Icon=terver
Terminal=true
Type=Application
Categories=Utility;Development;
StartupNotify=false
EOF

# Create icon (placeholder - would need actual icon)
# convert logo.png -resize 256x256 "\$ICON_DIR/terver.png" 2>/dev/null || true

# Add shell completions
if [[ -d /etc/bash_completion.d ]]; then
    echo 'complete -c terver' > /etc/bash_completion.d/terver
fi

if [[ -d /usr/share/zsh/site-functions ]]; then
    echo '#compdef terver' > /usr/share/zsh/site-functions/_terver
    echo '_arguments -C -s' >> /usr/share/zsh/site-functions/_terver
fi

# Create uninstaller
cat > "\$INSTALL_DIR/uninstall.sh" << 'EOF'
#!/bin/bash
# Terver Uninstaller

if [[ \$EUID -ne 0 ]]; then
    echo "This uninstaller requires root privileges."
    exec sudo "\$0" "\$@"
fi

echo "Removing Terver..."

rm -f "/usr/local/bin/terver"
rm -f "/usr/share/applications/terver.desktop"
rm -f "/usr/share/icons/hicolor/256x256/apps/terver.png"
rm -f "/etc/bash_completion.d/terver"
rm -f "/usr/share/zsh/site-functions/_terver"
rm -rf "/opt/terver"

echo "Terver has been uninstalled."
EOF
chmod +x "\$INSTALL_DIR/uninstall.sh"

echo ""
echo -e "\${GREEN}=============================================="
echo -e "    Installation Complete!"
echo -e "==============================================\${NC}"
echo ""
echo -e "Terver has been installed to: \${CYAN}\$INSTALL_DIR\${NC}"
echo -e "Binary linked to: \${CYAN}\$BIN_DIR/terver\${NC}"
echo ""
echo -e "You can now run \${GREEN}terver\${NC} from any terminal!"
echo ""
echo -e "To uninstall, run: \${YELLOW}sudo /opt/terver/uninstall.sh\${NC}"
echo ""
"@
    
    $scriptPath = Join-Path $installerDir "install_linux.sh"
    Set-Content -Path $scriptPath -Value $installerScript -Encoding UTF8
    
    # Create self-extracting archive
    $stagingDir = Join-Path $installerDir "staging_$Target"
    if (Test-Path $stagingDir) { Remove-Item $stagingDir -Recurse -Force }
    New-Item -ItemType Directory -Path $stagingDir -Force | Out-Null
    
    $exeName = $exeNames[$Target]
    Copy-Item $SourceExe -Destination (Join-Path $stagingDir $exeName)
    Copy-Item (Join-Path $rootDir "README.md") -Destination $stagingDir
    Copy-Item (Join-Path $rootDir "LICENSE") -Destination $stagingDir
    Copy-Item (Join-Path $rootDir "config.example.toml") -Destination $stagingDir
    Copy-Item $scriptPath -Destination (Join-Path $stagingDir "install.sh")
    
    # Make executable
    if ($hasDocker) {
        docker run --rm -v "$stagingDir:/data" alpine chmod +x /data/install.sh /data/$exeName
    }
    
    # Create self-extracting script
    $makeselfScript = @"
#!/bin/bash
# Terver Linux Installer (Self-Extracting)
# Version: $Version

ARCHIVE_LINE=\$(awk '/^__ARCHIVE_BELOW__/ {print NR + 1; exit 0}' \$0)
tail -n +\$ARCHIVE_LINE \$0 | tar -xz -C /tmp/terver_install_\$\$
cd /tmp/terver_install_\$\$
bash install.sh "\$@"
RET=\$?
cd /
rm -rf /tmp/terver_install_\$\$
exit \$RET

__ARCHIVE_BELOW__
"@
    
    Set-Content -Path (Join-Path $installerDir "installer_temp.sh") -Value $makeselfScript -Encoding UTF8
    
    Set-Location $stagingDir
    tar -czf - . | Set-Content -Path (Join-Path $installerDir "payload.tar.gz") -Encoding Byte
    Set-Location $rootDir
    
    $finalInstaller = Get-Content (Join-Path $installerDir "installer_temp.sh") -Raw
    $payload = Get-Content (Join-Path $installerDir "payload.tar.gz") -Raw -Encoding Byte
    
    # Combine
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($finalInstaller)
    $payloadBytes = [System.IO.File]::ReadAllBytes((Join-Path $installerDir "payload.tar.gz"))
    $combined = $bytes + $payloadBytes
    [System.IO.File]::WriteAllBytes($OutputPath, $combined)
    
    # Cleanup
    Remove-Item $stagingDir -Recurse -Force
    Remove-Item (Join-Path $installerDir "installer_temp.sh") -Force
    Remove-Item (Join-Path $installerDir "payload.tar.gz") -Force
    Remove-Item $scriptPath -Force
    
    Write-Success "Linux installer: $installerName"
}

function Create-MacOSInstaller {
    param(
        [string]$Target,
        [string]$SourceExe,
        [string]$Version,
        [string]$OutputPath
    )
    
    Write-Warning "macOS installer creation requires macOS build environment. Creating portable package instead."
    
    # For now, create a portable package that can be used on macOS
    # A proper DMG/PKG would need to be built on macOS
    $portableDir = Join-Path (Split-Path $OutputPath) ".." "portable"
    $packageName = "terver-$Target-v$Version"
    $stagingDir = Join-Path $portableDir $packageName
    
    if (Test-Path $stagingDir) { Remove-Item $stagingDir -Recurse -Force }
    New-Item -ItemType Directory -Path $stagingDir -Force | Out-Null
    
    $exeName = $exeNames[$Target]
    Copy-Item $SourceExe -Destination (Join-Path $stagingDir $exeName)
    Copy-Item (Join-Path $rootDir "README.md") -Destination $stagingDir
    Copy-Item (Join-Path $rootDir "LICENSE") -Destination $stagingDir
    
    $configTemplate = @"
# Terver Configuration
theme = "tokyo-night"
servers_directory = ""
max_log_lines = 10000
auto_check_updates = true
log_timestamps = true
sidebar_default_width = 40
split_default_ratio = 0.6

[backup]
enabled = true
interval_hours = 6
max_backups = 10
compression = true
include_worlds = true
include_plugins = true
include_mods = true
include_config = true
"@
    Set-Content -Path (Join-Path $stagingDir "config.example.toml") -Value $configTemplate -Encoding UTF8
    
    Set-Location $stagingDir
    tar -czf $OutputPath .
    Set-Location $rootDir
    
    Remove-Item $stagingDir -Recurse -Force
    
    Write-Success "macOS portable package (used as installer): $($portableNames[$Target])"
}