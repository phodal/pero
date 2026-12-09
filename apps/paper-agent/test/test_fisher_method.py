"""Fisher uses the shared card and does not offer an original-experiment rerun."""
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import unittest

from paper_agent.fisher_method import card, describe, preflight_table
from paper_agent.fisher_result import DATA_SHA256


class FisherMethodTests(unittest.TestCase):
    def test_reanalyse_is_the_only_execution_and_other_inputs_block(self):
        sealed = card()
        self.assertFalse(sealed['entrypoints']['rerun']['supported'])
        self.assertIn('Not a rerun of the original experiment', sealed['applicability'])
        self.assertEqual(sealed['outputs'][0]['unit'], 'cm^2')
        self.assertEqual(sealed['license'], 'unknown')
        legal = preflight_table('sha256:' + DATA_SHA256, '3.12.11')
        wrong = preflight_table('sha256:' + '0' * 64, '3.12.11')
        rerun = preflight_table('sha256:' + DATA_SHA256, '3.12.11', action='rerun')
        missing = preflight_table('sha256:' + DATA_SHA256, None)
        self.assertTrue(legal['execute'])
        self.assertEqual(legal['action'], 'reanalyse')
        self.assertFalse(wrong['execute'])
        self.assertIn('input_rejected', [gap['code'] for gap in wrong['gaps']])
        self.assertFalse(rerun['execute'])
        self.assertIn('unsupported_action', [gap['code'] for gap in rerun['gaps']])
        self.assertFalse(missing['execute'])
        self.assertIn('environment_missing', [gap['code'] for gap in missing['gaps']])
        hidden, missing_pdf = describe(False)
        self.assertEqual(missing_pdf, ['evidence/paper.pdf'])
        self.assertIn({'path': 'evidence/paper.pdf', 'role': 'reference_only'}, hidden)
        present, none_missing = describe(True)
        self.assertEqual(none_missing, [])
        self.assertIn({'path': 'evidence/paper.pdf', 'role': 'included'}, present)
        cli = Path(__file__).resolve().parents[3] / 'scripts/science/research-method/cli.py'
        env = os.environ.copy()
        env.pop('PERO_FISHER_ATTEMPT', None)
        shown = subprocess.run([sys.executable, str(cli), 'preview', '--method', sealed['id']],
                               capture_output=True, text=True, check=False, env=env)
        preview = json.loads(shown.stdout)
        self.assertFalse(preview['execute'])
        self.assertEqual(preview['export'], 'FAIL')
        self.assertEqual(preview['reference_only'], ['evidence/paper.pdf'])
        self.assertEqual(preview['missing'], ['evidence/paper.pdf'])
        ran = subprocess.run([sys.executable, str(cli), 'run', '--method', sealed['id'],
                              '--action', 'reanalyse', '--input', 'table', '--python', sys.executable],
                             capture_output=True, text=True, check=False, env=env)
        value = json.loads(ran.stdout)
        self.assertFalse(value['execute'])
        if platform.python_version().startswith('3.12'):
            self.assertIn('paper.pdf', json.dumps(value['gaps']))


if __name__ == '__main__':
    unittest.main()
