#!/usr/bin/env python3
"""Check one compute evidence package. Standard library only."""
import argparse
import hashlib
import json
import pathlib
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
        path = root / name
        if entry.get("missing"):
            checks.append({"name": name, "status": "fail" if path.is_file() else "missing"})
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
    if checks and all(item["status"] == "pass" for item in checks):
        report["status"] = "pass"
    elif any(item["status"] == "missing" for item in checks):
        report["status"] = "missing"
    else:
        report["status"] = "fail"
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
