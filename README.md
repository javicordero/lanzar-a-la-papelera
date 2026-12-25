<p align="center"><img src="packaging/windows/icon-256.png" width="92" alt=""></p>
<h1 align="center">Throw to Trash</h1>
<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a></p>

Right-click a file, choose **Throw to Trash**, and flick the crumpled paper ball into the basket. The icon itself crumples, and the paper takes a colour and a sound pitch that hint at the file type. Score and the file goes to your system trash. Miss and you get another shot.

[![A file crumples into a paper ball, bounces off the rim, and goes in on the second throw](docs/demo.webp)](https://raw.githubusercontent.com/javicordero/throw-to-trash/main/docs/demo.mp4)

[Watch the video with sound](https://raw.githubusercontent.com/javicordero/throw-to-trash/main/docs/demo.mp4) · 0:18 · MP4

**[Download and install](#download-and-install) · [How to throw](#how-to-throw) · [Uninstall](#uninstall)**

## How to throw

1. Select one or more local files or folders. Right-click and choose **Throw to Trash**. The regular **Move to Trash** command still works as usual.
2. Hold the left mouse button on the ball. Drag upwards to aim. The dots show the flight path. Drag farther for a stronger throw, then release.
3. If you miss, drag the ball again. To leave everything in place, press **Esc**, right-click or click **×** before the ball enters the basket.

**One ball represents the whole selection.** Once it crosses the rim on the way down, you can’t cancel. The app moves the selection to the system trash when the ball hits the bottom. You can restore items from there. If a move fails, some items may already be in the trash.

## Download and install

**[Windows installer](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x64-setup.exe) · [Linux archive](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x86_64.tar.gz) · [Debian / Ubuntu](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/throw-trash_1.1.0-1_amd64.deb) · [AppImage](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x86_64.AppImage) · [macOS (Apple Silicon)](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-macos-arm64.tar.gz) · [macOS (Intel)](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-macos-x86_64.tar.gz)**

Version 1.1.0 · [Checksums](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/SHA256SUMS) · [Build from source](#build-from-source)

### Windows 10 and 11

1. Download the **Windows installer** above and run it as your usual user. The installer is unsigned, so Windows may show a SmartScreen warning. Check the download source and checksum before running it.
2. Leave the demo box checked to try a throw with a pretend file. You can reopen **Throw to Trash (Demo)** from Start.
3. Right-click a file in Explorer. On Windows 10, choose **Throw to Trash**. On Windows 11, choose **Show more options → Throw to Trash**.

The downloadable installer uses the classic menu. For the first menu in Windows 11, see the signed package instructions under [Build from source](#build-from-source).

### Linux

**Easiest option:** extract the **Linux archive**, open a terminal in the extracted `throw-trash` folder and run:

```sh
./throw-trash --demo
python3 install.py
```

The first command launches a safe practice throw. The second adds the action to your right-click menu. Run it as your regular user. The Linux packages require glibc 2.35+ and a graphical session. Menu installation requires Python 3.9+.

<details>
<summary>Prefer a .deb or an AppImage?</summary>

**Debian / Ubuntu:** open a terminal in your downloads folder. Install the package, then enable the menu for your user:

```sh
sudo apt install ./throw-trash_1.1.0-1_amd64.deb
throw-trash --install
```

Run `throw-trash --demo` to practise.

**AppImage:** make it executable. Opening it runs the safe demo. Use `--install` to copy the app and add the menu for your user.

```sh
chmod +x ThrowToTrash-1.1.0-x86_64.AppImage
./ThrowToTrash-1.1.0-x86_64.AppImage --install
```

</details>

Right-click a local file on the **KDE Plasma desktop** or in your file manager. If the action is missing, reopen the file manager and check the installer output.

| Desktop or file manager | What you need |
| --- | --- |
| KDE Plasma / Dolphin | Included. Plasma desktop icons work even without Dolphin. |
| GNOME Files (Nautilus) | `nautilus-python` or `python3-nautilus` |
| Cinnamon (Nemo) | Included |
| Xfce (Thunar) | `thunar-uca`. Close the custom actions editor before installing. |
| MATE (Caja) | `caja-python` or `python3-caja` |
| LXQt (PCManFM-Qt) | File actions via `libfm-qt` |
| Cajonera | Its own built-in action is left intact. |

Run the installer again after adding a file manager. To select one manually, append e.g. `--manager dolphin` or `--manager nemo`.

### macOS

macOS is supported (tested on macOS Tahoe). Download the **macOS (Apple Silicon)** or **macOS (Intel)** archive above, unpack it, open a terminal in the extracted `throw-trash` folder, and run:

```sh
./throw-trash --demo
sh finder-extension/build_finder.sh ./throw-trash
```

The first command launches a safe practice throw. The second builds and installs the Finder Sync Extension (requires the Xcode Command Line Tools: `xcode-select --install`), adding **Throw to Trash** directly next to *Move to Trash* and starting the crumple animation right on the clicked item. If it does not appear immediately in Finder, enable it once in **System Settings → General → Login Items & Extensions → Finder Extensions → Throw to Trash**.

**Quick Action (optional alternative):** installs under **Quick Actions → Throw to Trash** using Python 3.9+ (no Swift compilation required):

```sh
python3 install.py
```

On macOS Tahoe, new Quick Actions are not pinned by default: click **Quick Actions → Customize** and enable **Throw to Trash**, or restart Finder (Option-right-click its Dock icon → Relaunch).

### Install with AI

Paste this prompt into your coding assistant (Codex, Claude Code, Antigravity, etc.):

```text
Install Throw to Trash from https://github.com/javicordero/throw-to-trash on this computer.
Detect my OS and install the right integration for my regular user:
- Windows: download or build the release and run .\packaging\windows\install.ps1 -NoModern (or explain the signed MSIX option for Windows 11 top-level menu).
- Linux: install dependencies if needed, build with cargo build --release --locked -p throw-trash, and run python3 packaging/linux/install.py.
- macOS: install from source with cargo build --release --locked -p throw-trash, then run sh packaging/macos/finder-extension/build_finder.sh so "Throw to Trash" appears in the top-level Finder context menu (or python3 packaging/macos/install.py as a Quick Action fallback). Remind me to enable the Finder Extension in System Settings -> General -> Login Items & Extensions -> Finder Extensions if needed.
Verify with throw-trash --demo and tell me how to uninstall.
```

## Uninstall

- **Linux:** run `python3 packaging/linux/install.py --uninstall` from the repository, or `python3 install.py --uninstall` from the extracted archive.
- **macOS:** run `sh packaging/macos/finder-extension/build_finder.sh --uninstall` (Finder Sync Extension) and/or `python3 packaging/macos/install.py --uninstall` (Quick Action).
- **Windows:** use **Settings → Apps → Installed apps** if you used the installer. For a script installation, run `.\packaging\windows\install.ps1 -Uninstall`.
- **AppImage:** run `./ThrowToTrash-1.1.0-x86_64.AppImage --uninstall`. For **.deb**, run `throw-trash --uninstall` before `sudo apt remove throw-trash`.

## Build from source

Install [Git](https://git-scm.com/downloads) and [Rust with rustup](https://rustup.rs/). The project selects Rust 1.100.1 automatically. Open a terminal and run:

```sh
git clone https://github.com/javicordero/throw-to-trash.git
cd throw-to-trash
```

Choose your system below. The first build downloads dependencies and may take several minutes.

### Linux

You need Python 3.9+, a C/C++ build toolchain, `pkg-config` and the ALSA development headers. On Ubuntu or Debian, start with `sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev python3`.

```sh
cargo build --release --locked -p throw-trash
./target/release/throw-trash --demo
```

After the demo closes, add the right-click action **for your user**:

```sh
python3 packaging/linux/install.py
```

### macOS

On a Mac with the Xcode Command Line Tools (`xcode-select --install`), build and try the demo:

```sh
cargo build --release --locked -p throw-trash
./target/release/throw-trash --demo
```

After the demo closes, add the Finder Quick Action **for your user**:

```sh
python3 packaging/macos/install.py
./packaging/macos/package.sh --skip-build   # optional: staging archive like the Linux one
```

For a **top-level** Finder right-click entry (next to *Move to Trash*, instead of inside *Quick Actions*), build and install the Finder Sync Extension (requires Swift / Xcode Command Line Tools):

```sh
sh packaging/macos/finder-extension/build_finder.sh
```

See [packaging/macos/finder-extension/README.md](packaging/macos/finder-extension/README.md) for signing, enabling in **Finder Extensions**, and uninstalling.

### Windows

Use **64-bit PowerShell** on Windows 10 or 11 x64. For a source build, install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with **Desktop development with C++** and the **Windows SDK**. Use the MSVC Rust toolchain.

```powershell
cargo build --release --locked -p throw-trash -p throw-trash-shell
.\target\release\throw-trash.exe --demo
```

For the simplest installation, run:

```powershell
.\packaging\windows\install.ps1 -NoModern
```

Right-click a file in Explorer. On Windows 10, choose **Throw to Trash**. On Windows 11, choose **Show more options → Throw to Trash**. To put the action directly in the Windows 11 menu, use the signed package instead.

<details>
<summary><strong>Windows 11: show the action in the first menu</strong></summary>

If you already have a trusted, signed identity package that matches the build, run this from the repository root after compiling:

```powershell
.\packaging\windows\install.ps1 -ModernOnly -PackagePath .\packaging\out\ThrowToTrash.Identity.msix
Get-AppxPackage -Name ThrowToTrash | Format-List PackageFullName, Status
```

For a **local development test** with the default identity `CN=ThrowToTrash Dev`, generate and sign the package in a regular PowerShell session:

```powershell
$password = [guid]::NewGuid().ToString("N")
.\packaging\windows\make-dev-cert.ps1 -Password $password
.\packaging\windows\build-package.ps1 -CertPfx .\packaging\out\ThrowToTrash.Dev.pfx -CertPassword $password
Get-PfxCertificate .\packaging\out\ThrowToTrash.Dev.cer | Format-List Subject, Thumbprint
```

Keep the private PFX secret. Trusting a certificate affects the whole computer. Only if you choose to trust your own certificate, open an elevated PowerShell in the same folder, verify the thumbprint and import the public CER:

```powershell
Import-Certificate -FilePath .\packaging\out\ThrowToTrash.Dev.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
```

Return to regular PowerShell and run the `-ModernOnly` command above. If Explorer still shows the old menu, sign out and back in. Uninstallation leaves certificates in place. After testing, remove only the matching thumbprint from `LocalMachine\TrustedPeople` and `CurrentUser\My`, and protect or delete the PFX.

</details>

<details>
<summary>Build packages and run tests</summary>

Run `cargo test --workspace --locked`. On Linux, also run `python3 packaging/linux/test_install.py`. On macOS, also run `python3 packaging/macos/test_install.py`. Build a Linux archive with `./packaging/linux/package.sh`; build the macOS archive on a Mac with `./packaging/macos/package.sh`.

On Windows, install Inno Setup 6 and run `.\packaging\windows\build-installer.ps1 -ClassicOnly` or pass `-CertPfx`, `-CertPassword` and `-Publisher` for the modern installer. The certificate subject must match `-Publisher` and the identity in `packaging/windows/app.manifest`. The package signature covers the MSIX. Build output goes to `packaging/out`.

The shared [physics engine](crates/throw-trash-core/src/engine.rs) and [Rune overlay](crates/throw-trash/src/overlay.rs) run only during a throw. Linux and macOS pass local paths via `--files`; the [Explorer extension](crates/throw-trash-shell) passes the selection over a pipe. No background service is required.

For cross-platform packaging, build the target first and collect notices with `python3 packaging/notices.py`. It uses the running toolchain's target by default; pass targets explicitly (for example `python3 packaging/notices.py x86_64-unknown-linux-gnu`) when cross-packaging. `packaging/linux/distribute.sh` uses `dpkg-deb` and `appimagetool` to package the existing Linux release binary.

The downloadable classic installer can also be built on Linux with MinGW-w64 and NSIS (`packaging/windows/classic.nsi`).

</details>

[MIT](LICENSE) · [Javier Cordero](https://github.com/javicordero)
