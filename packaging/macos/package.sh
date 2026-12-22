#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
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
if [ -f packaging/out/THIRD-PARTY-NOTICES.txt ]; then
    cp packaging/out/THIRD-PARTY-NOTICES.txt "$stage/throw-trash/"
fi
printf '%s\n' './throw-trash --demo' 'python3 install.py' 'python3 install.py --uninstall' > "$stage/throw-trash/QUICKSTART.txt"
archive="packaging/out/throw-trash-macos-$(uname -m).tar.gz"
tar -C "$stage" -czf "$archive" throw-trash
shasum -a 256 "$archive" 2>/dev/null || sha256sum "$archive"
