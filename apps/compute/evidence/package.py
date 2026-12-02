"""Build a compute evidence directory. The checker copied into it imports nothing from this file."""
from __future__ import annotations

from dataclasses import asdict, dataclass
import hashlib
import io
import json
import pathlib
import re
import shutil
from zipfile import ZIP_DEFLATED, ZipFile


@dataclass(frozen=True)
class EvidenceFile:
    name: str
    body: bytes | None = None
    sha256: str | None = None
    reference: str | None = None
    source_sha256: str | None = None

    def __post_init__(self):
        if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]{0,127}', self.name) or self.name in ('manifest.json', 'verify.py'):
            raise ValueError('Invalid portable evidence filename')

    def record(self):
        record = {'name': self.name}
        if self.body is not None:
            record['sha256'] = hashlib.sha256(self.body).hexdigest()
            if self.source_sha256 is not None:
                record['sourceSha256'] = self.source_sha256
                record['redactions'] = ['attempt_directory']
        elif self.reference is not None:
            record.update(sha256=self.sha256, reference=self.reference)
        else:
            record['missing'] = True
        return record


@dataclass(frozen=True)
class EvidenceReceipt:
    attemptId: str
    method: str
    frozenDigest: str
    executionState: str


def manifest(files, receipt=None):
    names = {file.name for file in files}
    if len(names) != len(files):
        raise ValueError('Portable evidence filenames must be unique')
    value = {'files': [file.record() for file in files]}
    if receipt is not None:
        value['execution'] = asdict(receipt)
    return json.dumps(value, sort_keys=True).encode('utf-8')


def build(directory, files, missing):
    entries = [EvidenceFile(name, body) for name, body in files] + [EvidenceFile(name) for name in missing]
    description = manifest(entries)
    directory = pathlib.Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    for entry in entries:
        if entry.body is not None:
            with (directory / entry.name).open('xb') as target:
                target.write(entry.body)
    (directory / "manifest.json").write_bytes(description)
    shutil.copyfile(pathlib.Path(__file__).with_name("verify.py"), directory / "verify.py")
    return directory


def build_zip(receipt, files):
    description = manifest(files, receipt)
    buffer = io.BytesIO()
    with ZipFile(buffer, 'w', compression=ZIP_DEFLATED) as archive:
        for entry in files:
            if entry.body is not None:
                archive.writestr(entry.name, entry.body)
        archive.writestr('manifest.json', description)
        archive.write(pathlib.Path(__file__).with_name('verify.py'), 'verify.py')
    return buffer.getvalue()
