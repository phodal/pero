import base64
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'backend'))
from analysis_intent import record_version
from catalog import Catalog, ImportFile


def publish(catalog, project, body):
    return catalog.import_file(ImportFile.parse(dict(
        name='measurements.csv', kind='dataset', projectRef=project,
        content=base64.b64encode(body).decode())))


class AnalysisIntentTest(unittest.TestCase):
    def test_one_intent_per_authorized_version_and_none_without_a_project(self):
        with tempfile.TemporaryDirectory() as root:
            catalog = Catalog(root)
            first = publish(catalog, 'lab', b'id,value\n1,2\n')
            dataset = next(item for item in catalog.datasets if first.id in item.versions)
            again = record_version(dataset, first.id, ('lab',), catalog.intents)
            self.assertEqual(again, catalog.intents)
            self.assertEqual(len(catalog.intents), 1)
            second = catalog.import_file(ImportFile.parse(dict(
                name='measurements.csv', kind='dataset', datasetId=dataset.id, projectRef='lab',
                content=base64.b64encode(b'id,value\n1,3\n').decode())))
            self.assertEqual(len(catalog.intents), 2)
            self.assertEqual({item.version for item in catalog.intents}, {first.id, second.id})
            self.assertTrue(all(item.project == 'lab' for item in catalog.intents))
            reopened = Catalog(root)
            self.assertEqual(reopened.intents, catalog.intents)
            self.assertNotIn('analysisIntents', Path(root, 'catalog.json').read_text())
            unauthorized = record_version(dataset, first.id, ('other',), ())
            self.assertEqual(unauthorized, ())

        with tempfile.TemporaryDirectory() as root:
            catalog = Catalog(root)
            publish(catalog, '', b'id,value\n1,2\n')
            self.assertEqual(catalog.intents, ())
            self.assertFalse((Path(root) / 'analysis-intents.json').exists())


if __name__ == '__main__':
    unittest.main()
