#!/bin/bash
# Terver macOS Installer Builder
# Run this script ON macOS to create a proper .pkg or .dmg installer

set -e

VERSION="1.0.0"
BUILD_DIR="build/macos"
INSTALL_DIR="/Applications/Terver.app"
BIN_DIR="/usr/local/bin"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

print_header() {
    echo -e "${CYAN}=============================================="
    echo -e "    Terver macOS Installer Builder"
    echo -e "    Version: ${VERSION}"
    echo -e "==============================================${NC}"
    echo ""
}

check_macos() {
    if [[ "$(uname)" != "Darwin" ]]; then
        echo -e "${RED}This script must be run on macOS!${NC}"
        exit 1
    fi
}

check_tools() {
    local tools=("pkgbuild" "productbuild" "hdiutil" "codesign")
    for tool in "${tools[@]}"; do
        if ! command -v "$tool" &> /dev/null; then
            echo -e "${RED}Required tool not found: $tool${NC}"
            exit 1
        fi
    done
}

create_app_bundle() {
    local app_dir="$BUILD_DIR/Terver.app"
    local contents_dir="$app_dir/Contents"
    local macos_dir="$contents_dir/MacOS"
    local resources_dir="$contents_dir/Resources"
    
    echo "Creating app bundle..."
    mkdir -p "$macos_dir"
    mkdir -p "$resources_dir"
    
    # Copy binary
    cp "target/release/terver" "$macos_dir/terver"
    chmod +x "$macos_dir/terver"
    
    # Create Info.plist
    cat > "$contents_dir/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Terver</string>
    <key>CFBundleDisplayName</key>
    <string>Terver</string>
    <key>CFBundleIdentifier</key>
    <string>com.nyprstudioz.terver</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleExecutable</key>
    <string>terver</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleSignature</key>
    <string>TRVR</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.15</string>
    <key>LSUIElement</key>
    <false/>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>NSHumanReadableCopyright</key>
    <string>Nypr copyright 2026 all rights reserved</string>
</dict>
</plist>
EOF
    
    # Create icon (placeholder - replace with actual .icns)
    # sips -s format icns icon.png --out "$resources_dir/AppIcon.icns"
    
    # Create launcher script that opens Terminal
    cat > "$macos_dir/terver-launcher" << 'EOF'
#!/bin/bash
# Terver macOS Launcher - opens in Terminal

TERVER_BIN="$(dirname "$0")/terver"

# Check if Terminal is already running this
if [[ "$TERM_PROGRAM" == "Apple_Terminal" ]] || [[ "$TERM_PROGRAM" == "iTerm.app" ]]; then
    exec "$TERVER_BIN" "$@"
else
    # Open in new Terminal window
    osascript << APPLESCRIPT
tell application "Terminal"
    activate
    do script "\"$TERVER_BIN\" $*"
end tell
APPLESCRIPT
fi
EOF
    chmod +x "$macos_dir/terver-launcher"
    
    # Update Info.plist to use launcher
    /usr/libexec/PlistBuddy -c "Set :CFBundleExecutable terver-launcher" "$contents_dir/Info.plist"
}

