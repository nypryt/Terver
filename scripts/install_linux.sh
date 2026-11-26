#!/bin/bash
# Terver Linux Installer
# Version: 1.0.0
# Target: linux-x64 / linux-arm64
# This script is embedded in the self-extracting installer

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# Configuration
INSTALL_DIR="/opt/terver"
BIN_DIR="/usr/local/bin"
DESKTOP_DIR="/usr/share/applications"
ICON_DIR="/usr/share/icons/hicolor/256x256/apps"
COMPLETION_DIR_BASH="/etc/bash_completion.d"
COMPLETION_DIR_ZSH="/usr/share/zsh/site-functions"
VERSION="1.0.0"

# Get script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

print_header() {
    echo -e "${CYAN}${BOLD}=============================================="
    echo -e "    Terver - Minecraft Server Manager"
    echo -e "    Version: ${VERSION}"
    echo -e "    Linux Installer"
    echo -e "==============================================${NC}"
    echo ""
}

print_terms() {
    echo -e "${YELLOW}${BOLD}TERMS AND CONDITIONS${NC}"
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
}

check_root() {
    if [[ $EUID -ne 0 ]]; then
        echo -e "${YELLOW}This installer requires root privileges for system-wide installation.${NC}"
        echo -e "${YELLOW}Re-running with sudo...${NC}"
        exec sudo "$0" "$@"
    fi
}

require_acceptance() {
    print_terms
    
    # Require explicit 'y' to continue
    echo -e "${BOLD}You must explicitly type 'y' (lowercase) to accept these terms.${NC}"
    echo -e "Typing anything else (including 'Y', 'yes', 'n', or just pressing Enter) will cancel the installation."
    echo ""
    
    read -p "Do you accept these Terms and Conditions? Type 'y' to accept: " ACCEPT
    
    if [[ "$ACCEPT" != "y" ]]; then
        echo -e "${RED}Installation cancelled. You must type exactly 'y' to accept.${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}Terms accepted. Proceeding with installation...${NC}"
    echo ""
}

install_terver() {
    echo "Creating directories..."
    mkdir -p "$INSTALL_DIR"
    mkdir -p "$BIN_DIR"
    mkdir -p "$DESKTOP_DIR"
    mkdir -p "$ICON_DIR"
    mkdir -p "$COMPLETION_DIR_BASH"
    mkdir -p "$COMPLETION_DIR_ZSH"
    
    # Copy binary
    echo "Installing terver binary..."
    cp "$SCRIPT_DIR/terver" "$INSTALL_DIR/terver"
    chmod +x "$INSTALL_DIR/terver"
    
    # Create symlink in PATH
    echo "Adding to PATH..."
    ln -sf "$INSTALL_DIR/terver" "$BIN_DIR/terver"
    
    # Copy documentation
    echo "Installing documentation..."
    cp "$SCRIPT_DIR/README.md" "$INSTALL_DIR/"
    cp "$SCRIPT_DIR/LICENSE" "$INSTALL_DIR/"
    cp "$SCRIPT_DIR/config.example.toml" "$INSTALL_DIR/"
    
    # Create desktop entry
    echo "Creating desktop entry..."
    cat > "$DESKTOP_DIR/terver.desktop" << EOF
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
    
    # Create icon placeholder (user can replace with actual icon)
    # If you have an icon file, uncomment and modify:
    # cp "$SCRIPT_DIR/icon.png" "$ICON_DIR/terver.png"
    
    # Add shell completions
    echo "Setting up shell completions..."
    if [[ -d "$COMPLETION_DIR_BASH" ]]; then
        cat > "$COMPLETION_DIR_BASH/terver" << 'EOF'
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
EOF
    fi
    
    if [[ -d "$COMPLETION_DIR_ZSH" ]]; then
        cat > "$COMPLETION_DIR_ZSH/_terver" << 'EOF'
#compdef terver

_terver() {
    local -a options
    local -a commands
    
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
EOF
    fi
    
    # Create uninstaller
    echo "Creating uninstaller..."
    cat > "$INSTALL_DIR/uninstall.sh" << 'EOF'
#!/bin/bash
# Terver Uninstaller

if [[ $EUID -ne 0 ]]; then
    echo "This uninstaller requires root privileges."
    exec sudo "$0" "$@"
fi

echo "Removing Terver..."

# Remove binary and symlink
rm -f "/usr/local/bin/terver"
rm -f "/opt/terver/terver"

# Remove desktop entry
rm -f "/usr/share/applications/terver.desktop"

# Remove icon
rm -f "/usr/share/icons/hicolor/256x256/apps/terver.png"

# Remove shell completions
rm -f "/etc/bash_completion.d/terver"
rm -f "/usr/share/zsh/site-functions/_terver"

# Remove install directory (but preserve user config if desired)
read -p "Remove user configuration and server data? (y/N): " REMOVE_DATA
if [[ "$REMOVE_DATA" == "y" || "$REMOVE_DATA" == "Y" ]]; then
    rm -rf "/opt/terver"
else
    # Only remove installed files, keep user data
    find "/opt/terver" -mindepth 1 -maxdepth 1 ! -name "servers" ! -name "config.toml" -exec rm -rf {} +
fi

echo "Terver has been uninstalled."
EOF
    chmod +x "$INSTALL_DIR/uninstall.sh"
    
    # Verify installation
    echo "Verifying installation..."
    if command -v terver &> /dev/null; then
        echo -e "${GREEN}${BOLD}=============================================="
        echo -e "    Installation Complete!"
        echo -e "==============================================${NC}"
        echo ""
        echo -e "Terver has been installed to: ${CYAN}$INSTALL_DIR${NC}"
        echo -e "Binary linked to: ${CYAN}$BIN_DIR/terver${NC}"
        echo ""
        echo -e "You can now run ${GREEN}terver${NC} from any terminal!"
        echo ""
        echo -e "To uninstall, run: ${YELLOW}sudo /opt/terver/uninstall.sh${NC}"
        echo ""
        
        # Show version
        terver --version 2>/dev/null || echo "Run 'terver --help' for usage information."
    else
        echo -e "${RED}Warning: 'terver' command not found in PATH.${NC}"
        echo -e "You may need to restart your shell or run: ${YELLOW}source ~/.bashrc${NC}"
        exit 1
    fi
}

main() {
    print_header
    
    # Check if already installed
    if [[ -f "$INSTALL_DIR/terver" ]] || command -v terver &> /dev/null; then
        echo -e "${YELLOW}Terver appears to be already installed.${NC}"
        read -p "Do you want to reinstall? (y/N): " REINSTALL
        if [[ "$REINSTALL" != "y" && "$REINSTALL" != "Y" ]]; then
            echo "Installation cancelled."
            exit 0
        fi
    fi
    
    require_acceptance
    check_root
    install_terver
}

main "$@"