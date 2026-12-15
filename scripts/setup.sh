#!/usr/bin/env bash
# ==============================================================================
# Kora Programming Language & Framework — Automated Setup & System Installer
# Official Repo: https://github.com/Kora-lang/kora-framework
# Official Site: https://www.kora-lang.org/
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Kora-lang/kora-framework/main/install.sh | bash
#   ./install.sh [--yes | --clean | --uninstall]
#
# Installs:
#  1. `kora` native release binary into ~/.local/bin (and /usr/local/bin if root)
#  2. Linux FreeDesktop Shared MIME database (text/x-kora for *.kora & *.kr)
#  3. Shell Auto-Completions (Bash, Zsh, Fish)
#  4. Editor extension (kora-framework.kora-vscode) for VS Code, Cursor & Antigravity
# ==============================================================================

set -euo pipefail

KORA_REPO="Kora-lang/kora-framework"
KORA_RELEASES_BASE="https://github.com/${KORA_REPO}/releases/latest/download"
KORA_RAW_BASE="https://raw.githubusercontent.com/${KORA_REPO}/main"

COLOR_BLUE='\033[0;34m'
COLOR_GREEN='\033[0;32m'
COLOR_CYAN='\033[0;36m'
COLOR_YELLOW='\033[1;33m'
COLOR_RED='\033[0;31m'
COLOR_RESET='\033[0m'

TMP_WORK_DIR=""
cleanup() {
    if [[ -n "$TMP_WORK_DIR" && -d "$TMP_WORK_DIR" ]]; then
        rm -rf "$TMP_WORK_DIR"
    fi
}
trap cleanup EXIT

