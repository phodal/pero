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


@dataclass(frozen=True)
class AnalysisResult:
    """The one analysis kept beside an authorized version. It is not a workflow run."""
    project: str
    dataset_id: str
    version: str
    sha256: str
    rows: int | None
    status: str

    def public(self):
        return {'project': self.project, 'datasetId': self.dataset_id, 'version': self.version,
                'sha256': self.sha256, 'rows': self.rows, 'status': self.status}

    @classmethod
    def from_dict(cls, value):
        return cls(value['project'], value['datasetId'], value['version'], value['sha256'], value['rows'], value['status'])


def arrive(dataset, version, authorized, existing, analyze):
    """Drive analyze once for a new authorized version. Unauthorized and duplicate arrivals do not call it."""
    updated = record_version(dataset, version, authorized, existing)
    if updated == existing:
        return existing, None
    described = analyze(dataset, version)
    if described['datasetId'] != dataset.id or described['version'] != version or described['status'] not in ('ready', 'unavailable'):
        raise ValueError('Analysis result does not match the authorized version')
    if not isinstance(described['sha256'], str) or len(described['sha256']) != 64:
        raise ValueError('Analysis result needs the version digest')
    result = AnalysisResult(dataset.projectRef, dataset.id, version, described['sha256'], described['rows'], described['status'])
    return updated, result
