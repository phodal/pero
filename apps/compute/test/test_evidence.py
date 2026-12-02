import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "evidence"))
import package
import verify


class EvidencePackageTest(unittest.TestCase):
    def test_missing_and_changed_outputs_are_not_success(self):
        with tempfile.TemporaryDirectory() as root:
            root = pathlib.Path(root)
            complete = package.build(root / "complete", [("value.txt", b"locked\n")], [])
            self.assertEqual(self.run_checker(complete)["status"], "pass")
            missing = package.build(root / "missing", [("value.txt", b"locked\n")], ["trace.txt"])
            report = self.run_checker(missing)
            self.assertEqual(report["status"], "missing")
            self.assertIn({"name": "trace.txt", "status": "missing"}, report["checks"])
            self.assertFalse((missing / "trace.txt").exists())
            changed = package.build(root / "changed", [("value.txt", b"locked\n")], [])
            (changed / "value.txt").write_bytes(b"tampered\n")
            self.assertEqual(self.run_checker(changed)["status"], "fail")
            self.assertEqual(verify.check(root / "absent")["status"], "fail")

            retained = root / "retained"
            retained.mkdir()
            (retained / "verify.py").write_bytes(pathlib.Path(verify.__file__).read_bytes())
            ref = "compute:attempt:" + "a" * 64
            (retained / "manifest.json").write_bytes(package.manifest([package.EvidenceFile("trace.bin", sha256="a" * 64, reference=ref)]))
            report = self.run_checker(retained)
            self.assertEqual(report["status"], "reference")
            self.assertEqual(report["checks"][0]["reference"], ref)

    def run_checker(self, directory):
        completed = subprocess.run(
            [sys.executable, "-I", str(directory / "verify.py"), str(directory)],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertIn(completed.returncode, (0, 1), completed.stderr)
        if completed.returncode == 0:
            self.assertEqual(json.loads(completed.stdout)["status"], "pass")
        return json.loads(completed.stdout)


if __name__ == "__main__":
    unittest.main()
