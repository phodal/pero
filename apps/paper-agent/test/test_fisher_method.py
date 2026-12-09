"""Fisher uses the shared card and does not offer an original-experiment rerun."""
import unittest

from paper_agent.fisher_method import card, preflight_table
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


if __name__ == '__main__':
    unittest.main()
