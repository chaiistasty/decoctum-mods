import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zipfile
from package_mods import MODULES, ROOT, package


class SourceBundle(unittest.TestCase):
    def test_repeatable_and_complete(self):
        profile = json.loads((ROOT / "engine.json").read_text())
        with TemporaryDirectory() as work:
            for name in MODULES:
                folder = ROOT / name
                first = package(folder, Path(work), profile).read_bytes()
                path = package(folder, Path(work), profile)
                self.assertEqual(path.read_bytes(), first)
                with zipfile.ZipFile(path) as archive:
                    actual = set(archive.namelist())
                    self.assertEqual(
                        actual,
                        {"horizon-native.json"}
                        | {
                            p.relative_to(folder).as_posix()
                            for p in (folder / "mixins").rglob("*")
                            if p.is_file() and not p.name.startswith(".")
                        },
                    )
                    for entry in actual:
                        self.assertEqual(
                            archive.read(entry), (folder / entry).read_bytes()
                        )

    def test_wrong_revision(self):
        profile = json.loads((ROOT / "engine.json").read_text())
        with (
            TemporaryDirectory() as work,
            self.assertRaisesRegex(ValueError, "horizon"),
        ):
            package(
                ROOT / MODULES[0],
                Path(work),
                dict(profile, horizon_revision="different"),
            )


if __name__ == "__main__":
    unittest.main()
