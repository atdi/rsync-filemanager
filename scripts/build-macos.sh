#!/bin/bash
# Build macOS .app bundle and .dmg installer for Hetzner Storage Box
# Usage: ./scripts/build-macos.sh [--skip-build] [--skip-dmg]

set -euo pipefail

# Configuration
APP_NAME="HetznerStorageBox"
APP_DISPLAY_NAME="Hetzner Storage Box"
BUNDLE_ID="com.aurelavramescu.hetznerstoragebox"
VERSION="0.1.0"
BINARY_NAME="HetznerStorageBox"

# Paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
BUILD_DIR="$PROJECT_DIR/target/release"
PACKAGING_DIR="$PROJECT_DIR/packaging"
DIST_DIR="$PROJECT_DIR/dist"
APP_BUNDLE="$DIST_DIR/$APP_DISPLAY_NAME.app"
DMG_PATH="$DIST_DIR/$APP_DISPLAY_NAME-$VERSION.dmg"

# Parse arguments
SKIP_BUILD=false
SKIP_DMG=false
for arg in "$@"; do
    case $arg in
        --skip-build) SKIP_BUILD=true ;;
        --skip-dmg) SKIP_DMG=true ;;
    esac
done

echo "=== Hetzner Storage Box — macOS Build ==="
echo "Project: $PROJECT_DIR"
echo "Version: $VERSION"
echo ""

# Step 1: Build release binary
build_binary() {
    echo "[1/4] Building release binary..."
    cd "$PROJECT_DIR"
    cargo build --release
    echo "      Binary: $BUILD_DIR/$BINARY_NAME"
    echo ""
}

# Step 2: Create .app bundle
create_app_bundle() {
    echo "[2/4] Creating .app bundle..."
    
    # Clean previous build
    rm -rf "$APP_BUNDLE"
    
    # Create bundle structure
    mkdir -p "$APP_BUNDLE/Contents/MacOS"
    mkdir -p "$APP_BUNDLE/Contents/Resources"
    
    # Copy binary
    cp "$BUILD_DIR/$BINARY_NAME" "$APP_BUNDLE/Contents/MacOS/$BINARY_NAME"
    chmod +x "$APP_BUNDLE/Contents/MacOS/$BINARY_NAME"
    
    # Copy Info.plist
    cp "$PACKAGING_DIR/Info.plist" "$APP_BUNDLE/Contents/Info.plist"
    
    # Copy icon if it exists
    if [ -f "$PACKAGING_DIR/AppIcon.icns" ]; then
        cp "$PACKAGING_DIR/AppIcon.icns" "$APP_BUNDLE/Contents/Resources/AppIcon.icns"
        echo "      Icon: AppIcon.icns"
    else
        echo "      Icon: (none — add packaging/AppIcon.icns)"
    fi
    
    echo "      Bundle: $APP_BUNDLE"
    echo ""
}

# Step 3: Create a simple app icon (placeholder)
create_icon() {
    echo "[3/4] Checking app icon..."
    if [ ! -f "$PACKAGING_DIR/AppIcon.icns" ]; then
        echo "      No icon found. Skipping icon (add packaging/AppIcon.icns for a custom icon)."
        # To create an icon:
        # 1. Create a 1024x1024 PNG named icon.png
        # 2. Run: mkdir AppIcon.iconset && sips -z 16 16     icon.png --out AppIcon.iconset/icon_16x16.png
        #          sips -z 32 32     icon.png --out AppIcon.iconset/icon_32x32.png
        #          sips -z 128 128   icon.png --out AppIcon.iconset/icon_128x128.png
        #          sips -z 256 256   icon.png --out AppIcon.iconset/icon_256x256.png
        #          sips -z 512 512   icon.png --out AppIcon.iconset/icon_512x512.png
        #          cp icon.png AppIcon.iconset/icon_1024x1024.png
        # 3. Run: iconutil -c icns AppIcon.iconset -o packaging/AppIcon.icns
    else
        echo "      Found: AppIcon.icns"
    fi
    echo ""
}

# Step 4: Create .dmg installer
create_dmg() {
    echo "[4/4] Creating .dmg installer..."
    
    # Remove old DMG
    rm -f "$DMG_PATH"
    
    # Create a temporary directory for DMG contents
    DMG_SRC="$DIST_DIR/dmg-src"
    rm -rf "$DMG_SRC"
    mkdir -p "$DMG_SRC"
    
    # Copy app bundle
    cp -R "$APP_BUNDLE" "$DMG_SRC/"
    
    # Create Applications symlink for drag-and-drop install
    ln -s /Applications "$DMG_SRC/Applications"
    
    # Create DMG using hdiutil
    hdiutil create -volname "$APP_DISPLAY_NAME" \
        -srcfolder "$DMG_SRC" \
        -ov -format UDZO \
        "$DMG_PATH"
    
    # Cleanup
    rm -rf "$DMG_SRC"
    
    echo "      DMG: $DMG_PATH"
    echo ""
}

# Main execution
echo ""
if [ "$SKIP_BUILD" = false ]; then
    build_binary
else
    echo "[1/4] Skipping build (--skip-build)"
    echo ""
fi

create_app_bundle
create_icon

if [ "$SKIP_DMG" = false ]; then
    create_dmg
else
    echo "[4/4] Skipping DMG creation (--skip-dmg)"
    echo ""
fi

echo "=== Build Complete ==="
echo ""
echo "App bundle: $APP_BUNDLE"
if [ "$SKIP_DMG" = false ]; then
    echo "Installer:  $DMG_PATH"
fi
echo ""
echo "To install: open $DMG_PATH and drag $APP_DISPLAY_NAME.app to Applications"
