"""One analysis intent for an authorized dataset version. This does not start a workflow."""
from dataclasses import dataclass
import hashlib


@dataclass(frozen=True)
class AnalysisIntent:
    project: str
    dataset_id: str
    version: str
    intent_id: str

    def public(self):
        return {'project': self.project, 'datasetId': self.dataset_id, 'version': self.version, 'intentId': self.intent_id}

    @classmethod
    def from_dict(cls, value):
        return cls(value['project'], value['datasetId'], value['version'], value['intentId'])


def record_version(dataset, version, authorized, existing):
    """Return the same intents when the version is already recorded or not authorized."""
    dataset.require_version(version)
    if not dataset.projectRef or dataset.projectRef not in authorized:
        return existing
    intent_id = hashlib.sha256(f'{dataset.projectRef}\n{dataset.id}\n{version}'.encode()).hexdigest()
    if any(item.intent_id == intent_id for item in existing):
        return existing
    return existing + (AnalysisIntent(dataset.projectRef, dataset.id, version, intent_id),)
