#!/usr/bin/env bash

# Exit immediately if a command exits with a non-zero status
set -e

# ==========================================
# Configuration
# ==========================================
# Crate name that produces the cdylib
CRATE_NAME="gamemode"

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

echo -e "${GREEN}=== Open.MP Rust Gamemode Deploy Script ===${NC}"

# ==========================================
# 1. Argument Validation
# ==========================================
if [ "$#" -ne 1 ]; then
    echo -e "${RED}Error: Missing destination path.${NC}"
    echo -e "Usage: $0 <destination_server_path>"
    echo -e "Example: $0 /path/to/open.mp-server"
    exit 1
fi

DEST_PATH="$1"

# Automatically resolve the absolute path
DEST_PATH=$(readlink -f "$DEST_PATH" 2>/dev/null || realpath "$DEST_PATH" 2>/dev/null || echo "$DEST_PATH")

if [ ! -d "$DEST_PATH" ]; then
    echo -e "${RED}Error: Destination path '$DEST_PATH' does not exist or is not a directory.${NC}"
    exit 1
fi

# ==========================================
# 2. OS Detection (Dynamic Extension)
# ==========================================
OS_NAME=$(uname -s)
LIB_PREFIX="lib"
LIB_EXT=".so"

case "$OS_NAME" in
    Linux*)     
        OS_TYPE="Linux"
        ;;
    Darwin*)    
        OS_TYPE="Mac"
        LIB_EXT=".dylib"
        ;;
    CYGWIN*|MINGW*|MSYS*) 
        OS_TYPE="Windows"
        LIB_PREFIX=""
        LIB_EXT=".dll"
        ;;
    *)          
        OS_TYPE="UNKNOWN"
        echo -e "${YELLOW}Warning: Unknown OS '$OS_NAME', defaulting to .so extension.${NC}"
        ;;
esac

echo -e "${YELLOW}Detected OS:${NC} $OS_TYPE"

# ==========================================
# 3. Build Project
# ==========================================
TARGET="i686-unknown-linux-gnu"
echo -e "${YELLOW}Building the project in release mode for target ${TARGET}...${NC}"
# Use cross build. If cross is not found it will exit due to `set -e`
command -v cross >/dev/null 2>&1 || { echo -e "${RED}Error: cross is not installed. Please run 'cargo install cross'.${NC}" >&2; exit 1; }
CC="gcc -m32" AR="gcc-ar" cross build --release --target "$TARGET"

# ==========================================
# 4. Locate Compiled Library
# ==========================================
# Rust replaces hyphens with underscores in library names automatically
LIB_BASENAME="${CRATE_NAME//-/_}"
LIB_FILE_NAME="${LIB_PREFIX}${LIB_BASENAME}${LIB_EXT}"
# Cross puts output in target/<target_name>/release/
SRC_LIB_PATH="target/${TARGET}/release/${LIB_FILE_NAME}"

if [ ! -f "$SRC_LIB_PATH" ]; then
    echo -e "${RED}Error: Compiled library not found at '$SRC_LIB_PATH'.${NC}"
    echo -e "${YELLOW}Did the build fail, or is the cdylib name different in Cargo.toml?${NC}"
    exit 1
fi

# ==========================================
# 5. Determine Destination Directory
# ==========================================
# open.mp uses 'components/', SAMP uses 'plugins/'
if [ -d "$DEST_PATH/components" ]; then
    TARGET_DIR="$DEST_PATH/components"
elif [ -d "$DEST_PATH/plugins" ]; then
    TARGET_DIR="$DEST_PATH/plugins"
else
    echo -e "${YELLOW}No 'components' or 'plugins' directory found. Creating 'components' directory...${NC}"
    mkdir -p "$DEST_PATH/components"
    TARGET_DIR="$DEST_PATH/components"
fi

# ==========================================
# 6. Deploy
# ==========================================
echo -e "${YELLOW}Deploying '${LIB_FILE_NAME}' to '${TARGET_DIR}'...${NC}"

# Remove the old file if it exists to prevent 'Text file busy' errors if the server is running (Linux)
if [ -f "$TARGET_DIR/$LIB_FILE_NAME" ]; then
    rm -f "$TARGET_DIR/$LIB_FILE_NAME" || echo -e "${YELLOW}Warning: Could not remove existing file. Server might be running?${NC}"
fi

cp -f "$SRC_LIB_PATH" "$TARGET_DIR/"

# ==========================================
# 7. Deploy Additional Directories & Files
# ==========================================
echo -e "${YELLOW}Deploying additional required files and directories...${NC}"

# List of folders/files to copy to the server root
# EXTRAS=("contents" "scriptfiles" ".env") - removed diesel.toml and migrations
EXTRAS=("gamemode/contents" "gamemode/scriptfiles" ".env" "gamemode/config.json" "gamemode/bans.json" "gamemode/bans.json")

for item in "${EXTRAS[@]}"; do
    if [ -e "$item" ]; then
        echo -e "  -> Copying '$item' to '$DEST_PATH/'"
        cp -R "$item" "$DEST_PATH/"
    else
        echo -e "  -> ${YELLOW}Warning:${NC} '$item' not found, skipping."
    fi
done

echo -e "\n${GREEN}Deployment successful!${NC}"
echo -e "${YELLOW}Library Path:${NC} $TARGET_DIR/$LIB_FILE_NAME"
echo -e "\n${GREEN}Remember to verify your server's config.json / server.cfg so it successfully loads the component.${NC}"
