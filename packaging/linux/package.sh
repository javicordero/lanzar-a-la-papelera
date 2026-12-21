#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
cargo build --release --locked -p throw-trash
mkdir -p packaging/out
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/throw-trash"
install -m755 target/release/throw-trash packaging/linux/install.py "$stage/throw-trash/"
cp README.md "$stage/throw-trash/"
archive="packaging/out/throw-trash-linux-$(uname -m).tar.gz"
tar -C "$stage" -czf "$archive" throw-trash
sha256sum "$archive"
