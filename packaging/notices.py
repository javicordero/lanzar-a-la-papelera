#!/usr/bin/env python3
"""Collect bundled license files for the release targets after cargo build.

Usage: notices.py [target ...]
Without arguments the target of the running toolchain is used.
"""
import json
from pathlib import Path
import subprocess
import sys

def host_target():
    info = subprocess.check_output(["rustc", "-vV"], text=True, encoding="utf-8")
    for line in info.splitlines():
        if line.startswith("host: "):
            return line.split(": ", 1)[1]
    raise SystemExit("could not detect the host target from rustc -vV")

out = Path("packaging/out/THIRD-PARTY-NOTICES.txt")
out.parent.mkdir(exist_ok=True)
packages = {}
for target in sys.argv[1:] or [host_target()]:
    result = subprocess.check_output(["cargo", "metadata", "--locked",
                                      "--format-version", "1", "--filter-platform", target])
    for package in json.loads(result)["packages"]:
        if package["source"]:
            packages[package["id"]] = package

notices = {}
index = []
for key, package in sorted(packages.items()):
    name = package["name"]
    base = Path(package["manifest_path"]).parent
    paths = [p for p in base.iterdir() if p.name.lower().startswith(("license", "licence", "notice", "copying"))]
    if name == "rune":
        root = base.parents[1]
        paths.extend([root / "LICENSE", root / "THIRD_PARTY_NOTICES.md"])
        paths.extend(p for p in (base / "assets").rglob("*") if p.name.lower().startswith(("license", "ofl", "notice")))
    texts = []
    for path in sorted(paths):
        if path.is_file():
            texts.append(path.read_text(encoding="utf-8", errors="replace").strip())
    if not texts and not name.startswith("rune"):
        if package["license"] == "MIT" or "MIT" in package["license"].split(" OR "):
            authors = ", ".join(package["authors"]) or name + " contributors"
            texts.append("Copyright " + authors + "\n\n" + Path("LICENSE").read_text(encoding="utf-8").split("\n\n", 2)[2].strip())
    refs = [str(notices.setdefault(text, len(notices) + 1)) for text in texts if text]
    index.append(f"{name} {package['version']} ({package['license']}) {package['repository'] or ''} [{', '.join(refs)}]")
out.write_text("Throw to Trash - third-party notices\nRune crates share the Rune workspace license.\n"
               "The Apache-2.0 and BSL-1.0 texts below also cover crates without a separate notice.\n\n"
               + "\n".join(index) + "\n\n"
               + "\n".join(f"\n[{i}]\n{text}\n" for text, i in notices.items()), encoding="utf-8")
