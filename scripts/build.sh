#!/bin/bash
# Terver Linux Build Script
# Wrapper for cross-platform build

set -e

VERSION="${1:-1.0.0}"
CLEAN=false
PORTABLE_ONLY=false
INSTALLER_ONLY=false

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -v|--version)
            VERSION="$2"
            shift 2
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --portable-only)
            PORTABLE_ONLY=true
            shift
            ;;
        --installer-only)
            INSTALLER_ONLY=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

log() { echo -e "${CYAN}[$(date '+%H:%M:%S')] $1${NC}"; }
success() { echo -e "${GREEN}[SUCCESS] $1${NC}"; }
warn() { echo -e "${YELLOW}[WARNING] $1${NC}"; }
error() { echo -e "${RED}[ERROR] $1${NC}"; }

check_tool() {
    if ! command -v "$1" &> /dev/null; then
        error "$1 not found. $2"
        return 1
    fi
    return 0
}

log "Checking build tools..."
check_tool cargo "Install Rust from https://rustup.rs/" || exit 1
check_tool pwsh "Install PowerShell Core for cross-platform builds" || true

# Add Rust targets
log "Adding Rust targets..."
rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu 2>/dev/null || true

# Use PowerShell build script if available
if command -v pwsh &> /dev/null; then
    log "Using PowerShell build script..."
    ARGS=("-Version" "$VERSION")
    [[ "$CLEAN" == true ]] && ARGS+=("-Clean")
    [[ "$PORTABLE_ONLY" == true ]] && ARGS+=("-PortableOnly")
    [[ "$INSTALLER_ONLY" == true ]] && ARGS+=("-InstallerOnly")
    
    pwsh ./scripts/build.ps1 "${ARGS[@]}"
else
    log "PowerShell not available, using native Rust build..."
    # Native build for current platform only
    cargo build --release
    
    # Create portable package
    if [[ "$INSTALLER_ONLY" != true ]]; then
        PORTABLE_DIR="BUILDS/V$VERSION/portable"
        mkdir -p "$PORTABLE_DIR"
        
        PKG_NAME="terver-portable-linux-$(uname -m)-v$VERSION"
        STAGING_DIR="$PORTABLE_DIR/$PKG_NAME"
        
        rm -rf "$STAGING_DIR"
        mkdir -p "$STAGING_DIR"
        
        cp target/release/terver "$STAGING_DIR/"
        cp README.md LICENSE "$STAGING_DIR/"
        
        cat > "$STAGING_DIR/config.example.toml" << 'EOF'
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
EOF
        
        tar -czf "$PORTABLE_DIR/$PKG_NAME.tar.gz" -C "$STAGING_DIR" .
        rm -rf "$STAGING_DIR"
        success "Portable package: $PORTABLE_DIR/$PKG_NAME.tar.gz"
    fi
    
    # Create installer
    if [[ "$PORTABLE_ONLY" != true ]]; then
        INSTALLER_DIR="BUILDS/V$VERSION/installer"
        mkdir -p "$INSTALLER_DIR"
        
        INSTALLER_NAME="terver_installer_linux$(uname -m | sed 's/x86_64/64/;s/aarch64/arm/').sh"
        INSTALLER_PATH="$INSTALLER_DIR/$INSTALLER_NAME"
        
        # Create self-extracting installer
        STAGING_DIR="$INSTALLER_DIR/staging"
        rm -rf "$STAGING_DIR"
        mkdir -p "$STAGING_DIR"
        
        cp target/release/terver "$STAGING_DIR/"
        cp README.md LICENSE "$STAGING_DIR/"
        cp scripts/install_linux.sh "$STAGING_DIR/install.sh"
        chmod +x "$STAGING_DIR/install.sh"
        
        # Create self-extracting script
        cat > "$INSTALLER_DIR/installer_temp.sh" << 'EOF'
#!/bin/bash
ARCHIVE_LINE=$(awk '/^__ARCHIVE_BELOW__/ {print NR + 1; exit 0}' $0)
tail -n +$ARCHIVE_LINE $0 | tar -xz -C /tmp/terver_install_$$
cd /tmp/terver_install_$$
bash install.sh "$@"
RET=$?
cd /
rm -rf /tmp/terver_install_$$
exit $RET

__ARCHIVE_BELOW__
EOF
        
        tar -czf "$INSTALLER_DIR/payload.tar.gz" -C "$STAGING_DIR" .
        cat "$INSTALLER_DIR/installer_temp.sh" "$INSTALLER_DIR/payload.tar.gz" > "$INSTALLER_PATH"
        chmod +x "$INSTALLER_PATH"
        
        rm -rf "$STAGING_DIR" "$INSTALLER_DIR/installer_temp.sh" "$INSTALLER_DIR/payload.tar.gz"
        success "Linux installer: $INSTALLER_NAME"
    fi
fi

success "Build completed for version $VERSION"
log "Output directory: BUILDS/V$VERSION"