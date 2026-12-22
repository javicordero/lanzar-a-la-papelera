#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
arch="$(uname -m)"
if [ "${1:-}" != "--skip-build" ]; then
    cargo build --release --locked -p throw-trash
fi
mkdir -p packaging/out
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/throw-trash"
install -m755 target/release/throw-trash "$stage/throw-trash/"
cp packaging/macos/install.py LICENSE packaging/windows/icon-256.png "$stage/throw-trash/"
cp -R packaging/macos/workflow "$stage/throw-trash/"
cp -R packaging/macos/finder-extension "$stage/throw-trash/"
chmod +x "$stage/throw-trash/finder-extension/build_finder.sh"
if [ -f packaging/out/THIRD-PARTY-NOTICES.txt ]; then
    cp packaging/out/THIRD-PARTY-NOTICES.txt "$stage/throw-trash/"
fi
printf '%s\n' \
    './throw-trash --demo' \
    'sh finder-extension/build_finder.sh ./throw-trash' \
    'sh finder-extension/build_finder.sh --uninstall' \
    'python3 install.py' \
    'python3 install.py --uninstall' \
    > "$stage/throw-trash/QUICKSTART.txt"
archive="packaging/out/ThrowToTrash-${version}-macos-${arch}.tar.gz"
tar -C "$stage" -czf "$archive" throw-trash
shasum -a 256 "$archive" 2>/dev/null || sha256sum "$archive"
