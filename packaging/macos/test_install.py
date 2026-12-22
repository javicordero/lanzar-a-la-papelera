#!/usr/bin/env python3
"""Validate the macOS workflow template and a dry install into a fake home."""
import os
import plistlib
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TEMPLATE = HERE / "workflow" / "Throw to Trash.workflow/Contents"


def main():
    info = plistlib.loads((TEMPLATE / "Info.plist").read_bytes())
    assert info["CFBundleIdentifier"] == "com.throwtotrash.quickaction"
    assert info["CFBundleName"] == "Throw to Trash"
    assert info["CFBundleShortVersionString"] == "1.0"
    assert info["CFBundleDevelopmentRegion"] == "en_US"
    (service,) = info["NSServices"]
    assert service["NSMessage"] == "runWorkflowAsService"
    assert service["NSMenuItem"]["default"] == "Throw to Trash"
    assert service["NSBackgroundColorName"] == "background"
    assert service["NSIconName"] == "NSActionTemplate"
    assert "public.item" in service["NSSendFileTypes"]

    wflow = plistlib.loads((TEMPLATE / "document.wflow").read_bytes())
    assert wflow["AMApplicationBuild"] == "534.1"
    (action,) = wflow["actions"]
    inner = action["action"]
    assert inner["BundleIdentifier"] == "com.apple.RunShellScript"
    params = inner["ActionParameters"]
    assert params["inputMethod"] == 1  # files as arguments
    assert "--files" in params["COMMAND_STRING"]
    assert "__THROW_TRASH_BIN__" in params["COMMAND_STRING"]
    meta = wflow["workflowMetaData"]
    assert meta["inputTypeIdentifier"] == "com.apple.Automator.fileSystemObject"
    assert meta["outputTypeIdentifier"] == "com.apple.Automator.nothing"
    assert meta["presentationMode"] == 15
    assert meta["processesInput"] == 0
    assert meta["serviceInputTypeIdentifier"] == "com.apple.Automator.fileSystemObject"
    assert meta["serviceOutputTypeIdentifier"] == "com.apple.Automator.nothing"
    assert meta["serviceProcessesInput"] == 0
    assert meta["systemImageName"] == "NSActionTemplate"
    assert meta["useAutomaticInputType"] == 0
    assert meta["workflowTypeIdentifier"] == "com.apple.Automator.servicesMenu"

    finder = HERE / "finder-extension"
    host_info = plistlib.loads((finder / "HostApp/Info.plist").read_bytes())
    assert host_info["CFBundleIdentifier"] == "com.throwtotrash.app"
    assert host_info["CFBundleExecutable"] == "ThrowToTrash"
    assert host_info["LSUIElement"] is True
    (url_type,) = host_info["CFBundleURLTypes"]
    assert "throwtotrash" in url_type["CFBundleURLSchemes"]

    ext_info = plistlib.loads((finder / "FinderSync/Info.plist").read_bytes())
    assert ext_info["CFBundleIdentifier"] == "com.throwtotrash.app.finder"
    assert ext_info["CFBundlePackageType"] == "XPC!"
    ext = ext_info["NSExtension"]
    assert ext["NSExtensionPointIdentifier"] == "com.apple.FinderSync"
    assert ext["NSExtensionPrincipalClass"] == "FinderSync"

    ent = plistlib.loads((finder / "FinderSync/FinderSync.entitlements").read_bytes())
    assert ent["com.apple.security.app-sandbox"] is True

    with tempfile.TemporaryDirectory() as home:
        fake_bin = Path(home) / "build/throw-trash"
        fake_bin.parent.mkdir()
        fake_bin.write_bytes(b"#!/bin/sh\nexit 0\n")
        fake_bin.chmod(0o755)
        env = {**os.environ, "HOME": home}
        run = [sys.executable, str(HERE / "install.py"), "--binary", str(fake_bin)]
        subprocess.run(run, env=env, check=True, capture_output=True, text=True)

        support = Path(home) / "Library/Application Support/ThrowToTrash"
        assert (support / "throw-trash").is_file()
        installed = (
            Path(home) / "Library/Services/Throw to Trash.workflow/Contents"
        )
        wflow = plistlib.loads((installed / "document.wflow").read_bytes())
        command = wflow["actions"][0]["action"]["ActionParameters"]["COMMAND_STRING"]
        assert str(support / "throw-trash") in command
        assert "__THROW_TRASH_BIN__" not in command

        subprocess.run(run + ["--uninstall"], env=env, check=True,
                       capture_output=True, text=True)
        assert not (support / "throw-trash").exists()
        assert not (Path(home) / "Library/Services/Throw to Trash.workflow").exists()
    print("macos install ok")


if __name__ == "__main__":
    main()
