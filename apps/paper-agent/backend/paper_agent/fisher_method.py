"""Shared card for the Fisher Table III reanalysis. The arithmetic stays in its owners."""
from pathlib import Path
import sys

SHARED = Path(__file__).resolve().parents[4] / 'scripts' / 'science' / 'research-method'
sys.path.insert(0, str(SHARED))

import method as shared
from .fisher_result import CASE, DATA_SHA256, PDF_SHA256, REPORTED, UNIT
from .fisher_reproduction import pipeline_digest

CHECKER = Path(__file__).with_name('fisher_verify.py')
EVIDENCE = (
    'spec.json', 'selection.json', 'data.csv', 'observations.json', 'execution.json',
    'manifest.json', 'comparison.json', 'independent.json', 'verify.py',
)


def card():
    checker = CHECKER.read_bytes()
    verifier = (SHARED / 'method.py').read_bytes()
    return shared.seal_method({
        'schema': shared.SCHEMA_METHOD,
        'id': CASE,
        'version': '1',
        'name': 'Fisher 1936 Table III sepal-length sum of squares',
        'applicability': [
            'One Table III value from the fixed Table I transcription',
            'Not a rerun of the original experiment',
            'Not a whole-paper reproduction',
        ],
        'inputs': [{'name': 'table', 'unit': 'cm', 'kind': 'sha256', 'sha256': 'sha256:' + DATA_SHA256}],
        'environment': {'python': '3.12', 'lock_digest': None, 'image_digest': None, 'required': True},
        'code_commit': None,
        'entrypoints': {
            'verify': {'supported': True, 'owner': 'scripts/science/research-method/method.py',
                       'argv': ['verify.py'], 'digest': shared.sha256(verifier)},
            'reanalyse': {'supported': True, 'owner': 'paper_agent.fisher_verify',
                          'argv': ['-I', '-S', 'evidence/verify.py', '--bundle', 'evidence'],
                          'digest': shared.sha256(checker)},
            'rerun': {'supported': False, 'owner': 'paper_agent.fisher_reproduction', 'argv': [], 'digest': None},
        },
        'outputs': [{'name': 'within_species_sum_squares', 'unit': UNIT, 'rule': 'absolute tolerance 0.00005 cm^2'}],
        'checker': {'id': 'fisher-verify', 'version': '1', 'digest': shared.sha256(checker),
                    'threshold': '0.00005 cm^2', 'path': 'evidence/verify.py'},
        'resources': {'budget': 'one standard-library recomputation of 100 values'},
        'license': 'unknown',
        'domain': {
            'pipeline_digest': pipeline_digest(),
            'reported': REPORTED,
            'unit': UNIT,
            'paper_verdict': 'NOT_ASSESSED',
            'pdf_sha256': 'sha256:' + PDF_SHA256,
            'reanalyse': 'Exact raw-moment recomputation from the archived table',
        },
    })


def preflight_table(table_sha256, python_version, action='reanalyse'):
    return shared.admit(card(), {'action': action, 'inputs': {'table': table_sha256}}, {
        'python': python_version, 'lock_digest': None, 'image_digest': None,
    })


def describe(include_pdf):
    """File roles for one attempt. The PDF bytes are not read."""
    files = [{'path': 'evidence/' + name, 'role': 'included'} for name in EVIDENCE]
    if include_pdf:
        files.append({'path': 'evidence/paper.pdf', 'role': 'included'})
        missing = []
    else:
        files.append({'path': 'evidence/paper.pdf', 'role': 'reference_only'})
        missing = ['evidence/paper.pdf']
    files.extend([
        {'path': 'verify.py', 'role': 'included'},
        {'path': 'method.json', 'role': 'included'},
    ])
    return files, missing


class AttemptExportError(shared.Reject):
    def __init__(self, code, artifact):
        super().__init__(code)
        self.artifact = artifact


def export_package(root, attempt, include_pdf):
    """Copy one saved attempt. The PDF is included only when the caller already has it."""
    attempt = Path(attempt)
    sealed = card()
    evidence = {}
    for name in EVIDENCE:
        source = attempt / name
        if not source.is_file():
            raise AttemptExportError('missing_file', name)
        data = source.read_bytes()
        if name == 'verify.py' and shared.sha256(data) != shared.sha256(CHECKER.read_bytes()):
            raise AttemptExportError('checker', name)
        evidence['evidence/' + name] = ('included', data)
    pdf = attempt / 'paper.pdf'
    if include_pdf:
        if not pdf.is_file():
            raise AttemptExportError('missing_file', 'paper.pdf')
        evidence['evidence/paper.pdf'] = ('included', pdf.read_bytes())
        missing = []
    else:
        evidence['evidence/paper.pdf'] = ('reference_only', 'sha256:' + PDF_SHA256)
        missing = ['evidence/paper.pdf']
    observations = json_bytes(attempt / 'observations.json')
    body = {
        'schema': shared.SCHEMA_PACKAGE, 'method_id': sealed['id'], 'method_version': sealed['version'],
        'method_digest': sealed['digest'], 'action': 'reanalyse', 'fresh_execution': False,
        'inputs': [{'name': 'table', 'value': 'sha256:' + DATA_SHA256, 'unit': 'cm', 'sha256': 'sha256:' + DATA_SHA256}],
        'parameters': {'source': 'Fisher 1936 Table I transcription'}, 'seeds': [],
        'attempt': {'id': attempt.name},
        'outputs': [{'name': 'within_species_sum_squares', 'unit': UNIT, 'path': 'evidence/observations.json',
                     'sha256': shared.sha256(observations), 'fresh': False}],
        'prior_output_sha256': [],
        'limitations': ['This recomputes one archived statistic. It is not a rerun of the original experiment.'],
        'missing': missing, 'license': 'unknown', 'export_authorization': 'unknown',
        'finding_revision': attempt.name,
        'check': {'checker_id': sealed['checker']['id'], 'checker_version': sealed['checker']['version'],
                  'checker_digest': sealed['checker']['digest'], 'status': 'not_run',
                  'receipt_sha256': shared.sha256(b'not-run')},
        'entrypoints': sealed['entrypoints'],
    }
    return shared.build_package(root, sealed, body, evidence)


def json_bytes(path):
    return Path(path).read_bytes()
