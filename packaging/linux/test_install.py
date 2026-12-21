"""Run with python3 packaging/linux/test_install.py (isolated XDG directories)."""
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import types
import unittest
from unittest.mock import patch, Mock
import xml.etree.ElementTree as ET


class InstallerTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="throw test ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.uca = self.root / "Thunar/uca.xml"
        self.binary = self.root / "throw-trash/throw-trash"
        self.env = dict(os.environ, XDG_DATA_HOME=tmp.name, XDG_CONFIG_HOME=tmp.name,
                        XDG_CONFIG_DIRS=tmp.name, PATH=tmp.name)

    def install(self, *args, check=True):
        return subprocess.run([sys.executable, Path(__file__).with_name("install.py"),
                               "--binary", "/bin/true", *args], env=self.env,
                              check=check, capture_output=True)

    def test_round_trip(self):
        self.uca.parent.mkdir()
        self.uca.write_text("<actions><action><name>A &amp; B</name></action></actions>")
        for _ in range(2):
            self.install("--all")
        actions = ET.parse(self.uca).findall("action")
        self.assertEqual(len(actions), 2)
        self.assertIn(f'"{self.binary}" --files %F', actions[1].findtext("command"))
        self.assertTrue(os.access(self.root / "kio/servicemenus/throw-trash.desktop", os.X_OK))
        self.assertTrue(os.access(self.binary, os.X_OK))
        icon = self.root / "icons/hicolor/256x256/apps/throw-trash.png"
        self.assertTrue(icon.read_bytes().startswith(b"\x89PNG"))
        for path in ["nemo/actions/throw-trash.nemo_action", "file-manager/actions/throw-trash.desktop"]:
            self.assertIn("--files %F", (self.root / path).read_text())
        self.install("--uninstall")
        self.install("--uninstall")
        self.assertEqual([p for p in self.root.rglob("*") if p.is_file()], [self.uca])
        self.assertEqual(ET.parse(self.uca).findtext("action/name"), "A & B")

    def test_plasma_desktop_and_local_files(self):
        (self.root / "plasmashell").touch(mode=0o755)
        self.install()
        menu = self.root / "kio/servicemenus/throw-trash.desktop"
        self.assertIn("X-KDE-Protocols=file,desktop", menu.read_text().splitlines())

    def test_detection_and_ownership(self):
        manager = self.root / "nemo"
        manager.write_text("")
        manager.chmod(0o755)
        # Executables and data normally have different base directories.
        self.env["XDG_DATA_HOME"] = str(self.root / "data")
        action = self.root / "data/nemo/actions/throw-trash.nemo_action"
        self.install()
        self.assertTrue(action.exists())
        self.assertFalse(self.uca.exists())
        action.write_text("custom")
        self.install()
        self.install("--uninstall")
        self.assertEqual(action.read_text(), "custom")

    def test_new_thunar_file_is_removed(self):
        self.install("--manager", "thunar")
        self.assertTrue(self.uca.is_file())
        self.install("--uninstall")
        self.assertFalse(self.uca.exists())

    def test_invalid_xml_is_preserved(self):
        self.uca.parent.mkdir()
        self.uca.write_text("<actions>")
        self.assertNotEqual(self.install("--manager", "thunar", check=False).returncode, 0)
        self.assertEqual(self.uca.read_text(), "<actions>")

    def test_python_providers(self):
        self.install("--all")
        for api in ("Nautilus", "Caja"):
            path = self.root / f"{api.lower()}-python/extensions/throw_trash.py"
            menu = Mock()
            repo = types.ModuleType("gi.repository")
            repo.GObject = types.SimpleNamespace(GObject=type("GObject", (), {}))
            setattr(repo, api, types.SimpleNamespace(MenuItem=menu, MenuProvider=type("Provider", (), {})))
            with patch.dict(sys.modules, {"gi.repository": repo}), patch.dict(os.environ, THROW_TRASH_LANG="es"):
                provider = runpy.run_path(str(path))["ThrowTrash" + api]()
                files = [Mock(), Mock()]
                names = ["/tmp/á ' $", "/tmp/--demo"]
                for f, name in zip(files, names):
                    f.get_uri_scheme.return_value = "file"
                    f.get_location.return_value.get_path.return_value = name
                args = (files,) if api == "Nautilus" else (None, files)
                item, = provider.get_file_items(*args)
                self.assertEqual(menu.call_args.kwargs["label"], "Lanzar a la papelera")
                _, callback, paths = item.connect.call_args.args
                with patch("subprocess.Popen") as launch:
                    callback(item, paths)
                    launch.assert_called_once_with([str(self.binary), "--files", *names], start_new_session=True)
                files[1].get_uri_scheme.return_value = "smb"
                self.assertEqual(provider.get_file_items(*args), [])


if __name__ == "__main__":
    unittest.main()
