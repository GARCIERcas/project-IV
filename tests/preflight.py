"""Offline inventory and fixture checks. Does not execute or qualify Rust."""
import re
import struct
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "crates/iv-security/tests/fixtures"


def toml(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))


class SourceInventory(unittest.TestCase):
    def test_exact_local_graph(self):
        names = ["iv-core", "iv-security", "iv-pe", "iv-graphics"]
        members = [f"crates/{name}" for name in names]
        self.assertEqual(toml(ROOT / "Cargo.toml"),
                         {"workspace": {"members": members, "resolver": "2"}})
        packages = [{"name": name, "version": "0.0.0"} for name in names]
        self.assertEqual(toml(ROOT / "Cargo.lock"), {"version": 4, "package": sorted(packages, key=lambda p: p["name"])})
        for path, package in zip(members, packages, strict=True):
            self.assertEqual(toml(ROOT / path / "Cargo.toml"),
                             {"package": dict(package, edition="2021", publish=False)})
            self.assertFalse((ROOT / path / "build.rs").exists())
            self.assertIn(b"#![forbid(unsafe_code)]", (ROOT / path / "src/lib.rs").read_bytes())

    def test_local_references(self):
        for doc in ROOT.glob("*.md"):
            for ref in re.findall(r"\]\(([^)]+)\)", doc.read_text(encoding="utf-8")):
                if not ref.startswith("https://"):
                    self.assertTrue((ROOT / ref).is_file(), (doc.name, ref))

    def test_wire_control(self):
        wire = bytes.fromhex((FIXTURES / "reserve.hex").read_text(encoding="ascii"))
        self.assertEqual(len(wire), 44)
        self.assertEqual(struct.unpack("<2sBB5Q", wire), (b"IV", 1, 1, 1, 2, 1, 5, 1))

    def test_manifest_control(self):
        # Construct expected bytes independently of Rust parsing and file line endings.
        expected = ["schema=1", "release=lab-one", "generation=7", "from=100",
                    "until=200", "key=offline-one"]
        for name, ext, digit, deps, caps in [
            ("helper", "dll", "a", "-", "-"),
            ("probe", "exe", "b", "helper", "ipc,read-content"),
        ]:
            expected.extend([
                f"id={name}", "version=1.0.0", "arch=x86_64-pc-windows-msvc",
                f"path=bin/{name}.{ext}", "sha256=" + digit * 64, "publisher=lab",
                f"source=attestation-{digit}", "license=internal",
                f"requires={deps}", f"caps={caps}",
            ])
        self.assertEqual((FIXTURES / "review.ivm").read_bytes(),
                         ("\n".join(expected) + "\n").encode("ascii"))


if __name__ == "__main__":
    unittest.main()
