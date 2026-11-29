"""Build a compute evidence directory. The checker copied into it imports nothing from this file."""
import hashlib
import json
import pathlib
import shutil


def build(directory, files, missing):
    directory = pathlib.Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    listed = []
    for name, body in files:
        target = directory / name
        if target.exists():
            raise FileExistsError(name)
        target.write_bytes(body)
        listed.append({"name": name, "sha256": hashlib.sha256(body).hexdigest()})
    for name in missing:
        listed.append({"name": name, "missing": True})
    (directory / "manifest.json").write_text(json.dumps({"files": listed}, sort_keys=True), encoding="utf-8")
    shutil.copyfile(pathlib.Path(__file__).with_name("verify.py"), directory / "verify.py")
    return directory
