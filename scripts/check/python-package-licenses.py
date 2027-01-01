"""Build standalone Python distributions and verify their shipped license files.

Run with Python 3.12+ and the declared setuptools build requirements plus build.
The wheel is built from the sdist, outside the repository. Only tracked source
files are copied, so generated files and local environments cannot hide errors.
"""
from email import policy
from email.parser import BytesParser
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[2]
PACKAGES = (
    "apps/control-lab",
    "apps/data",
    "apps/notebook",
    "apps/paper-agent",
    "apps/scientific-viewer",
    "packages/app-infra",
    "crates/pero-runtime/src/compute/quadrature",
)
EXPRESSION = "LicenseRef-MITNC-1.1"


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def verify_package(path: str, license_bytes: bytes, tmp: Path) -> None:
    source = tmp / "source"
    source.mkdir()
    tracked = subprocess.check_output(["git", "ls-files", "-z", "--", path], cwd=ROOT)
    for entry in tracked.decode().split("\0"):
        if not entry:
            continue
        target = source / Path(entry).relative_to(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / entry, target)

    project = tomllib.loads((source / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    require(project["license"] == EXPRESSION, f"{path}: wrong license expression")
    require((source / "LICENSE").read_bytes() == license_bytes, f"{path}: LICENSE differs from repository root")
    # Derive notice expectations independently of the metadata declaration.
    expected = {"LICENSE": license_bytes}
    for file in [source / "THIRD_PARTY_NOTICES.md", *source.glob("licenses/**/*")]:
        if file.is_file():
            expected[file.relative_to(source).as_posix()] = file.read_bytes()

    out = tmp / "dist"
    # `build` defaults to wheel-from-sdist, proving no dependency on the checkout.
    result = subprocess.run([sys.executable, "-m", "build", "--no-isolation", "--outdir", str(out), str(source)],
                            cwd=tmp, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if result.returncode:
        raise RuntimeError(f"{path}: build failed\n{result.stdout}")
    sdist, = out.glob("*.tar.gz")
    wheel, = out.glob("*.whl")
    with tarfile.open(sdist) as archive:
        members = {name.split("/", 1)[1]: name for name in archive.getnames() if "/" in name}
        for name, contents in expected.items():
            member = archive.extractfile(members[name])
            require(member is not None and member.read() == contents, f"{path}: sdist lost {name}")
    with zipfile.ZipFile(wheel) as archive:
        metadata, = (name for name in archive.namelist() if name.endswith(".dist-info/METADATA"))
        info = BytesParser(policy=policy.default).parsebytes(archive.read(metadata))
        require(info["License-Expression"] == EXPRESSION, f"{path}: wrong wheel license expression")
        require(set(info.get_all("License-File") or ()) == set(expected), f"{path}: incomplete license metadata")
        for name, contents in expected.items():
            member = metadata.removesuffix("METADATA") + "licenses/" + name
            require(archive.read(member) == contents, f"{path}: wheel lost {name}")
    print(f"{project['name']}: sdist + wheel, {len(expected)} license/notice files verified", flush=True)


def main() -> None:
    license_bytes = (ROOT / "LICENSE").read_bytes()
    for path in PACKAGES:
        with tempfile.TemporaryDirectory(prefix="pero-python-license-") as tmp:
            verify_package(path, license_bytes, Path(tmp))


if __name__ == "__main__":
    main()
