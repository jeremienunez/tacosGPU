"""Check the license shipped by the workspace without fetching dependencies."""
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]


class LicenseTest(unittest.TestCase):
    def test_workspace(self):
        manifest = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"],
            cwd=ROOT, text=True,
        ))
        packages = {p["id"]: p for p in manifest["packages"]}
        self.assertTrue(manifest["workspace_members"])
        for member in manifest["workspace_members"]:
            with self.subTest(package=member):
                package = packages[member]
                self.assertEqual(package["license"], "MIT")
                crate = Path(package["manifest_path"]).parent
                for name in ("LICENSE", "THIRD_PARTY_NOTICES"):
                    self.assertEqual((crate / name).read_bytes(), (ROOT / name).read_bytes())

    def test_web_packages(self):
        for name in ("web/standalone", "web/site", "ci/web-types"):
            with self.subTest(package=name):
                web = ROOT / name
                manifest = json.loads((web / "package.json").read_text(encoding="utf-8"))
                lock = json.loads((web / "package-lock.json").read_text(encoding="utf-8"))
                self.assertEqual(manifest.get("license"), "MIT")
                self.assertEqual(lock["packages"][""].get("license"), "MIT")

    def test_notices(self):
        license_text = (ROOT / "LICENSE").read_text(encoding="utf-8")
        self.assertTrue(license_text.startswith("MIT License\n"))
        self.assertIn("Permission is hereby granted, free of charge", license_text)
        self.assertIn('THE SOFTWARE IS PROVIDED "AS IS"', license_text)
        notices = (ROOT / "THIRD_PARTY_NOTICES").read_text(encoding="utf-8")
        for attribution in ["The ggml authors", "Sait Furkan Teke", "Unicode, Inc."]:
            self.assertIn(attribution, notices)


if __name__ == "__main__":
    unittest.main()
