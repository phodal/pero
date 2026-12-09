"""Shared card for the frozen PyBaMM method. run.py and check.py stay the owners."""
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
SHARED = ROOT.parent / 'research-method'
sys.path.insert(0, str(SHARED))
sys.path.insert(0, str(ROOT))

import method as shared
from bundle import load_identity
from research_reanalyse import report

EXPERIMENTS = ('c05-t298', 'c05-t308', 'c10-t298', 'c10-t308', 'c20-t298', 'c20-t308')
PACKAGE_SOURCES = (
    'manifest.json', 'requirements.lock', 'contract.py', 'bundle.py', 'run.py', 'check.py',
    'research_reanalyse.py', 'research_rerun.py',
)


def _digest(path):
    return shared.sha256(Path(path).read_bytes())


def card():
    identity = load_identity()
    manifest = json.loads((ROOT / 'manifest.json').read_text())
    if tuple(item['id'] for item in manifest['experiments']) != EXPERIMENTS:
        raise shared.Reject('input')
    verifier = SHARED / 'method.py'
    return shared.seal_method({
        'schema': shared.SCHEMA_METHOD,
        'id': manifest['method_id'],
        'version': '25.10.2',
        'name': 'Frozen PyBaMM DFN Chen2020',
        'applicability': [
            'Isothermal DFN, Chen2020, 5 Ah, SOC 1, IDAKLU, 0-600 s',
            'Six frozen currents and temperatures only',
            'Numerical agreement is not battery accuracy',
        ],
        'inputs': [{'name': 'experiment', 'unit': '1', 'kind': 'enum', 'values': list(EXPERIMENTS)}],
        'environment': {
            'python': manifest['python'],
            'lock_digest': _digest(ROOT / 'requirements.lock'),
            'image_digest': None,
            'required': True,
        },
        'code_commit': None,
        'entrypoints': {
            'verify': {'supported': True, 'owner': 'scripts/science/research-method/method.py',
                       'argv': ['verify.py'], 'digest': _digest(verifier)},
            'reanalyse': {'supported': True, 'owner': 'scripts/science/pybamm-sweep/check.py',
                          'argv': ['research_reanalyse.py', 'reference.jsonl', 'results.jsonl'],
                          'digest': _digest(ROOT / 'research_reanalyse.py')},
            'rerun': {'supported': True, 'owner': 'scripts/science/pybamm-sweep/run.py',
                      'argv': ['research_rerun.py'], 'digest': _digest(ROOT / 'research_rerun.py')},
        },
        'outputs': [
            {'name': 'terminal_voltage', 'unit': 'V', 'rule': 'abs(a-b) <= max(1e-5 V, 1e-6*max(abs(a),abs(b)))'},
            {'name': 'current', 'unit': 'A', 'rule': 'constant current within 1e-9 A'},
            {'name': 'discharge_capacity', 'unit': 'Ah', 'rule': 'I*t/3600 within 1e-7 Ah'},
        ],
        'checker': {'id': 'pybamm-sweep-check', 'version': '1', 'digest': _digest(ROOT / 'check.py'),
                    'threshold': 'voltage atol 1e-5 V and rtol 1e-6', 'path': 'check.py'},
        'resources': {'budget': 'one CPU thread, one 0-600 s discharge per input'},
        'license': 'unknown',
        'domain': {
            'bundle_digest': 'sha256:' + identity.sha256,
            'dependency_licenses': ['BSD-3-Clause'],
            'model': manifest['model'],
            'parameter_set': manifest['parameter_set'],
            'solver': manifest['solver'],
            'reanalyse': 'Archived output checked again. Not a new solve.',
            'scientific_acceptance': 'not_assessed',
        },
    })


def observe(python):
    """Ask a Python whether it matches the lock. This does not solve."""
    import subprocess
    probe = r'''
import json, platform, sys
from importlib.metadata import PackageNotFoundError, version
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from bundle import load_identity
identity = load_identity()
matched = platform.python_version() == identity.method.python
missing = []
for name, pinned in identity.environment.packages:
    try:
        got = version(name)
    except PackageNotFoundError:
        got = None
    if got != pinned:
        matched = False
        missing.append(name)
print(json.dumps({"python": platform.python_version(), "packages_match": matched and not missing}))
'''
    completed = subprocess.run([python, '-c', probe, str(ROOT)], capture_output=True, text=True, check=False)
    if completed.returncode != 0:
        return {'python': None, 'lock_digest': None, 'image_digest': None, 'packages_match': False}
    value = json.loads(completed.stdout)
    sealed = card()
    return {
        'python': value['python'] if value['packages_match'] else None,
        'lock_digest': sealed['environment']['lock_digest'] if value['packages_match'] else None,
        'image_digest': None,
        'packages_match': value['packages_match'],
    }


