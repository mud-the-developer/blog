import csv
from hashlib import sha256
import json
from pathlib import Path
import runpy
import tempfile
import unittest
from zipfile import ZipFile

ARCHIVES = Path(__file__).resolve().parents[1] / "static" / "media" / "mwc26-kit"
KIT = ARCHIVES / "v3"
REPRODUCE = runpy.run_path(str(KIT / "reproduce.py"))


class Mwc26KitTests(unittest.TestCase):
    def test_download_matches_source_and_rebuild(self):
        with tempfile.TemporaryDirectory() as temp:
            rebuilt = Path(temp) / "rebuilt.zip"
            REPRODUCE["build_archive"](rebuilt)
            self.assertEqual(rebuilt.read_bytes(), (ARCHIVES / "kit-v3.zip").read_bytes())

        with ZipFile(ARCHIVES / "kit-v3.zip") as archive:
            self.assertEqual(archive.namelist(),
                             ["README.md", "measurements.json", "reproduce.py", "requirements.txt"])
            for name in archive.namelist():
                self.assertEqual(archive.read(name), (KIT / name).read_bytes())

    def test_historical_downloads_retain_the_published_bytes(self):
        for path, digest in [
            (ARCHIVES / "kit.zip", "49868770a3391a924091ba6d07e480f4c83c1cf52cb67a5d4642aad882ad3728"),
            (ARCHIVES / "kit-v2.zip", "15f8ef1ffa93cf5b53ada19f117f1ab6607d36d2b8e9df0d942610d5002fa197"),
            (ARCHIVES.parent / "mudplot-print-plain.pdf", "86bae5b49688babc14e859baf362442537caa2415d0fce55c43ce619c5f3daac"),
            (ARCHIVES.parent / "mudplot-print-hatched.pdf", "c47121562ba5ff36e4c249c58f20649b2a4d71ffad2e3c9980f6c4c0de6caca3"),
        ]:
            with self.subTest(name=path.name):
                self.assertEqual(sha256(path.read_bytes()).hexdigest(), digest)
        with ZipFile(ARCHIVES / "kit-v2.zip") as archive:
            for name in archive.namelist():
                with self.subTest(name=name):
                    self.assertEqual((ARCHIVES / name).read_bytes(), archive.read(name))

    def test_summary_records_every_source_percentage_and_basis(self):
        with tempfile.TemporaryDirectory() as temp:
            summary = Path(temp) / "measurements.csv"
            REPRODUCE["write_summary"](REPRODUCE["load_measurements"](KIT / "measurements.json"), summary)
            with summary.open(encoding="utf-8", newline="") as file:
                actual = [
                    (row["scenario"], row["metric"], row["reported_percentage"],
                     row["reported_percentage_basis"], row["calculated_relative_change_pct"])
                    for row in csv.DictReader(file)
                ]
        self.assertEqual(actual, [
            ("Irregular UE reports", "throughput", "+133.99%", "relative_change", "134.00"),
            ("Irregular UE reports", "robustness", "+310.34%", "percent_of_baseline", "210.34"),
            ("Irregular UE reports", "energy_efficiency", "+95.7%", "relative_change", "95.72"),
            ("Regional interference", "throughput", "+25.87%", "relative_change", "25.87"),
            ("Regional interference", "robustness", "+23.40%", "relative_change", "23.40"),
            ("Regional interference", "energy_efficiency", "+3.15%", "relative_change", "3.15"),
        ])

    def test_summary_keeps_reported_values_separate_from_calculations(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            source = json.loads((KIT / "measurements.json").read_text(encoding="utf-8"))
            source["rows"][0]["predictive"] = "15.450"
            source["rows"][1]["predictive"] = "0.870"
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
        self.assertEqual(edited_row["reported_percentage"], "+133.99%")
        self.assertEqual(edited_row["reported_percentage_basis"], "relative_change")
        self.assertEqual(edited_row["calculated_percent_of_baseline"], "219.77")
        self.assertEqual(edited_row["calculated_relative_change_pct"], "119.77")
        discrepancy = rows["Irregular UE reports", "robustness"]
        self.assertEqual(discrepancy["reported_percentage"], "+310.34%")
        self.assertEqual(discrepancy["reported_percentage_basis"], "percent_of_baseline")
        self.assertEqual(discrepancy["conventional"], "0.29")
        self.assertEqual(discrepancy["predictive"], "0.870")
        self.assertEqual(discrepancy["calculated_percent_of_baseline"], "300.00")
        self.assertEqual(discrepancy["calculated_relative_change_pct"], "200.00")
        regional = rows["Regional interference", "robustness"]
        self.assertEqual(regional["conventional"], "0.530")
        self.assertEqual(regional["reported_percentage"], "+23.40%")

    def test_invalid_input_is_rejected(self):
        original = (KIT / "measurements.json").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as temp:
            edited = Path(temp) / "edited.json"
            for changes, message in [
                ({"predictive": "NaN"}, "finite decimal string"),
                ({"predictive": 10}, "finite decimal string"),
                ({"conventional": "0.00"}, "conventional must be positive"),
                ({"unit": "TP/J"}, "must use Mbps"),
                ({"reported_percentage": "+133.99"}, "reported_percentage must be a decimal string ending in %"),
                ({"reported_percentage_basis": "gain"}, "reported_percentage_basis must be"),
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
