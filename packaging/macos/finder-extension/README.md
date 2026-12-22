# macOS Finder Sync Extension (top-level right-click menu)

This adds **Throw to Trash** directly to the **top-level Finder context menu** (next to *Move to Trash*, *Get Info*, etc.), instead of inside the **Quick Actions** submenu.

## Why two pieces?

macOS requires every `FIFinderSync` extension (`.appex`) to be sandboxed. Because a sandboxed extension cannot spawn an arbitrary binary directly, it uses a tiny non-sandboxed helper app (`ThrowToTrash.app`):

1. `ThrowToTrashFinder.appex` adds **Throw to Trash** to Finder's top-level context menu for files and folders.
2. When clicked, it opens `throwtotrash://throw?path=...` via `NSWorkspace`.
3. `ThrowToTrash.app` receives the paths, spawns its bundled `Contents/Resources/throw-trash --files ...`, and exits immediately. No background daemon stays running.

## Build and install (on macOS)

Requires the Xcode Command Line Tools (`xcode-select --install`) and the built `throw-trash` binary:

```sh
cargo build --release --locked -p throw-trash
sh packaging/macos/finder-extension/build_finder.sh
```

If you already have `throw-trash` installed at `~/Library/Application Support/ThrowToTrash/throw-trash`, running `sh packaging/macos/finder-extension/build_finder.sh` picks it up automatically.

By default the script signs ad-hoc (`CODESIGN_IDENTITY="-"`). To sign with a Developer ID certificate:

```sh
CODESIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" \
    sh packaging/macos/finder-extension/build_finder.sh
```

If Finder does not show the item immediately, enable it in:

**System Settings → General → Login Items & Extensions → Finder Extensions → Throw to Trash**

## Uninstall

```sh
sh packaging/macos/finder-extension/build_finder.sh --uninstall
```
