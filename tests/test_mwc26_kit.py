import csv
import json
from pathlib import Path
import runpy
import tempfile
import unittest
from zipfile import ZipFile

KIT = Path(__file__).resolve().parents[1] / "static" / "media" / "mwc26-kit"
REPRODUCE = runpy.run_path(str(KIT / "reproduce.py"))


class Mwc26KitTests(unittest.TestCase):
    def test_download_matches_source_and_rebuild(self):
        with tempfile.TemporaryDirectory() as temp:
            rebuilt = Path(temp) / "rebuilt.zip"
            REPRODUCE["build_archive"](rebuilt)
            self.assertEqual(rebuilt.read_bytes(), (KIT / "kit-v2.zip").read_bytes())

        with ZipFile(KIT / "kit-v2.zip") as archive:
            self.assertEqual(archive.namelist(),
                             ["README.md", "measurements.json", "reproduce.py", "requirements.txt"])
            for name in archive.namelist():
                self.assertEqual(archive.read(name), (KIT / name).read_bytes())

    def test_summary_keeps_reported_values_separate_from_calculations(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            source = json.loads((KIT / "measurements.json").read_text(encoding="utf-8"))
            throughput = source["rows"][0]
            throughput["predictive"] = "15.450"
            edited = directory / "edited.json"
            edited.write_text(json.dumps(source), encoding="utf-8")
            before = edited.read_bytes()
            rows = REPRODUCE["load_measurements"](edited)
            summary = directory / "measurements.csv"
            REPRODUCE["write_summary"](rows, summary)
            self.assertEqual(before, edited.read_bytes())
            with summary.open(encoding="utf-8", newline="") as file:
                rows = {(row["scenario"], row["metric"]): row for row in csv.DictReader(file)}

        self.assertEqual(len(rows), 6)
        edited_row = rows["Irregular UE reports", "throughput"]
        self.assertEqual(edited_row["predictive"], "15.450")
        self.assertEqual(edited_row["reported_gain_pct"], "133.99")
        self.assertEqual(edited_row["calculated_gain_pct"], "119.77")
        discrepancy = rows["Irregular UE reports", "robustness"]
        self.assertEqual(discrepancy["reported_gain_pct"], "310.34")
        self.assertEqual(discrepancy["conventional"], "0.29")
        self.assertEqual(discrepancy["calculated_gain_pct"], "210.34")
        regional = rows["Regional interference", "robustness"]
        self.assertEqual(regional["conventional"], "0.530")
        self.assertEqual(regional["reported_gain_pct"], "23.40")

    def test_invalid_input_is_rejected(self):
        original = (KIT / "measurements.json").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as temp:
            edited = Path(temp) / "edited.json"
            for changes, message in [
                ({"predictive": "NaN"}, "finite decimal string"),
                ({"predictive": 10}, "finite decimal string"),
                ({"conventional": "0.00"}, "conventional must be positive"),
                ({"unit": "TP/J"}, "must use Mbps"),
            ]:
                with self.subTest(changes=changes):
                    source = json.loads(original)
                    source["rows"][0].update(changes)
                    edited.write_text(json.dumps(source), encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, message):
                        REPRODUCE["load_measurements"](edited)

            source = json.loads(original)
            missing = source["rows"].pop()
            edited.write_text(json.dumps(source), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "missing pairs"):
                REPRODUCE["load_measurements"](edited)
            source["rows"].append(source["rows"][0])
            edited.write_text(json.dumps(source), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "duplicate pair"):
                REPRODUCE["load_measurements"](edited)
            source["rows"][-1] = {**missing, "predictive": float("nan")}
            edited.write_text(json.dumps(source), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "NaN is not a JSON value"):
                REPRODUCE["load_measurements"](edited)


if __name__ == "__main__":
    unittest.main()
