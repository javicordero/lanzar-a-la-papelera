#!/usr/bin/env python3
"""Per-user file manager integrations. No daemon or changes to MIME defaults."""
import argparse
import os
from pathlib import Path
import shutil
import sys
import tempfile
import xml.etree.ElementTree as ET

DATA = Path(os.getenv("XDG_DATA_HOME") or Path.home() / ".local/share")
CONFIG = Path(os.getenv("XDG_CONFIG_HOME") or Path.home() / ".config")
BIN = DATA / "throw-trash/throw-trash"
UCA = CONFIG / "Thunar/uca.xml"
MARK = "# Managed by lanzar-a-la-papelera"
ID = "throw-trash-1710000000000-1"
LABEL = "Name=Throw to Trash\nName[es]=Lanzar a la papelera"
ICON = "throw-trash"
ICON_PATH = DATA / f"icons/hicolor/256x256/apps/{ICON}.png"
MANAGERS = {
    "dolphin": "kio/servicemenus/throw-trash.desktop",
    "nemo": "nemo/actions/throw-trash.nemo_action",
    "pcmanfm-qt": "file-manager/actions/throw-trash.desktop",
    "nautilus": "nautilus-python/extensions/throw_trash.py",
    "caja": "caja-python/extensions/throw_trash.py",
    "thunar": None,
}


def write(path, content, mode=0o644):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        try:
            f.write(content)
            os.fchmod(f.fileno(), mode)
            os.replace(f.name, path)
        finally:
            Path(f.name).unlink(missing_ok=True)


def integration(manager):
    # All three parsers expand %F to separate arguments. Never run through sh.
    cmd = f'"{BIN}" --files %F'
    if manager == "dolphin":
        return f"""[Desktop Entry]
Type=Service
ServiceTypes=KonqPopupMenu/Plugin
MimeType=application/octet-stream;inode/directory;
X-KDE-Protocols=file,desktop
X-KDE-Priority=TopLevel
Actions=ThrowTrash;

[Desktop Action ThrowTrash]
{LABEL}
Icon={ICON}
Exec={cmd}
"""
    if manager == "nemo":
        return f"""[Nemo Action]
{LABEL}
Icon-Name={ICON}
Selection=notnone
Extensions=any;
Exec={cmd}
"""
    if manager == "pcmanfm-qt":
        return f"""[Desktop Entry]
Type=Action
{LABEL}
Icon={ICON}
Profiles=local;
TargetContext=true

[X-Action-Profile local]
Schemes=file;
SelectionCount=>0
Exec={cmd}
"""
    api = "Caja" if manager == "caja" else "Nautilus"
    return f'''import os
import subprocess
from gi.repository import GObject, {api}


class ThrowTrash{api}(GObject.GObject, {api}.MenuProvider):
    # Nautilus 4 omits the window argument used by Caja and Nautilus 3.
    def get_file_items(self, *args):
        files = args[-1]
        if not files or any(f.get_uri_scheme() != "file" for f in files):
            return []
        paths = [f.get_location().get_path() for f in files]
        if not all(paths) or "/" in paths:
            return []
        lang = next((os.environ[k] for k in ("THROW_TRASH_LANG", "LC_ALL", "LC_MESSAGES", "LANG")
                     if os.environ.get(k)), "en")
        title = "Lanzar a la papelera" if lang.lower().startswith("es") else "Throw to Trash"
        item = {api}.MenuItem(name="ThrowTrash::launch", label=title, tip=title, icon="{ICON}")
        item.connect("activate", self.launch, paths)
        return [item]

    def launch(self, item, paths):
        subprocess.Popen([{str(BIN)!r}, "--files", *paths], start_new_session=True)
'''


