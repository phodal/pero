"""One table for the shared method card and research package."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import method

HERE = Path(__file__).parent
VERIFIER = HERE.joinpath('method.py').read_bytes()
CHECKER = b'print("checked")\n'
REANALYSE = b'raise SystemExit(0)\n'
RERUN = b'import pathlib, sys\npathlib.Path(sys.argv[1]).write_bytes(b"ran\\n")\n'
COPY = b'import pathlib, sys\npathlib.Path(sys.argv[1]).write_bytes(pathlib.Path("reference.txt").read_bytes())\n'


def card(rerun_bytes=RERUN, license_name='MIT'):
    document = {
        'schema': method.SCHEMA_METHOD, 'id': 'example-method', 'version': '1',
        'name': 'Example method', 'applicability': ['Synthetic inputs only'],
        'inputs': [{'name': 'experiment', 'unit': '1', 'kind': 'enum', 'values': ['a', 'b']}],
        'environment': {'python': '3.12', 'lock_digest': method.sha256(b'lock'), 'image_digest': None, 'required': True},
        'code_commit': None,
        'entrypoints': {
            'verify': {'supported': True, 'owner': 'research-method/method.py', 'argv': ['verify.py'], 'digest': method.sha256(VERIFIER)},
            'reanalyse': {'supported': True, 'owner': 'example/reanalyse.py', 'argv': ['reanalyse.py'], 'digest': method.sha256(REANALYSE)},
            'rerun': {'supported': True, 'owner': 'example/rerun.py', 'argv': ['rerun.py', 'rerun-output.jsonl'], 'digest': method.sha256(rerun_bytes)},
        },
        'outputs': [{'name': 'result', 'unit': 'count', 'rule': 'exact archived bytes'}],
        'checker': {'id': 'example-check', 'version': '1', 'digest': method.sha256(CHECKER), 'threshold': 'exact', 'path': 'check.py'},
        'resources': {'budget': 'one local process'}, 'license': license_name, 'domain': {'case': 'synthetic'},
    }
    return method.seal_method(document)


def package_body(sealed, action='new_input'):
    fresh = action != 'reanalyse'
    result = b'fresh\n' if fresh else b'archived\n'
    return {
        'schema': method.SCHEMA_PACKAGE, 'method_id': sealed['id'], 'method_version': sealed['version'],
        'method_digest': sealed['digest'], 'action': action, 'fresh_execution': fresh,
        'inputs': [{'name': 'experiment', 'value': 'b', 'unit': '1', 'sha256': method.sha256(b'b')}],
        'parameters': {'previous': 'a'}, 'seeds': [], 'attempt': {'id': 'attempt-1'},
        'outputs': [{'name': 'result', 'unit': 'count', 'path': 'result.txt', 'sha256': method.sha256(result), 'fresh': fresh}],
        'prior_output_sha256': [method.sha256(b'old')],
        'limitations': [] if fresh else ['Reanalysis of archived bytes, not a new execution'],
        'missing': [], 'license': sealed['license'], 'export_authorization': 'granted',
        'finding_revision': '1',
        'check': {'checker_id': 'example-check', 'checker_version': '1', 'checker_digest': method.sha256(CHECKER),
                  'status': 'pass', 'receipt_sha256': method.sha256(b'receipt')},
        'entrypoints': sealed['entrypoints'],
    }, {'check.py': ('included', CHECKER), 'reanalyse.py': ('included', REANALYSE),
        'rerun.py': ('included', RERUN), 'result.txt': ('included', result),
        'reference.txt': ('reference', b'old\n'), 'notes.txt': ('reference_only', method.sha256(b'hidden'))}


def build(root, action='new_input', rerun_bytes=RERUN, license_name='MIT'):
    sealed = card(rerun_bytes, license_name)
    if rerun_bytes != RERUN:
        sealed = card(rerun_bytes, license_name)
    body, blobs = package_body(sealed, action)
    blobs['rerun.py'] = ('included', rerun_bytes)
    # The rerun digest in the card must match these bytes. package_body copied entrypoints.
    return method.build_package(root, sealed, body, blobs)


class MethodPackageTests(unittest.TestCase):
    def test_preflight_blocks_before_any_execution(self):
        sealed = card()
        seen = {'python': '3.12.11', 'lock_digest': method.sha256(b'lock'), 'image_digest': None}
        cases = [
            ({'action': 'new_input', 'inputs': {'experiment': 'b'}}, seen, True, ''),
            ({'action': 'new_input', 'inputs': {'experiment': 'nope'}}, seen, False, 'input_rejected'),
            ({'action': 'new_input', 'inputs': {'experiment': 'a'}}, {'python': None, 'lock_digest': None, 'image_digest': None}, False, 'environment_missing'),
            ({'action': 'new_input', 'inputs': {'experiment': 'a'}}, {'python': '3.11.0', 'lock_digest': method.sha256(b'lock'), 'image_digest': None}, False, 'environment_mismatch'),
            ({'action': 'rerun', 'inputs': {'experiment': 'a'}}, seen, True, ''),
        ]
        unsupported = method.seal_method({**{k: v for k, v in sealed.items() if k != 'digest'}, 'entrypoints': {
            **sealed['entrypoints'], 'rerun': {'supported': False, 'owner': 'none', 'argv': [], 'digest': None}}})
        cases.append(({'action': 'rerun', 'inputs': {'experiment': 'a'}}, seen, False, 'unsupported_action'))
        for proposal, observation, ready, code in cases[:-1]:
            report = method.admit(sealed, proposal, observation)
            self.assertEqual(report['ready'], ready)
            self.assertEqual(report['execute'], ready)
            if code:
                self.assertIn(code, [gap['code'] for gap in report['gaps']])
        blocked = method.admit(unsupported, cases[-1][0], cases[-1][1])
        self.assertFalse(blocked['execute'])
        self.assertIn('unsupported_action', [gap['code'] for gap in blocked['gaps']])

    def test_private_path_and_unknown_license_cannot_pass(self):
        with self.assertRaises(method.Reject):
            method.seal_method({**{k: v for k, v in card().items() if k != 'digest'},
                                'applicability': ['see /Users/private/input']})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'pkg'
            sealed = build(root)
            self.assertEqual(method.verify_directory(root)['verdict'], 'PASS')
            unknown = json.loads((root / 'method.json').read_text())
            unknown['license'] = 'unknown'
            unknown = method.seal_method({k: v for k, v in unknown.items() if k != 'digest'})
            body = json.loads((root / 'package.json').read_text())
            body['license'] = 'unknown'
            body['method_digest'] = unknown['digest']
            (root / 'method.json').write_bytes(method.canonical(unknown))
            rewritten = method.seal_package(unknown, body)
            (root / 'package.json').write_bytes(method.canonical(rewritten))
            # method.json's recorded hash changed with the license. Rebuild is the honest case.
            report = method.verify_directory(root)
            self.assertNotEqual(report['verdict'], 'PASS')
            self.assertIn(report['license'], ('unknown', 'MIT'))
            self.assertTrue('license_unknown' in report['reasons'] or 'file_digest' in report['reasons'] or 'method_digest' in report['reasons'])

    def test_clean_directory_and_tamper_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'pkg'
            build(root)
            clean = Path(tmp) / 'clean'
            shutil.copytree(root, clean)
            completed = subprocess.run([sys.executable, '-I', '-S', 'verify.py'], cwd=clean, capture_output=True, text=True, check=False)
            self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
            self.assertIn('"verdict": "PASS"', completed.stdout)
            analysed = subprocess.run([sys.executable, '-I', '-S', 'verify.py', 'reanalyse'], cwd=clean, capture_output=True, text=True, check=False)
            self.assertEqual(analysed.returncode, 0, analysed.stdout + analysed.stderr)
            mutations = [
                ('digest', lambda path: _replace(path / 'package.json', 'digest', 'sha256:' + '0' * 64)),
                ('missing', lambda path: (path / 'result.txt').unlink()),
                ('unit', lambda path: _replace(path / 'package.json', 'unit', 'mole', once=True)),
                ('checker', lambda path: (path / 'check.py').write_bytes(CHECKER + b'# changed\n')),
                ('reused', lambda path: _reuse(path)),
                ('unauthorized', lambda path: _replace(path / 'package.json', 'export_authorization', 'denied')),
            ]
            for name, mutate in mutations:
                case = Path(tmp) / name
                shutil.copytree(root, case)
                mutate(case)
                report = method.verify_directory(case)
                self.assertNotEqual(report['verdict'], 'PASS', name)
                self.assertNotIn(report['scientific'], ('PASS',) if name != 'digest' else ())

    def test_json_reuse_hashes_exact_numbers_and_handles_invalid_input(self):
        equivalents = [b'{"a":[1, -0.0, 1e400]}', b'{"a":[1.00, 0, 10e399]}']
        self.assertTrue(method._content_hashes(equivalents[0]) & method._content_hashes(equivalents[1]))
        for left, right in [
            (b'{"x":9007199254740992}', b'{"x":9007199254740993.0}'),
            (b'{"x":0.123456789012345678901}', b'{"x":0.123456789012345678902}'),
            (b'{"x":1}', b'{"x":"1"}'),
            (b'{"x":1}', b'["object",{"x":["number",0,0,"1"]}]'),
        ]:
            self.assertFalse(method._content_hashes(left) & method._content_hashes(right))
        invalid = b'{"x":NaN}'
        self.assertEqual(method._content_hashes(invalid), {method.sha256(invalid)})

    def test_reserialized_json_is_reused_output(self):
        reference = b'{"b": 1, "a": 2}\n'
        rewritten = b'{\n  "a": 2,\n  "b": 1\n}\n'
        changed = b'{"a": 3, "b": 1}\n'
        sealed = card()
        with tempfile.TemporaryDirectory() as tmp:
            same = Path(tmp) / 'same'
            body, blobs = package_body(sealed)
            body['outputs'][0]['sha256'] = method.sha256(rewritten)
            blobs['result.txt'] = ('included', rewritten)
            blobs['reference.txt'] = ('reference', reference)
            method.build_package(same, sealed, body, blobs)
            report = method.verify_directory(same)
            self.assertIn('reused_output', report['reasons'])
            self.assertNotEqual(report['verdict'], 'PASS')

            other = Path(tmp) / 'other'
            body, blobs = package_body(sealed)
            body['outputs'][0]['sha256'] = method.sha256(changed)
            blobs['result.txt'] = ('included', changed)
            blobs['reference.txt'] = ('reference', reference)
            method.build_package(other, sealed, body, blobs)
            self.assertEqual(method.verify_directory(other)['verdict'], 'PASS')

            rewrite = (
                'import json, pathlib, sys\n'
                'value = json.loads(pathlib.Path("reference.txt").read_text())\n'
                'pathlib.Path(sys.argv[1]).write_text(json.dumps(value, indent=2) + "\\n")\n'
            ).encode()
            rerun_root = Path(tmp) / 'rerun'
            rerun_card = card(rewrite)
            body, blobs = package_body(rerun_card)
            blobs['reference.txt'] = ('reference', reference)
            blobs['rerun.py'] = ('included', rewrite)
            method.build_package(rerun_root, rerun_card, body, blobs)
            rerun = method.verify_directory(rerun_root, 'rerun')
            self.assertIn('reused_output', rerun['reasons'])
            self.assertNotEqual(rerun['verdict'], 'PASS')

    def test_rerun_that_copies_reference_bytes_is_not_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'pkg'
            build(root, rerun_bytes=COPY)
            report = method.verify_directory(root, 'rerun')
            self.assertNotEqual(report['verdict'], 'PASS')
            self.assertIn('reused_output', report['reasons'])

    def test_missing_original_is_not_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'pkg'
            build(root, action='reanalyse')
            report = method.verify_directory(root, 'reanalyse')
            self.assertEqual(report['scientific'], 'PASS')
            self.assertEqual(report['verdict'], 'PASS')
            (root / 'result.txt').unlink()
            failed = method.verify_directory(root, 'reanalyse')
            self.assertNotEqual(failed['verdict'], 'PASS')
            self.assertEqual(failed['scientific'], 'NOT_RUN')


def _replace(path, key, value, once=False):
    document = json.loads(path.read_text())

    def visit(node):
        if isinstance(node, dict):
            for name in list(node):
                if name == key and (not once or node[name] != value):
                    node[name] = value
                    if once:
                        return True
                elif visit(node[name]) and once:
                    return True
        elif isinstance(node, list):
            for item in node:
                if visit(item) and once:
                    return True
        return False

    visit(document)
    path.write_bytes(method.canonical(document))


def _reuse(path):
    (path / 'result.txt').write_bytes((path / 'reference.txt').read_bytes())
    document = json.loads((path / 'package.json').read_text())
    digest = method.sha256((path / 'reference.txt').read_bytes())
    for item in document['files']:
        if item['path'] == 'result.txt':
            item['sha256'] = digest
    for item in document['outputs']:
        item['sha256'] = digest
    document.pop('digest', None)
    method_card = json.loads((path / 'method.json').read_text())
    path.joinpath('package.json').write_bytes(method.canonical(method.seal_package(method_card, document)))


if __name__ == '__main__':
    unittest.main()