create_pkg_installer() {
    echo "Creating .pkg installer..."
    
    local pkg_dir="$BUILD_DIR/pkg"
    local scripts_dir="$pkg_dir/scripts"
    local payload_dir="$pkg_dir/payload"
    
    mkdir -p "$scripts_dir"
    mkdir -p "$payload_dir/Applications"
    mkdir -p "$payload_dir/usr/local/bin"
    mkdir -p "$payload_dir/usr/share/man/man1"
    
    # Copy app bundle to payload
    cp -R "$BUILD_DIR/Terver.app" "$payload_dir/Applications/"
    
    # Create symlink in /usr/local/bin
    ln -sf "/Applications/Terver.app/Contents/MacOS/terver" "$payload_dir/usr/local/bin/terver"
    
    # Create preinstall script (Terms & Conditions)
    cat > "$scripts_dir/preinstall" << 'EOF'
#!/bin/bash
# Terver macOS Installer - Pre-install script
# Shows Terms & Conditions and requires explicit acceptance

# This runs in a non-interactive context, so we'll show a dialog
osascript << 'APPLESCRIPT'
display dialog "Terver - Minecraft Server Manager

Terms and Conditions

Effective Date: November 26, 2026
Organization: Nypr Studioz

By installing Terver, you agree to the Terms and Conditions available at:
https://github.com/nypryt/Terver/blob/main/LICENSE

Key points:
- Software provided AS IS without warranties
- Nypr copyright 2026 all rights reserved
- Third-party libraries subject to their own licenses
- Use for lawful purposes only

Do you accept these terms?" buttons {"Decline", "Accept"} default button "Accept" cancel button "Decline" with title "Terver Installation - Terms & Conditions" with icon caution

if button returned of result is "Decline" then
    error number -128
end if
APPLESCRIPT

if [ $? -ne 0 ]; then
    echo "User declined Terms and Conditions"
    exit 1
fi

exit 0
EOF
    chmod +x "$scripts_dir/preinstall"
    
    # Create postinstall script
    cat > "$scripts_dir/postinstall" << 'EOF'
#!/bin/bash
# Terver macOS Installer - Post-install script

# Create symlink in /usr/local/bin (if not already there)
if [ ! -L "/usr/local/bin/terver" ]; then
    ln -sf "/Applications/Terver.app/Contents/MacOS/terver" "/usr/local/bin/terver"
fi

# Set up shell completions
if [ -d "/etc/bash_completion.d" ]; then
    cat > "/etc/bash_completion.d/terver" << 'BASH_EOF'
# Terver bash completion
_terver_complete() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    opts="--headless --config --server --help --version"
    
    if [[ ${cur} == -* ]]; then
        COMPREPLY=( $(compgen -W "${opts}" -- ${cur}) )
        return 0
    fi
}
complete -F _terver_complete terver
BASH_EOF
fi

if [ -d "/usr/share/zsh/site-functions" ]; then
    cat > "/usr/share/zsh/site-functions/_terver" << 'ZSH_EOF'
#compdef terver

_terver() {
    local -a options
    options=(
        '--headless[Run in headless mode]'
        '--config[Specify config file]:file:_files'
        '--server[Start specific server]:string:'
        '--help[Show help]'
        '--version[Show version]'
    )
    _arguments -C -s ${options[@]}
}
_terver "$@"
ZSH_EOF
fi

# Create uninstaller
cat > "/Applications/Terver.app/Contents/MacOS/uninstall.sh" << 'UNINSTALL_EOF'
#!/bin/bash
# Terver macOS Uninstaller

echo "Removing Terver..."

# Remove symlink
rm -f "/usr/local/bin/terver"

# Remove shell completions
rm -f "/etc/bash_completion.d/terver"
rm -f "/usr/share/zsh/site-functions/_terver"

# Remove app bundle
rm -rf "/Applications/Terver.app"

# Remove user data (optional)
read -p "Remove user configuration and server data? (y/N): " REMOVE_DATA
if [[ "$REMOVE_DATA" == "y" || "$REMOVE_DATA" == "Y" ]]; then
    rm -rf "$HOME/Library/Application Support/terver"
    rm -rf "$HOME/.config/terver"
fi

echo "Terver has been uninstalled."
UNINSTALL_EOF
    chmod +x "/Applications/Terver.app/Contents/MacOS/uninstall.sh"
    
    exit 0