def thunar(remove):
    source = UCA
    if not source.exists():
        if remove:
            return
        for base in (os.getenv("XDG_CONFIG_DIRS") or "/etc/xdg").split(":"):
            candidate = Path(base) / "Thunar/uca.xml"
            if candidate.is_file():
                source = candidate
                break
    if remove and ID.encode() not in source.read_bytes():
        return
    if UCA.is_symlink():
        raise ValueError(f"Refusing to overwrite symlink: {UCA}")
    if source.exists():
        parser = ET.XMLParser(target=ET.TreeBuilder(insert_comments=True))
        root = ET.parse(source, parser).getroot()
    else:
        root = ET.Element("actions")
    if root.tag != "actions":
        raise ValueError(f"Unexpected XML in {source}")
    old = [a for a in root.findall("action") if a.findtext("unique-id") == ID]
    if remove and not old:
        return
    for action in old:
        root.remove(action)
    if not remove:
        action = ET.SubElement(root, "action")
        ET.SubElement(action, "icon").text = ICON
        ET.SubElement(action, "name").text = "Throw to Trash"
        ET.SubElement(action, "name", {"{http://www.w3.org/XML/1998/namespace}lang": "es"}).text = "Lanzar a la papelera"
        ET.SubElement(action, "unique-id").text = ID
        ET.SubElement(action, "command").text = f'"{BIN}" --files %F'
        ET.SubElement(action, "patterns").text = "*"
        for kind in ("directories", "audio-files", "image-files", "other-files", "text-files", "video-files"):
            ET.SubElement(action, kind)
    if remove and not len(root) and not root.attrib:
        UCA.unlink()
        return
    ET.indent(root)
    write(UCA, ET.tostring(root, encoding="utf-8", xml_declaration=True), 0o600)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    here = Path(__file__).resolve().parent
    binary = here / "throw-trash"
    if not binary.is_file():
        binary = here.parent.parent / "target/release/throw-trash"
    parser.add_argument("--binary", type=Path, default=binary)
    parser.add_argument("--manager", choices=MANAGERS, action="append")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--uninstall", action="store_true")
    args = parser.parse_args()
    if not DATA.is_absolute() or not CONFIG.is_absolute() or any(c in str(BIN) for c in '%"\\\n\r$' + '`'):
        parser.error("Use absolute XDG paths without command expansion characters")
    if args.uninstall and args.manager:
        parser.error("--uninstall removes all installed integrations")
    managers = list(MANAGERS) if args.all or args.uninstall else (
        args.manager or [m for m in MANAGERS if shutil.which(m) or (m == "dolphin" and shutil.which("plasmashell"))])
    marker = BIN.with_name(".installed")
    if ICON_PATH.is_symlink() or (ICON_PATH.exists() and not BIN.with_name(".icon-installed").is_file()):
        parser.error(f"Refusing to modify unmanaged icon: {ICON_PATH}")
    if (BIN.exists() or BIN.is_symlink()) and not marker.is_file():
        parser.error(f"Refusing to modify unmanaged binary: {BIN}")
    if not args.uninstall:
        if not args.binary.is_file() or not os.access(args.binary, os.X_OK):
            parser.error(f"Build first: cargo build --release --locked -p throw-trash ({args.binary})")
        icon = here / "icon-256.png"
        if not icon.is_file():
            icon = here.parent / "windows/icon-256.png"
        if not icon.is_file():
            parser.error("Missing icon-256.png")
        write(BIN, args.binary.read_bytes(), 0o755)
        write(BIN.with_name(".icon-installed"), (MARK + "\n").encode())
        write(ICON_PATH, icon.read_bytes())
        write(marker, (MARK + "\n").encode())
        print(BIN)
    for manager in managers:
        if manager == "thunar":
            thunar(args.uninstall)
            continue
        path = DATA / MANAGERS[manager]
        if path.is_symlink() or (path.exists() and not path.read_bytes().startswith((MARK + "\n").encode())):
            print(f"Preserved unmanaged file: {path}", file=sys.stderr)
            continue
        if args.uninstall:
            path.unlink(missing_ok=True)
        else:
            write(path, (MARK + "\n" + integration(manager)).encode(), 0o755 if manager == "dolphin" else 0o644)
            print(path)
            if manager in ("nautilus", "caja"):
                print(f"Requires {manager}-python / python3-{manager}")
    if args.uninstall:
        BIN.unlink(missing_ok=True)
        ICON_PATH.unlink(missing_ok=True)
        BIN.with_name(".icon-installed").unlink(missing_ok=True)
        marker.unlink(missing_ok=True)
        if BIN.parent.is_dir() and not any(BIN.parent.iterdir()):
            BIN.parent.rmdir()
    elif not managers:
        print("No supported external manager detected. Use --manager or --all. Cajonera already has this action.")
    else:
        print("Restart the file manager:", ", ".join(managers))


if __name__ == "__main__":
    main()
