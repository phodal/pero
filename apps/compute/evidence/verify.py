#!/usr/bin/env python3
"""Check one compute evidence package. Standard library only."""
import argparse
import hashlib
import json
import pathlib
import re
import sys


def check(root):
    root = pathlib.Path(root)
    manifest_path = root / "manifest.json"
    report = {"status": "fail", "checks": []}
    if not manifest_path.is_file():
        report["checks"].append({"name": "manifest.json", "status": "missing"})
        return report
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    checks = []
    for entry in manifest.get("files", []):
        name = entry["name"]
        if not isinstance(name, str) or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]{0,127}', name):
            checks.append({"name": name, "status": "fail"})
            continue
        path = root / name
        if path.is_symlink():
            checks.append({"name": name, "status": "fail"})
            continue
        if entry.get("missing"):
            checks.append({"name": name, "status": "fail" if path.is_file() else "missing"})
            continue
        if entry.get("reference"):
            checks.append({"name": name, "status": "fail" if path.is_file() else "reference",
                           "reference": entry["reference"], "sha256": entry.get("sha256")})
            continue
        if not path.is_file():
            checks.append({"name": name, "status": "missing"})
            continue
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != entry.get("sha256"):
            checks.append({"name": name, "status": "fail", "sha256": digest})
            continue
        checks.append({"name": name, "status": "pass", "sha256": digest})
    report["checks"] = checks
    if any(item["status"] == "fail" for item in checks):
        report["status"] = "fail"
    elif any(item["status"] == "missing" for item in checks):
        report["status"] = "missing"
    elif any(item["status"] == "reference" for item in checks):
        report["status"] = "reference"
    elif checks:
        report["status"] = "pass"
    return report


def main(argv):
    parser = argparse.ArgumentParser(description="Check a compute evidence package")
    parser.add_argument("package")
    args = parser.parse_args(argv)
    report = check(args.package)
    print(json.dumps(report, sort_keys=True))
    return 0 if report["status"] == "pass" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
