"""End to end tests for the acoustic exposure pipeline.

Fixtures are synthesised, so the suite needs no real recordings. The
Rust binary must be built first: cargo build --release.
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import exposure_check
import make_fixtures

ROOT = Path(__file__).resolve().parents[2]
BINARY = ROOT / "target" / "release" / "acoustic-exposure-check"


@unittest.skipUnless(BINARY.exists(), "Rust binary not built: cargo build --release")
class PipelineTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.truth = make_fixtures.build_fixtures(cls.tmp.name)
        base = Path(cls.tmp.name)
        cls.enrol_features = exposure_check.run_features(BINARY, base / "enrol.wav")
        cls.test_features = exposure_check.run_features(BINARY, base / "test.wav")
        cls.profiles = exposure_check.build_profiles(
            cls.enrol_features, cls.truth["enrol_keys"]
        )
        cls.report = exposure_check.build_report(cls.test_features, cls.profiles)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_segmentation_counts(self):
        self.assertEqual(
            self.enrol_features["event_count"], len(self.truth["enrol_keys"])
        )
        self.assertEqual(
            self.test_features["event_count"], len(self.truth["test_keys"])
        )

    def test_matching_accuracy_on_enrolled_keys(self):
        truth = self.truth["test_keys"]
        events = self.report["events"]
        self.assertEqual(len(events), len(truth))
        correct = 0
        enrolled_positions = 0
        for want, event in zip(truth, events):
            if want == self.truth["unknown_key"]:
                continue
            enrolled_positions += 1
            if event["matched_key"] == want:
                correct += 1
        self.assertGreaterEqual(correct / enrolled_positions, 0.9)

    def test_unenrolled_key_stays_unknown(self):
        truth = self.truth["test_keys"]
        idx = truth.index(self.truth["unknown_key"])
        self.assertIsNone(self.report["events"][idx]["matched_key"])
        self.assertEqual(self.report["recovered_text"][idx], "?")

    def test_report_shape_and_rating(self):
        self.assertEqual(self.report["total_keystrokes"], len(self.truth["test_keys"]))
        self.assertEqual(
            self.report["recovered_with_confidence"] + self.report["unknown"],
            self.report["total_keystrokes"],
        )
        # Clean synthetic clicks recover almost fully, so exposure rates Kill.
        self.assertEqual(self.report["exposure_rating"], "Kill")
        self.assertGreaterEqual(len(self.report["mitigations"]), 3)


if __name__ == "__main__":
    unittest.main()
