"""Unit tests for Blood embedded data codegen."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from logic import embed


class EmbedTest(unittest.TestCase):
    def test_escape_blood_str_handles_interpolation_and_escapes(self) -> None:
        raw = 'a\\b"c$d\ne\rf\tg'
        self.assertEqual(embed.escape_blood_str(raw), 'a\\\\b\\"c$$d\\ne\\rf\\tg')

    def test_collect_and_check_roundtrip(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "1.2.3"\n', encoding="utf-8")
            (root / "harnesses/beta/ui").mkdir(parents=True)
            (root / "harnesses/alpha").mkdir(parents=True)
            (root / "harnesses/beta/ui/index.toml").write_text('name = "beta$1"\n', encoding="utf-8")
            (root / "harnesses/alpha/index.toml").write_text('name = "alpha"\n', encoding="utf-8")
            (root / "gates/trivy").mkdir(parents=True)
            (root / "gates/trivy/index.toml").write_text('name = "trivy"\n', encoding="utf-8")

            self.assertEqual(embed.run(root, check=True), 1)
            self.assertEqual(embed.run(root, check=False), 0)
            self.assertEqual(embed.run(root, check=True), 0)

            cat_file = (root / "blood/src/catalog/constants/embedded_data.blood").read_text(encoding="utf-8")
            self.assertLess(cat_file.index("alpha/index.toml"), cat_file.index("beta/ui/index.toml"))
            self.assertIn("beta$$1", cat_file)
            gates_file = (root / "blood/src/gates/constants/embedded_data.blood").read_text(encoding="utf-8")
            self.assertIn('name = \\"trivy\\"', gates_file)

            meta_file = (root / "blood/src/context/constants/build_meta.blood").read_text(encoding="utf-8")
            self.assertIn('pub const VERSION: str = "1.2.3"', meta_file)
            self.assertIn('pub const DISTRIBUTION_STAMPED: str = ""', meta_file)

            (root / "harnesses/alpha/index.toml").write_text('name = "changed"\n', encoding="utf-8")
            self.assertEqual(embed.run(root, check=True), 1)

    def test_missing_flags_dir_emits_empty_vec(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.toml").write_text('[package]\nversion = "0.1.0"\n', encoding="utf-8")
            self.assertEqual(embed.run(root, check=False, distribution="homebrew"), 0)
            flags_file = (root / "blood/src/flags/constants/embedded_data.blood").read_text(encoding="utf-8")
            self.assertIn("Vec.new()", flags_file)
            meta_file = (root / "blood/src/context/constants/build_meta.blood").read_text(encoding="utf-8")
            self.assertIn('pub const DISTRIBUTION_STAMPED: str = "homebrew"', meta_file)


if __name__ == "__main__":
    unittest.main()
