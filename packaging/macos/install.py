#!/usr/bin/env python3
"""Per-user Finder Quick Action for Throw to Trash. No daemon, no signing."""
import argparse
import os
from pathlib import Path
import shutil
import sys
import tempfile

SUPPORT = Path.home() / "Library/Application Support/ThrowToTrash"
BIN = SUPPORT / "throw-trash"
SERVICE = Path.home() / "Library/Services/Throw to Trash.workflow"
MARK = "# Managed by lanzar-a-la-papelera\n"
PLACEHOLDER = "__THROW_TRASH_BIN__"


def refresh_services():
    # Services are read when the menu is next built; ask for that now.
    pbs = Path("/System/Library/CoreServices/pbs")
    if pbs.is_file():
        import subprocess

        subprocess.run([str(pbs), "-flush"], check=False)
        subprocess.run([str(pbs), "-update"], check=False)


def write(path, content, mode=0o644):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        try:
            f.write(content)
            os.fchmod(f.fileno(), mode)
            os.replace(f.name, path)
        finally:
            Path(f.name).unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    here = Path(__file__).resolve().parent
    binary = here / "throw-trash"
    if not binary.is_file():
        binary = here.parent.parent / "target/release/throw-trash"
    parser.add_argument("--binary", type=Path, default=binary)
    parser.add_argument("--uninstall", action="store_true")
    args = parser.parse_args()

    if not BIN.is_absolute() or any(c in str(BIN) for c in '"\n\r'):
        parser.error("Use a home path without quotes or newlines")
    marker = SUPPORT / ".installed"
    service_marker = SERVICE / "Contents/.installed"
    if (BIN.exists() or BIN.is_symlink()) and not marker.is_file():
        parser.error(f"Refusing to modify unmanaged binary: {BIN}")
    if SERVICE.exists() and not service_marker.is_file():
        parser.error(f"Refusing to modify unmanaged service: {SERVICE}")

    if args.uninstall:
        BIN.unlink(missing_ok=True)
        marker.unlink(missing_ok=True)
        if SUPPORT.is_dir() and not any(SUPPORT.iterdir()):
            SUPPORT.rmdir()
        shutil.rmtree(SERVICE, ignore_errors=True)
        refresh_services()
        print("Uninstalled Throw to Trash.")
        return

    if not args.binary.is_file() or not os.access(args.binary, os.X_OK):
        parser.error(
            f"Build first: cargo build --release --locked -p throw-trash ({args.binary})"
        )

    write(BIN, args.binary.read_bytes(), 0o755)
    write(marker, MARK.encode())
    print(BIN)

    template = here / "workflow" / "Throw to Trash.workflow"
    plist = template / "Contents/Info.plist"
    wflow = template / "Contents/document.wflow"
    for source in (plist, wflow):
        if not source.is_file():
            parser.error(f"Missing workflow template: {source}")
    contents = SERVICE / "Contents"
    write(contents / "Info.plist", plist.read_bytes())
    script = wflow.read_text(encoding="utf-8").replace(PLACEHOLDER, str(BIN))
    if PLACEHOLDER in script:
        parser.error("Workflow template lost its binary placeholder")
    write(contents / "document.wflow", script.encode())
    write(service_marker, MARK.encode())
    print(SERVICE)
    refresh_services()
    print("Right-click a file in Finder and choose Quick Actions -> Throw to Trash.")
    print(
        "If it does not appear (e.g. on macOS Tahoe), click Quick Actions -> Customize "
        "and enable Throw to Trash, or restart Finder (Option-right-click its Dock icon)."
    )


if __name__ == "__main__":
    main()
