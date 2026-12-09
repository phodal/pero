"""The PyBaMM card uses the shared preflight and refuses copied reference bytes."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import research_method
from bundle import load_identity

ROOT = Path(__file__).resolve().parent


class PyBaMMMethodTests(unittest.TestCase):
    def test_same_card_blocks_invalid_input_and_missing_environment(self):
        sealed = research_method.card()
        self.assertEqual(sealed['id'], 'pybamm-dfn-chen2020-v1')
        self.assertEqual(sealed['version'], '25.10.2')
        self.assertEqual(sealed['domain']['bundle_digest'], 'sha256:' + load_identity().sha256)
        self.assertFalse(sealed['entrypoints']['reanalyse']['owner'].endswith('run.py'))
        seen = {'python': '3.12.11', 'lock_digest': sealed['environment']['lock_digest'], 'image_digest': None}
        ready = research_method.preflight_input('c10-t298', seen)
        rejected = research_method.preflight_input('c99-t999', seen)
        missing = research_method.preflight_input('c10-t298', {'python': None, 'lock_digest': None, 'image_digest': None})
        self.assertTrue(ready['execute'])
        self.assertFalse(rejected['execute'])
        self.assertIn('input_rejected', [gap['code'] for gap in rejected['gaps']])
        self.assertFalse(missing['execute'])
        self.assertIn('environment_missing', [gap['code'] for gap in missing['gaps']])
        self.assertFalse(Path('/tmp/pero-316-not-created.jsonl').exists())

    def test_copied_reference_is_not_a_fresh_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            copied = Path(tmp) / 'copied.jsonl'
            source = (ROOT / 'reference.jsonl').read_bytes().splitlines()[0] + b'\n'
            copied.write_bytes(source)
            root = Path(tmp) / 'pkg'
            research_method.export_package(root, copied, ROOT / 'reference.jsonl', ['c05-t298'], 'c05-t298')
            report = research_method.shared.verify_directory(root)
            self.assertNotEqual(report['verdict'], 'PASS')
            self.assertIn('reused_output', report['reasons'])
            self.assertEqual(report['license'], 'unknown')
            self.assertNotEqual(report['export'], 'PASS')

    def test_cli_preflight_does_not_execute(self):
        cli = ROOT.parent / 'research-method' / 'cli.py'
        completed = subprocess.run([sys.executable, str(cli), 'preflight', '--method', 'pybamm-dfn-chen2020-v1',
                                    '--action', 'new_input', '--input', 'nope', '--python', sys.executable],
                                   capture_output=True, text=True, check=False)
        value = json.loads(completed.stdout)
        self.assertFalse(value['execute'])
        self.assertFalse(value['ready'])
        self.assertNotEqual(completed.returncode, 0)
