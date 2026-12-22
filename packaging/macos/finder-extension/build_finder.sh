#!/bin/sh
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
INSTALL_DIR="${INSTALL_DIR:-$HOME/Applications}"
APP="$INSTALL_DIR/ThrowToTrash.app"
APPEX="$APP/Contents/PlugIns/ThrowToTrashFinder.appex"
IDENTITY="${CODESIGN_IDENTITY:--}"
MIN_MACOS="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
ARCH="$(uname -m)"
TARGET="${ARCH}-apple-macos${MIN_MACOS}"

if [ "${1:-}" = "--uninstall" ]; then
    pluginkit -e ignore -i com.throwtotrash.app.finder 2>/dev/null || true
    pluginkit -r "$APPEX" 2>/dev/null || true
    rm -rf "$APP"
    killall Finder 2>/dev/null || true
    echo "Removed ThrowToTrash.app and its Finder Sync Extension."
    exit 0
fi

BINARY="${1:-}"
if [ -z "$BINARY" ]; then
    if [ -x "$ROOT/target/release/throw-trash" ]; then
        BINARY="$ROOT/target/release/throw-trash"
    elif [ -x "$HOME/Library/Application Support/ThrowToTrash/throw-trash" ]; then
        BINARY="$HOME/Library/Application Support/ThrowToTrash/throw-trash"
    else
        echo "Usage: $0 /path/to/throw-trash" >&2
        echo "Build first with: cargo build --release --locked -p throw-trash" >&2
        exit 1
    fi
fi

if [ ! -x "$BINARY" ]; then
    echo "Binary is not executable: $BINARY" >&2
    exit 1
fi

SDK="$(xcrun --show-sdk-path)"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$APPEX/Contents/MacOS"

cp "$HERE/HostApp/Info.plist" "$APP/Contents/Info.plist"
cp "$HERE/FinderSync/Info.plist" "$APPEX/Contents/Info.plist"
install -m755 "$BINARY" "$APP/Contents/Resources/throw-trash"

echo "Compiling host app ($TARGET)..."
swiftc \
    -target "$TARGET" \
    -sdk "$SDK" \
    -framework Cocoa \
    -O \
    -o "$APP/Contents/MacOS/ThrowToTrash" \
    "$HERE/HostApp/main.swift"

echo "Compiling Finder Sync Extension ($TARGET)..."
swiftc \
    -target "$TARGET" \
    -sdk "$SDK" \
    -module-name ThrowToTrashFinder \
    -parse-as-library \
    -application-extension \
    -framework Cocoa \
    -framework FinderSync \
    -Xlinker -e -Xlinker _NSExtensionMain \
    -O \
    -o "$APPEX/Contents/MacOS/ThrowToTrashFinder" \
    "$HERE/FinderSync/FinderSync.swift"

echo "Signing bundle with identity: $IDENTITY"
codesign --force --sign "$IDENTITY" "$APP/Contents/Resources/throw-trash"
codesign --force --sign "$IDENTITY" \
    --entitlements "$HERE/FinderSync/FinderSync.entitlements" \
    "$APPEX/Contents/MacOS/ThrowToTrashFinder"
codesign --force --sign "$IDENTITY" \
    --entitlements "$HERE/FinderSync/FinderSync.entitlements" \
    "$APPEX"
codesign --force --sign "$IDENTITY" "$APP"

LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [ -x "$LSREG" ]; then
    "$LSREG" -f "$APP"
fi

pluginkit -a "$APPEX" || true
pluginkit -e use -i com.throwtotrash.app.finder || true
killall Finder 2>/dev/null || true

echo "Installed: $APP"
echo "If 'Throw to Trash' does not appear in Finder's right-click menu:"
echo "  System Settings -> General -> Login Items & Extensions -> Finder Extensions -> enable Throw to Trash"
