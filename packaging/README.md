# macOS Packaging

This directory contains files for building the macOS application bundle and installer.

## Files

- `Info.plist` — Application metadata (bundle ID, version, display name, etc.)
- `AppIcon.icns` — Application icon (optional, add your own)

## Building

Run from the project root:

```bash
./scripts/build-macos.sh
```

Options:
- `--skip-build` — Skip `cargo build --release` (use existing binary)
- `--skip-dmg` — Only create the .app bundle, skip the .dmg

## Output

- `dist/Hetzner Storage Box.app` — macOS application bundle
- `dist/Hetzner Storage Box-0.1.0.dmg` — Drag-and-drop installer

## Adding a Custom Icon

1. Create a 1024x1024 PNG icon
2. Generate the iconset:
   ```bash
   mkdir packaging/AppIcon.iconset
   sips -z 16 16     icon.png --out packaging/AppIcon.iconset/icon_16x16.png
   sips -z 32 32     icon.png --out packaging/AppIcon.iconset/icon_32x32.png
   sips -z 128 128   icon.png --out packaging/AppIcon.iconset/icon_128x128.png
   sips -z 256 256   icon.png --out packaging/AppIcon.iconset/icon_256x256.png
   sips -z 512 512   icon.png --out packaging/AppIcon.iconset/icon_512x512.png
   cp icon.png packaging/AppIcon.iconset/icon_1024x1024.png
   iconutil -c icns packaging/AppIcon.iconset -o packaging/AppIcon.icns
   ```
3. Rebuild: `./scripts/build-macos.sh --skip-build`

## Code Signing & Notarization (for distribution outside App Store)

To distribute outside the App Store, you'll need to:

1. **Sign the app**:
   ```bash
   codesign --deep --force --verify --verbose \
     --sign "Developer ID Application: Your Name (TEAM_ID)" \
     "dist/Hetzner Storage Box.app"
   ```

2. **Notarize the DMG**:
   ```bash
   xcrun notarytool submit "dist/Hetzner Storage Box-0.1.0.dmg" \
     --apple-id "your@email.com" \
     --team-id "TEAM_ID" \
     --password "app-specific-password" \
     --wait
   ```

3. **Staple the ticket**:
   ```bash
   xcrun stapler staple "dist/Hetzner Storage Box-0.1.0.dmg"
   ```