EOF
    chmod +x "$scripts_dir/postinstall"
    
    # Build component package
    pkgbuild \
        --root "$payload_dir" \
        --scripts "$scripts_dir" \
        --identifier "com.nyprstudioz.terver" \
        --version "$VERSION" \
        --install-location "/" \
        "$BUILD_DIR/terver-component.pkg"
    
    # Build distribution package with license
    cat > "$BUILD_DIR/distribution.xml" << EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>Terver</title>
    <organization>com.nyprstudioz</organization>
    <domains enable_anywhere="true" enable_currentUserHome="true" enable_localSystem="true"/>
    <options customize="never" require-scripts="true" rootVolumeOnly="false"/>
    
    <license file="LICENSE" />
    <readme file="README.md" />
    <welcome file="README.md" />
    
    <pkg-ref id="com.nyprstudioz.terver" version="${VERSION}" onConclusion="none">terver-component.pkg</pkg-ref>
    
    <choices-outline>
        <line choice="default">
            <line choice="com.nyprstudioz.terver"/>
        </line>
    </choices-outline>
    
    <choice id="default" title="Terver" description="Minecraft Server Hosting Manager">
        <pkg-ref id="com.nyprstudioz.terver"/>
    </choice>
    
    <choice id="com.nyprstudioz.terver" visible="false">
        <pkg-ref id="com.nyprstudioz.terver"/>
    </choice>
</installer-gui-script>
EOF
    
    # Copy license and readme
    cp LICENSE "$BUILD_DIR/LICENSE"
    cp README.md "$BUILD_DIR/README.md"
    
    # Build product
    productbuild \
        --distribution "$BUILD_DIR/distribution.xml" \
        --package-path "$BUILD_DIR" \
        --resources "$BUILD_DIR" \
        "$BUILD_DIR/Terver-${VERSION}-macos.pkg"
    
    echo -e "${GREEN}Created: $BUILD_DIR/Terver-${VERSION}-macos.pkg${NC}"
}

create_dmg() {
    echo "Creating .dmg installer..."
    
    local dmg_dir="$BUILD_DIR/dmg"
    mkdir -p "$dmg_dir"
    
    # Copy app bundle
    cp -R "$BUILD_DIR/Terver.app" "$dmg_dir/"
    
    # Create Applications symlink
    ln -sf /Applications "$dmg_dir/Applications"
    
    # Create README
    cat > "$dmg_dir/README.txt" << EOF
Terver - Minecraft Server Manager v${VERSION}

INSTALLATION:
1. Drag Terver.app to the Applications folder
2. Run Terver from Applications or Terminal

TERMS AND CONDITIONS:
By using Terver, you agree to the Terms and Conditions.
See LICENSE file or https://github.com/nypryt/Terver

Nypr copyright 2026 all rights reserved
EOF
    
    # Create background image (optional)
    # hdiutil create -srcfolder "$dmg_dir" -volname "Terver ${VERSION}" -fs HFS+ -fsargs "-c c=64,a=16,e=16" -format UDZO -imagekey zlib-level=9 "$BUILD_DIR/Terver-${VERSION}-macos.dmg"
    
    hdiutil create -srcfolder "$dmg_dir" -volname "Terver ${VERSION}" -fs HFS+ -format UDZO -imagekey zlib-level=9 "$BUILD_DIR/Terver-${VERSION}-macos.dmg"
    
    echo -e "${GREEN}Created: $BUILD_DIR/Terver-${VERSION}-macos.dmg${NC}"
}

main() {
    print_header
    check_macos
    check_tools
    
    echo "Building Terver for macOS..."
    cargo build --release
    
    create_app_bundle
    create_pkg_installer
    create_dmg
    
    echo -e "${GREEN}${BOLD}=============================================="
    echo -e "    macOS Build Complete!"
    echo -e "==============================================${NC}"
    echo ""
    echo -e "Output files in ${CYAN}$BUILD_DIR${NC}:"
    echo -e "  - Terver.app (app bundle)"
    echo -e "  - Terver-${VERSION}-macos.pkg (installer package)"
    echo -e "  - Terver-${VERSION}-macos.dmg (disk image)"
    echo ""
    echo -e "To install: ${YELLOW}open Terver-${VERSION}-macos.pkg${NC}"
    echo -e "Or mount DMG and drag to Applications"
}

main "$@"