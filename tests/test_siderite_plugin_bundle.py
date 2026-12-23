"""Exercise the bundle's Cargo artifact discovery with a small local Rust project."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import siderite_plugin as builder


def small_project(build, plugins):
    # Only the expensive engine project generation is replaced. Cargo, the linker,
    # and bundle packaging are real; the linked plugin identifies the executable.
    name, (folder, _) = next(iter(plugins.items()))
    (build / "Cargo.toml").write_text(
        f"""[workspace]
[package]
name = "siderite-custom-engine"
version = "0.1.0"
edition = "2024"
[dependencies]
plugin = {{ path = {builder.quote(folder)}, package = "siderite_{name}" }}
[profile.fast]
inherits = "dev"
""", encoding="utf-8")
    (build / "src").mkdir()
    (build / "src/main.rs").write_text(
        'fn main() { println!("{}", plugin::marker()); }\n', encoding="utf-8")


@unittest.skipUnless(shutil.which("cargo") and shutil.which("rustc"), "Rust toolchain required")
class BundleTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.host = next(line.split(": ", 1)[1] for line in
                         subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
                         if line.startswith("host: "))
        env = mock.patch.dict(os.environ, {"CARGO_TARGET_DIR": str(self.root / "target"),
                                           "CARGO_NET_OFFLINE": "true"})
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("CARGO_BUILD_TARGET", None)
        project = mock.patch.object(builder, "project", small_project)
        project.start()
        self.addCleanup(project.stop)
        self.plugin = self.root / "probe"
        (self.plugin / "src").mkdir(parents=True)
        (self.plugin / "Cargo.toml").write_text(
            '[package]\nname = "siderite_probe"\nversion = "1.2.3"\nedition = "2024"\n',
            encoding="utf-8")
        self.set_marker("default-build")

    def set_marker(self, marker):
        (self.plugin / "src/lib.rs").write_text(
            f'pub fn marker() -> &\'static str {{ "{marker}" }}\n', encoding="utf-8")

    def assert_bundle(self, output, marker):
        engine = output / ("horizon-engine" + (".exe" if os.name == "nt" else ""))
        self.assertEqual(subprocess.check_output([str(engine)], text=True).strip(), marker)
        mod = output / "horizon-native-mods/probe"
        data = tomllib.loads((mod / "horizon-mod.toml").read_text(encoding="utf-8"))
        self.assertEqual((data["id"], data["version"], data["side"]), ("probe", "1.2.3", "server"))
        self.assertNotIn(marker, (mod / "src/lib.rs").read_text(encoding="utf-8"))

    def test_explicit_target_without_an_old_executable(self):
        os.environ["CARGO_BUILD_TARGET"] = self.host
        output = self.root / "explicit"
        builder.bundle([self.plugin], output, "fast")
        self.assert_bundle(output, "default-build")

    def test_explicit_target_ignores_stale_default_executable(self):
        default = self.root / "default"
        builder.bundle([self.plugin], default, "dev")
        self.assert_bundle(default, "default-build")
        self.set_marker("explicit-build")
        os.environ["CARGO_BUILD_TARGET"] = self.host
        output = self.root / "explicit"
        builder.bundle([self.plugin], output, "dev")
        self.assert_bundle(output, "explicit-build")

    def test_failed_copy_can_be_retried_without_deleting_existing_bundle(self):
        output = self.root / "bundle"
        with mock.patch.object(builder.shutil, "copy2", side_effect=OSError("copy failed")):
            with self.assertRaisesRegex(OSError, "copy failed"):
                builder.bundle([self.plugin], output, "dev")
        self.assertFalse(output.exists())
        builder.bundle([self.plugin], output, "dev")
        self.assert_bundle(output, "default-build")
        with self.assertRaisesRegex(ValueError, "choose a new output directory"):
            builder.bundle([self.plugin], output, "dev")
        self.assert_bundle(output, "default-build")


if __name__ == "__main__":
    unittest.main()