def preflight_input(experiment, python_observation, action='new_input'):
    return shared.admit(card(), {'action': action, 'inputs': {'experiment': experiment}}, python_observation)


def lines_for(path, experiments):
    wanted = set(experiments)
    selected = []
    for line in Path(path).read_bytes().splitlines(keepends=True):
        if not line.strip():
            continue
        identity = json.loads(line)['experiment']['id']
        if identity in wanted:
            selected.append(line if line.endswith(b'\n') else line + b'\n')
    if len(selected) != len(wanted):
        raise shared.Reject('missing_file')
    return b''.join(selected)


def describe():
    """File roles a package would contain. This reads no result and solves nothing."""
    files = [{'path': name, 'role': 'included'} for name in PACKAGE_SOURCES]
    files.extend([
        {'path': 'results.jsonl', 'role': 'included'},
        {'path': 'reference.jsonl', 'role': 'reference'},
        {'path': 'comparison.json', 'role': 'included'},
        {'path': 'check-receipt.json', 'role': 'included'},
        {'path': 'verify.py', 'role': 'included'},
        {'path': 'method.json', 'role': 'included'},
    ])
    return files


def export_package(root, results, reference, experiments, primary):
    """Write a package for fresh results. results and reference are JSONL paths."""
    sealed = card()
    fresh = Path(results).read_bytes()
    archived = lines_for(reference, experiments)
    checked = report(reference, results)
    got = {row['experiment'] for row in checked['rows']}
    passed = got == set(experiments) and all(row['consistent'] for row in checked['rows'])
    receipt = {
        'experiments': list(experiments), 'primary': primary, 'rows': checked['rows'],
        'fresh_sha256': shared.sha256(fresh), 'reference_sha256': shared.sha256(archived),
        'same_input': len(set(experiments)) == 1, 'owner': checked['owner'],
        'scientific_acceptance': 'not_assessed', 'consistent': passed,
        'fresh_matches_reference_bytes': fresh == archived,
    }
    receipt_bytes = shared.canonical(receipt)
    comparison = dict(receipt)
    prior = [shared.sha256(line) for line in archived.splitlines() if line.strip()]
    body = {
        'schema': shared.SCHEMA_PACKAGE, 'method_id': sealed['id'], 'method_version': sealed['version'],
        'method_digest': sealed['digest'], 'action': 'new_input', 'fresh_execution': True,
        'inputs': [{'name': 'experiment', 'value': item, 'unit': '1', 'sha256': shared.sha256(item)} for item in experiments],
        'parameters': {'experiment': primary, 'compared': list(experiments)}, 'seeds': [],
        'attempt': {'id': shared.sha256(fresh)[7:23]},
        'outputs': [
            {'name': 'terminal_voltage', 'unit': 'V', 'path': 'results.jsonl', 'sha256': shared.sha256(fresh), 'fresh': True},
            {'name': 'current', 'unit': 'A', 'path': 'results.jsonl', 'sha256': shared.sha256(fresh), 'fresh': True},
            {'name': 'discharge_capacity', 'unit': 'Ah', 'path': 'results.jsonl', 'sha256': shared.sha256(fresh), 'fresh': True},
        ],
        'prior_output_sha256': prior, 'limitations': ['License of the Pero method files is unknown'],
        'missing': [], 'license': 'unknown', 'export_authorization': 'unknown', 'finding_revision': '1',
        'check': {'checker_id': sealed['checker']['id'], 'checker_version': sealed['checker']['version'],
                  'checker_digest': sealed['checker']['digest'], 'status': 'pass' if passed else 'fail',
                  'receipt_sha256': shared.sha256(receipt_bytes)},
        'entrypoints': sealed['entrypoints'],
    }
    blobs = {name: ('included', (ROOT / name).read_bytes()) for name in PACKAGE_SOURCES}
    blobs['results.jsonl'] = ('included', fresh)
    blobs['reference.jsonl'] = ('reference', archived)
    blobs['comparison.json'] = ('included', shared.canonical(comparison))
    blobs['check-receipt.json'] = ('included', receipt_bytes)
    return shared.build_package(root, sealed, body, blobs)
