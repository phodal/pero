"""Package the fixed, already collected evidence from the Host's attempt."""
import base64
import hashlib
from pathlib import Path
import re
import sys

from remote import RemoteComputeError, RemoteRequest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from evidence.package import EvidenceFile, EvidenceReceipt, build_zip

MAX_EVIDENCE_BYTES = 2 * 1024 * 1024
EXPECTED_DIGEST = re.compile(r'[0-9a-f]{64}')
METHODS = {'quadrature-v1', 'openfoam-poiseuille-v1'}
TERMINAL_STATES = {'completed', 'failed', 'stopped'}


class EvidenceLimit(ValueError):
    pass


def export_evidence(remote, value):
    if not isinstance(value, dict) or set(value) != {'id'}:
        raise ValueError('Choose the original attempt to export')
    request = RemoteRequest.parse({'operation': 'collect', 'id': value['id']}, ())
    identity = request.id
    snapshot = remote.request(RemoteRequest('state'))
    attempt = next((item for item in snapshot.get('attempts', []) if item['id'] == identity), None)
    if attempt is None or attempt.get('state') not in TERMINAL_STATES:
        raise ValueError('Choose a terminal attempt with collected evidence')
    method, digest = attempt.get('method'), attempt.get('digest')
    if method not in METHODS or not EXPECTED_DIGEST.fullmatch(digest or ''):
        raise RemoteComputeError('The original method or frozen digest is unavailable')
    expected = attempt.get('expectedEvidence')
    outputs = {output['path']: output for output in attempt.get('outputs', [])}
    if not expected or not outputs or len(expected) > 32:
        raise ValueError('Collect evidence for the original attempt before exporting')
    directory = attempt.get('directory', '')
    directory = directory.encode('utf-8') if directory.startswith('/') else b''
    total = 0
    files = []
    for path in expected:
        name = 'check-openfoam.py' if method == 'openfoam-poiseuille-v1' and path == 'verify.py' else path
        output = outputs.get(path)
        if output is None:
            files.append(EvidenceFile(name=name))
            continue
        sha = output['sha256']
        reference = f'compute:{identity}:{sha}'
        if not EXPECTED_DIGEST.fullmatch(sha) or output.get('reference') != reference:
            raise RemoteComputeError('Collected evidence reference changed')
        if output.get('copied') is False:
            files.append(EvidenceFile(name=name, sha256=sha, reference=reference))
            continue
        data = remote.request(RemoteRequest('artifact', id=identity, digest=sha))
        try:
            body = base64.b64decode(data['base64'], validate=True)
        except (KeyError, ValueError, TypeError) as error:
            raise RemoteComputeError('Collected evidence bytes are invalid') from error
        if data.get('sha256') != sha or hashlib.sha256(body).hexdigest() != sha:
            raise RemoteComputeError('Collected evidence no longer matches its digest')
        total += len(body)
        if total > MAX_EVIDENCE_BYTES:
            raise EvidenceLimit('Evidence exceeds 2 MiB. Download the original files individually.')
        source_sha = None
        if directory and directory in body:
            source_sha = sha
            body = body.replace(directory, b'<attempt-directory>')
        files.append(EvidenceFile(name=name, body=body, source_sha256=source_sha))
    receipt = EvidenceReceipt(identity, method, digest, attempt['state'])
    return {
        'filename': f'compute-{identity}.zip',
        'base64': base64.b64encode(build_zip(receipt, files)).decode('ascii'),
    }
