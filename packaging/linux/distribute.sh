#!/bin/bash
# Linux x86_64: provide dpkg-deb, appimagetool and an already built release.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
out="$PWD/packaging/out"
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base="$tmp/app/usr"
mkdir -p "$base"/{bin,lib/throw-trash,share/{doc/throw-trash,applications,icons/hicolor/256x256/apps}}
install -m755 packaging/linux/launcher "$base/bin/throw-trash"
install -m755 target/release/throw-trash packaging/linux/install.py "$base/lib/throw-trash/"
install -m644 packaging/windows/icon-256.png "$base/lib/throw-trash/"
install -m644 packaging/windows/icon-256.png "$base/share/icons/hicolor/256x256/apps/throw-trash.png"
install -m644 LICENSE "$base/share/doc/throw-trash/copyright"
install -m644 "$out/THIRD-PARTY-NOTICES.txt" "$base/share/doc/throw-trash/"
desktop="$base/share/applications/throw-trash.desktop"
cat > "$desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Throw to Trash (Demo)
Name[es]=Lanzar a la papelera (Demo)
Exec=throw-trash --demo
Icon=throw-trash
Categories=Utility;
Terminal=false
DESKTOP
# The .deb installs a launcher. Never edit user home directories as root.
mkdir "$tmp/app/DEBIAN"
glibc=$(readelf --version-info "$base/lib/throw-trash/throw-trash" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)
cat > "$tmp/app/DEBIAN/control" <<CONTROL
Package: throw-trash
Version: $version-1
Architecture: amd64
Maintainer: Javier Cordero <javicordero@users.noreply.github.com>
Section: utils
Priority: optional
Depends: python3 (>= 3.9), libc6 (>= ${glibc#GLIBC_}), libgcc-s1, libxkbcommon0
Description: Throw files into the trash with a paper ball
 Run throw-trash --install as your regular user to enable file manager actions.
CONTROL
dpkg-deb --root-owner-group -Zxz --build "$tmp/app" "$out/throw-trash_${version}-1_amd64.deb"
rm -r "$tmp/app/DEBIAN"
cp "$desktop" "$tmp/app/"
cp packaging/windows/icon-256.png "$tmp/app/throw-trash.png"
mv "$base/bin/throw-trash" "$tmp/app/AppRun"
args=()
if [[ -n "${APPIMAGE_RUNTIME:-}" ]]; then args=(--runtime-file "$APPIMAGE_RUNTIME"); fi
ARCH=x86_64 appimagetool "${args[@]}" "$tmp/app" "$out/ThrowToTrash-$version-x86_64.AppImage"