# Resolve repository root safely (handles both local execution and `curl | bash`)
ROOT_DIR=""
if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
    SOURCE="${BASH_SOURCE[0]}"
    while [[ -h "$SOURCE" ]]; do
        DIR="$(cd -P "$(dirname "$SOURCE")" >/dev/null 2>&1 && pwd)"
        SOURCE="$(readlink "$SOURCE")"
        [[ "$SOURCE" != /* ]] && SOURCE="$DIR/$SOURCE"
    done
    SCRIPT_DIR="$(cd -P "$(dirname "$SOURCE")" >/dev/null 2>&1 && pwd)"
    if [[ -f "$SCRIPT_DIR/Cargo.toml" && -f "$SCRIPT_DIR/crates/kora-cli/Cargo.toml" ]]; then
        ROOT_DIR="$SCRIPT_DIR"
    elif [[ -f "$SCRIPT_DIR/../Cargo.toml" && -f "$SCRIPT_DIR/../crates/kora-cli/Cargo.toml" ]]; then
        ROOT_DIR="$(cd -P "$SCRIPT_DIR/.." >/dev/null 2>&1 && pwd)"
    fi
fi

BIN_TARGET_DIR="$HOME/.local/bin"
MIME_TARGET_DIR="$HOME/.local/share/mime/packages"
COMPLETION_TARGET_DIR="$HOME/.local/share/bash-completion/completions"
OS_NAME="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH_RAW="$(uname -m)"
ARG1="${1:-}"

do_uninstall() {
    if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/scripts/uninstall.sh" ]]; then
        "$ROOT_DIR/scripts/uninstall.sh"
        return
    fi
    echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
    echo -e "${COLOR_RED}  Kora Language & Framework — System Uninstaller${COLOR_RESET}"
    echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
    echo -e "\n${COLOR_BLUE}[1/4] Removing Kora binaries...${COLOR_RESET}"
    rm -f "$HOME/.local/bin/kora"
    if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
        rm -f "/usr/local/bin/kora"
    fi
    echo -e "${COLOR_GREEN}OK: Binary removed from ~/.local/bin/kora${COLOR_RESET}"

    echo -e "\n${COLOR_BLUE}[2/4] Removing shell auto-completions...${COLOR_RESET}"
    rm -f "$HOME/.local/share/bash-completion/completions/kora"
    rm -f "$HOME/.zsh/completion/_kora"
    rm -f "$HOME/.config/fish/completions/kora.fish"
    echo -e "${COLOR_GREEN}OK: Shell completions removed (Bash, Zsh, Fish).${COLOR_RESET}"

    echo -e "\n${COLOR_BLUE}[3/4] Removing Linux Shared MIME registrations...${COLOR_RESET}"
    rm -f "$HOME/.local/share/mime/packages/kora.xml"
    if [[ "$OS_NAME" == "linux" ]] && command -v update-mime-database &>/dev/null; then
        update-mime-database "$HOME/.local/share/mime" &>/dev/null || true
    fi
    echo -e "${COLOR_GREEN}OK: MIME registration cleaned.${COLOR_RESET}"

    echo -e "\n${COLOR_BLUE}[4/4] Removing editor extensions...${COLOR_RESET}"
    for EXT_ROOT in \
        "$HOME/.vscode/extensions" \
        "$HOME/.vscode-insiders/extensions" \
        "$HOME/.cursor/extensions" \
        "$HOME/.windsurf/extensions" \
        "$HOME/.antigravity/extensions" \
        "$HOME/.antigravity-ide/extensions"; do
        if [[ -d "$EXT_ROOT" ]]; then
            rm -rf "$EXT_ROOT"/kora-framework.kora-vscode* "$EXT_ROOT"/kora-lang.kora-vscode* "$EXT_ROOT"/kora-vscode
        fi
    done
    echo -e "${COLOR_GREEN}OK: Kora has been cleanly uninstalled from your system.${COLOR_RESET}"
}

# Ensure cargo is accessible if installed via rustup
if ! command -v cargo &>/dev/null; then
    if [[ -f "$HOME/.cargo/env" ]]; then
        # shellcheck disable=SC1090
        . "$HOME/.cargo/env"
    elif [[ -d "$HOME/.cargo/bin" ]]; then
        export PATH="$HOME/.cargo/bin:$PATH"
    fi
fi

# Handle explicit uninstall flag even if binary is already missing
if [[ "$ARG1" == "--uninstall" ]]; then
    do_uninstall
    exit 0
fi

# Check if Kora is already installed
if [[ -f "$BIN_TARGET_DIR/kora" ]] || command -v kora &>/dev/null; then
    INSTALLED_VER="$("$BIN_TARGET_DIR/kora" --version 2>/dev/null || kora --version 2>/dev/null || echo "kora")"

    if [[ "$ARG1" == "--clean" || "$ARG1" == "--reinstall" ]]; then
        echo -e "${COLOR_CYAN}Performing clean fresh reinstall...${COLOR_RESET}"
        do_uninstall
    elif [[ "$ARG1" != "--yes" && "$ARG1" != "-y" ]]; then
        echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
        echo -e "${COLOR_YELLOW}  Kora is already installed on this system (${INSTALLED_VER})${COLOR_RESET}"
        echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
        if [[ -t 0 ]]; then
            echo -e "Choose an action:"
            echo -e "  [1] Update / Refresh installation  (update binary, completions & IDE extension)"
            echo -e "  [2] Clean Reinstall from scratch   (uninstall and perform fresh install)"
            echo -e "  [3] Uninstall Kora from system     (remove binary, completions & IDE tools)"
            echo -e "  [4] Exit / Cancel                  (abort operation)"
            echo ""
            read -rp "Enter choice [1-4] (default: 1): " CHOICE || CHOICE="1"
            CHOICE="${CHOICE:-1}"
        else
            echo -e "${COLOR_CYAN}Non-interactive session detected — updating existing installation automatically.${COLOR_RESET}"
            CHOICE="1"
        fi

        case "$CHOICE" in
            1)
                echo -e "${COLOR_CYAN}Updating existing installation...${COLOR_RESET}"
                ;;
            2)
                echo -e "${COLOR_CYAN}Performing clean fresh reinstall...${COLOR_RESET}"
                do_uninstall
                ;;
            3)
                do_uninstall
                exit 0
                ;;
            4)
                echo -e "${COLOR_CYAN}Operation cancelled by user. Exiting.${COLOR_RESET}"
                exit 0
                ;;
            *)
                echo -e "${COLOR_YELLOW}Invalid choice. Proceeding with standard update.${COLOR_RESET}"
                ;;
        esac
    fi
fi

echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
echo -e "${COLOR_CYAN}  Kora Language & Framework — System Installer (${OS_NAME}/${ARCH_RAW})${COLOR_RESET}"
echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"

TMP_WORK_DIR="$(mktemp -d)"
RELEASE_BIN=""

# 1. Compile Locally (inside repo) or Download Official Release Binary
echo -e "\n${COLOR_BLUE}[1/5] Preparing Kora release binary...${COLOR_RESET}"
if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/Cargo.toml" && -f "$ROOT_DIR/crates/kora-cli/Cargo.toml" ]]; then
    if ! command -v cargo &>/dev/null; then
        echo -e "${COLOR_YELLOW}  Cargo is not installed or not in PATH.${COLOR_RESET}"
        AUTO_INSTALL="y"
        if [[ -t 0 ]]; then
            read -rp "  Install Rust and Cargo via rustup automatically? [Y/n] " AUTO_INSTALL || AUTO_INSTALL="y"
            AUTO_INSTALL="${AUTO_INSTALL:-y}"
        fi
        if [[ "$AUTO_INSTALL" =~ ^[Yy] ]]; then
            echo -e "${COLOR_CYAN}  Installing Rust toolchain (rustup)...${COLOR_RESET}"
            if command -v curl &>/dev/null; then
                curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
            elif command -v wget &>/dev/null; then
                wget -qO- https://sh.rustup.rs | sh -s -- -y
            fi
            if [[ -f "$HOME/.cargo/env" ]]; then
                # shellcheck disable=SC1090
                . "$HOME/.cargo/env"
            fi
        fi
    fi

    if command -v cargo &>/dev/null; then
        echo -e "${COLOR_CYAN}  Building native release binary from local workspace with Cargo...${COLOR_RESET}"
        (cd "$ROOT_DIR" && cargo build --release -p kora-cli)
        RELEASE_BIN="$ROOT_DIR/target/release/kora"
    else
        echo -e "${COLOR_YELLOW}  Cargo unavailable. Fetching precompiled release binary...${COLOR_RESET}"
    fi
fi

if [[ -z "$RELEASE_BIN" || ! -f "$RELEASE_BIN" ]]; then
    echo -e "${COLOR_CYAN}  Fetching precompiled release binary from GitHub Releases...${COLOR_RESET}"
    case "$ARCH_RAW" in
        x86_64|amd64) ARCH="x86_64" ;;
        aarch64|arm64)
            if [[ "$OS_NAME" == "darwin" ]]; then
                ARCH="arm64"
            else
                ARCH="aarch64"
            fi
            ;;
        *) ARCH="x86_64" ;;
    esac

    TARBALL="kora-latest-${OS_NAME}-${ARCH}.tar.gz"
    DOWNLOAD_URL="${KORA_RELEASES_BASE}/${TARBALL}"

    if command -v curl &>/dev/null && curl -fsSL "$DOWNLOAD_URL" -o "$TMP_WORK_DIR/$TARBALL" 2>/dev/null; then
        tar -xzf "$TMP_WORK_DIR/$TARBALL" -C "$TMP_WORK_DIR"
        if [[ -f "$TMP_WORK_DIR/kora" ]]; then
            RELEASE_BIN="$TMP_WORK_DIR/kora"
        fi
    elif command -v wget &>/dev/null && wget -qO "$TMP_WORK_DIR/$TARBALL" "$DOWNLOAD_URL" 2>/dev/null; then
        tar -xzf "$TMP_WORK_DIR/$TARBALL" -C "$TMP_WORK_DIR"
        if [[ -f "$TMP_WORK_DIR/kora" ]]; then
            RELEASE_BIN="$TMP_WORK_DIR/kora"
        fi
    fi

    if [[ -z "$RELEASE_BIN" || ! -f "$RELEASE_BIN" ]]; then
        if command -v cargo &>/dev/null && command -v git &>/dev/null; then
            echo -e "${COLOR_YELLOW}  Precompiled archive for ${OS_NAME}-${ARCH} unavailable; building from git source...${COLOR_RESET}"
            git clone --depth 1 "https://github.com/${KORA_REPO}.git" "$TMP_WORK_DIR/kora-src"
            (cd "$TMP_WORK_DIR/kora-src" && cargo build --release -p kora-cli)
            RELEASE_BIN="$TMP_WORK_DIR/kora-src/target/release/kora"
            ROOT_DIR="$TMP_WORK_DIR/kora-src"
        else
            echo -e "${COLOR_RED}error: could not download ${DOWNLOAD_URL} and cargo/git is not installed.${COLOR_RESET}"
            echo -e "${COLOR_YELLOW}Install Rust (https://rustup.rs) or download a release manually from:${COLOR_RESET}"
            echo -e "${COLOR_CYAN}https://github.com/${KORA_REPO}/releases${COLOR_RESET}"
            exit 1
        fi
    fi
fi

if [[ ! -f "$RELEASE_BIN" ]]; then
    echo -e "${COLOR_RED}error: release binary missing at $RELEASE_BIN${COLOR_RESET}"
    exit 1
fi
echo -e "${COLOR_GREEN}OK: Release binary ready: $RELEASE_BIN${COLOR_RESET}"

# 2. Install Binary into ~/.local/bin
echo -e "\n${COLOR_BLUE}[2/5] Installing 'kora' into user path ($BIN_TARGET_DIR)...${COLOR_RESET}"
mkdir -p "$BIN_TARGET_DIR"
cp -f "$RELEASE_BIN" "$BIN_TARGET_DIR/kora"
chmod +x "$BIN_TARGET_DIR/kora"

if [[ "$OS_NAME" == "darwin" ]] && command -v xattr &>/dev/null; then
    xattr -d com.apple.quarantine "$BIN_TARGET_DIR/kora" 2>/dev/null || true
fi

# Ensure ~/.local/bin is in PATH across shell configs (idempotent)
if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
    echo -e "${COLOR_CYAN}  Adding ~/.local/bin to shell PATH configuration...${COLOR_RESET}"
    PATH_LINE='export PATH="$HOME/.local/bin:$PATH"'
    for RC_FILE in "$HOME/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile"; do
        if [[ -f "$RC_FILE" ]] && ! grep -Fq '$HOME/.local/bin' "$RC_FILE"; then
            echo "$PATH_LINE" >> "$RC_FILE"
        fi
    done
    export PATH="$HOME/.local/bin:$PATH"
fi
echo -e "${COLOR_GREEN}OK: Binary installed at: $BIN_TARGET_DIR/kora${COLOR_RESET}"

if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    cp -f "$RELEASE_BIN" /usr/local/bin/kora
    chmod +x /usr/local/bin/kora
    echo -e "${COLOR_GREEN}OK: Global system binary installed at: /usr/local/bin/kora${COLOR_RESET}"
fi

# 3. Register Linux Shared MIME Database for .kora & .kr
echo -e "\n${COLOR_BLUE}[3/5] Registering file-type metadata for .kora & .kr...${COLOR_RESET}"
if [[ "$OS_NAME" == "linux" ]]; then
    mkdir -p "$MIME_TARGET_DIR"
    if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/integrations/linux/kora.xml" ]]; then
        cp -f "$ROOT_DIR/integrations/linux/kora.xml" "$MIME_TARGET_DIR/kora.xml"
    elif command -v curl &>/dev/null; then
        curl -fsSL "${KORA_RAW_BASE}/integrations/linux/kora.xml" -o "$MIME_TARGET_DIR/kora.xml" 2>/dev/null || true
    fi
    if [[ -f "$MIME_TARGET_DIR/kora.xml" ]] && command -v update-mime-database &>/dev/null; then
        update-mime-database "$HOME/.local/share/mime" &>/dev/null || true
        echo -e "${COLOR_GREEN}OK: MIME database updated: text/x-kora (*.kora, *.kr).${COLOR_RESET}"
    fi
else
    echo -e "${COLOR_CYAN}  Skipping Linux FreeDesktop MIME database on ${OS_NAME}.${COLOR_RESET}"
fi

# 4. Install Shell Completions (Bash, Zsh, Fish)
echo -e "\n${COLOR_BLUE}[4/5] Installing shell completions...${COLOR_RESET}"
mkdir -p "$COMPLETION_TARGET_DIR"
if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/integrations/completions/kora.bash" ]]; then
    cp -f "$ROOT_DIR/integrations/completions/kora.bash" "$COMPLETION_TARGET_DIR/kora"
    echo -e "${COLOR_GREEN}OK: Bash completion installed.${COLOR_RESET}"
elif command -v curl &>/dev/null; then
    if curl -fsSL "${KORA_RAW_BASE}/integrations/completions/kora.bash" -o "$COMPLETION_TARGET_DIR/kora" 2>/dev/null; then
        echo -e "${COLOR_GREEN}OK: Bash completion downloaded.${COLOR_RESET}"
    fi
fi

ZSH_COMPLETION_DIR="$HOME/.zsh/completion"
if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/integrations/completions/_kora" ]]; then
    mkdir -p "$ZSH_COMPLETION_DIR"
    cp -f "$ROOT_DIR/integrations/completions/_kora" "$ZSH_COMPLETION_DIR/_kora"
    echo -e "${COLOR_GREEN}OK: Zsh completion installed.${COLOR_RESET}"
elif command -v curl &>/dev/null && [[ -d "$HOME/.zsh" || "${SHELL:-}" == *"zsh"* ]]; then
    mkdir -p "$ZSH_COMPLETION_DIR"
    curl -fsSL "${KORA_RAW_BASE}/integrations/completions/_kora" -o "$ZSH_COMPLETION_DIR/_kora" 2>/dev/null && \
        echo -e "${COLOR_GREEN}OK: Zsh completion downloaded.${COLOR_RESET}" || true
fi

FISH_COMPLETION_DIR="$HOME/.config/fish/completions"
if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/integrations/completions/kora.fish" ]]; then
    mkdir -p "$FISH_COMPLETION_DIR"
    cp -f "$ROOT_DIR/integrations/completions/kora.fish" "$FISH_COMPLETION_DIR/kora.fish"
    echo -e "${COLOR_GREEN}OK: Fish completion installed.${COLOR_RESET}"
elif command -v curl &>/dev/null && command -v fish &>/dev/null; then
    mkdir -p "$FISH_COMPLETION_DIR"
    curl -fsSL "${KORA_RAW_BASE}/integrations/completions/kora.fish" -o "$FISH_COMPLETION_DIR/kora.fish" 2>/dev/null && \
        echo -e "${COLOR_GREEN}OK: Fish completion downloaded.${COLOR_RESET}" || true
fi

# 5. Install / Update VS Code, Cursor, Windsurf & Antigravity Extension
# Note: Material Icon Theme compatibility is handled non-destructively inside
# `kora-icon-sync.js` via VS Code User Settings — never mutating third-party extension dirs.
echo -e "\n${COLOR_BLUE}[5/5] Installing Kora IDE extension (kora-framework.kora-vscode)...${COLOR_RESET}"

EXT_PUBLISHER="kora-framework"
EXT_ID="kora-framework.kora-vscode"
EXT_VERSION="0.13.0"
VSIX_PATH="$TMP_WORK_DIR/kora-vscode-latest.vsix"

if [[ -n "$ROOT_DIR" && -f "$ROOT_DIR/integrations/vscode/package.json" ]]; then
    if command -v python3 &>/dev/null; then
        EXT_VERSION="$(python3 -c "import json; print(json.load(open('$ROOT_DIR/integrations/vscode/package.json'))['version'])" 2>/dev/null || echo "0.13.0")"
        EXT_PUBLISHER="$(python3 -c "import json; print(json.load(open('$ROOT_DIR/integrations/vscode/package.json'))['publisher'])" 2>/dev/null || echo "kora-framework")"
        EXT_ID="${EXT_PUBLISHER}.kora-vscode"
    fi
    if [[ -f "$ROOT_DIR/integrations/vscode/scripts/install-local.py" ]] && command -v python3 &>/dev/null; then
        python3 "$ROOT_DIR/integrations/vscode/scripts/install-local.py" || true
    fi
    if [[ -f "$ROOT_DIR/integrations/vscode/kora-vscode-${EXT_VERSION}.vsix" ]]; then
        VSIX_PATH="$ROOT_DIR/integrations/vscode/kora-vscode-${EXT_VERSION}.vsix"
    fi
else
    # Remote install: download official pre-packaged .vsix from GitHub Releases
    if command -v curl &>/dev/null; then
        curl -fsSL "${KORA_RELEASES_BASE}/kora-vscode-latest.vsix" -o "$VSIX_PATH" 2>/dev/null || true
    elif command -v wget &>/dev/null; then
        wget -qO "$VSIX_PATH" "${KORA_RELEASES_BASE}/kora-vscode-latest.vsix" 2>/dev/null || true
    fi
fi

# 5.1 Install via editor CLI when available
for EDITOR_BIN in code code-insiders cursor codium windsurf antigravity; do
    if command -v "$EDITOR_BIN" &>/dev/null; then
        echo -e "${COLOR_CYAN}  Found editor CLI: $EDITOR_BIN${COLOR_RESET}"
        if [[ -f "$VSIX_PATH" ]]; then
            "$EDITOR_BIN" --install-extension "$VSIX_PATH" --force &>/dev/null && \
                echo -e "${COLOR_GREEN}OK: Extension installed into $EDITOR_BIN via VSIX.${COLOR_RESET}" || true
        else
            "$EDITOR_BIN" --install-extension "$EXT_ID" --force &>/dev/null && \
                echo -e "${COLOR_GREEN}OK: Extension installed into $EDITOR_BIN via Marketplace.${COLOR_RESET}" || true
        fi
    fi
done

# 5.2 Extract VSIX cleanly into existing IDE extension directories if CLI was unavailable
if [[ -f "$VSIX_PATH" ]] && command -v unzip &>/dev/null; then
    TMP_EXT="$TMP_WORK_DIR/vsix-unpacked"
    mkdir -p "$TMP_EXT"
    if unzip -q -o "$VSIX_PATH" -d "$TMP_EXT" 2>/dev/null && [[ -d "$TMP_EXT/extension" ]]; then
        for EXT_ROOT in \
            "$HOME/.vscode/extensions" \
            "$HOME/.vscode-insiders/extensions" \
            "$HOME/.cursor/extensions" \
            "$HOME/.windsurf/extensions" \
            "$HOME/.antigravity/extensions" \
            "$HOME/.antigravity-ide/extensions"; do
            if [[ -d "$EXT_ROOT" ]]; then
                rm -rf "$EXT_ROOT"/kora-lang.kora-vscode* 2>/dev/null || true
                DEST="$EXT_ROOT/${EXT_ID}-${EXT_VERSION}"
                mkdir -p "$DEST"
                cp -rf "$TMP_EXT/extension/"* "$DEST/" 2>/dev/null || true
            fi
        done
        echo -e "${COLOR_GREEN}OK: Extension synchronized across detected IDE profiles.${COLOR_RESET}"
    fi
fi

# Verification
echo -e "\n${COLOR_CYAN}================================================================${COLOR_RESET}"
echo -e "${COLOR_GREEN}  Kora Environment Setup Completed Successfully${COLOR_RESET}"
echo -e "${COLOR_CYAN}================================================================${COLOR_RESET}"
echo -e "Installed Version: $("${BIN_TARGET_DIR}/kora" --version 2>/dev/null || echo "kora")"
echo -e "Available Commands: check, run, build, watch, fmt, test, bench, db, pkg, init, doctor, version"
echo -e "File Extensions: .kora, .kr, and Angular-style .page/.component/.layout/.view templates"
echo -e "Official Portal: https://www.kora-lang.org/"
echo -e "\nRun 'kora doctor' or 'kora --help' in your terminal."
