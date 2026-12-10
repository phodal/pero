"""Append one researcher-authored claim and its pinned Run or attempt to an existing entry."""
from dataclasses import dataclass
from hashlib import sha256
import json
import re
from uuid import UUID

from dataset_findings import KIND as DATASET_RUN, DatasetRunSource, index_finding
from document import fields, integer, string
from operations import AddEvidence, AddExperiment, AddFinding, apply_operations
from scientific_block import accept_reference
from store import RevisionConflict

PINNED = re.compile('[a-f0-9]{64}')
EVIDENCE_KINDS = {'run-artifact-file', 'campaign-evidence', DATASET_RUN}


def _key(actor, request, salt=''):
    material = [actor, request, salt] if salt else [actor, request]
    return sha256(json.dumps(material, separators=(',', ':')).encode()).hexdigest()


def _pinned(source, kinds):
    if source['app'] != 'control-plane' or source['kind'] not in kinds or not PINNED.fullmatch(source['version']):
        raise ValueError('Expected a pinned control-plane reference')


@dataclass(frozen=True)
class SharedFinding:
    base_revision: int
    evidence_id: str
    finding: AddFinding
    evidence: dict
    experiment: dict | None = None
    dataset_source: DatasetRunSource | None = None

    @classmethod
    def parse(cls, data):
        fields(data, {'entryId', 'baseRevision', 'requestId', 'actor', 'claim', 'limitations', 'label', 'source'}, {'experiment'})
        actor = string(data['actor'], 'project client', 128, required=True)
        request = string(data['requestId'], 'request ID', 36, required=True)
        if str(UUID(request)) != request:
            raise ValueError('Invalid request ID')
        key = _key(actor, request)
        evidence_id = 'evidence-' + key[:32]
        evidence = accept_reference('evidence')({'blockId': evidence_id}, data['label'], data['source'])
        _pinned(evidence['source'], EVIDENCE_KINDS)
        cited = [evidence_id]
        experiment = None
        if 'experiment' in data:
            body = fields(data['experiment'], {'label', 'source'})
            experiment_id = 'experiment-' + _key(actor, request, 'experiment')[:32]
            experiment = accept_reference('experiment')({'blockId': experiment_id}, body['label'], body['source'])
            _pinned(experiment['source'], {'campaign-attempt'})
            cited = [experiment_id, evidence_id]
        dataset = DatasetRunSource.from_validated_wire(evidence['source']) if evidence['source']['kind'] == DATASET_RUN else None
        limit = 4000 if dataset else 32768
        finding = AddFinding('finding-' + key[32:], string(data['claim'], 'claim', limit, required=True),
                             string(data['limitations'], 'limitations', limit), cited)
        return cls(integer(data['baseRevision'], 'base revision'), evidence_id, finding, evidence, experiment, dataset)

    def apply(self, document):
        operations = []
        if self.experiment is not None:
            operations.append(AddExperiment(self.experiment))
        operations.extend([AddEvidence(self.evidence), self.finding])
        return apply_operations(document, operations)

    def save(self, store, entry_id):
        try:
            if self.dataset_source is not None:
                def record(connection, entry):
                    index_finding(connection, entry, self.dataset_source, self.finding.identity, self.evidence_id)

                entry, _ = store.commit(entry_id, self.base_revision, self.apply, record=record)
            else:
                entry = store.commit(entry_id, self.base_revision, self.apply)
        except RevisionConflict as conflict:
            if conflict.current_revision <= self.base_revision:
                raise
            # The immutable successor of the submitted base records the original outcome,
            # even when the user subsequently edits the Finding in a newer revision.
            entry = store.read(entry_id, self.base_revision + 1)
            evidence = entry.document.block(self.evidence_id)
            finding = entry.document.block(self.finding.identity)
            experiment_ok = self.experiment is None or _same(entry, 'experiment', self.experiment)
            if not experiment_ok or not _same_block(evidence, 'evidence', self.evidence, self.dataset_source) or not finding or finding.get('type') != 'finding' or finding.get('attrs') != {
                'blockId': self.finding.identity, 'claim': self.finding.claim,
                'limitations': self.finding.limitations, 'evidenceIds': self.finding.evidence,
            }:
                raise conflict
        return {**entry.wire(summary=True), 'evidenceId': self.evidence_id, 'findingId': self.finding.identity,
                **({'experimentId': self.experiment['blockId']} if self.experiment else {})}


def _same(entry, kind, attrs):
    return _same_block(entry.document.block(attrs['blockId']), kind, attrs)


def _same_block(block, kind, attrs, dataset_source=None):
    if not block or block.get('type') != kind:
        return False
    prior = block['attrs']
    if dataset_source is None:
        return prior == attrs
    previous = prior.get('source') or {}
    return previous.get('kind') == DATASET_RUN and DatasetRunSource.parse(previous) == dataset_source \
        and {**prior, 'source': attrs['source']} == attrs
