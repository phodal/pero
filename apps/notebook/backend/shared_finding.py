"""Append one researcher-authored claim and its pinned Run file to an existing entry."""
from dataclasses import dataclass
from hashlib import sha256
import json
import re
from uuid import UUID

from document import fields, integer, string
from operations import AddEvidence, AddFinding, apply_operations
from scientific_block import accept_reference
from store import RevisionConflict


@dataclass(frozen=True)
class SharedFinding:
    base_revision: int
    evidence_id: str
    finding: AddFinding
    evidence: dict

    @classmethod
    def parse(cls, data):
        fields(data, {'entryId', 'baseRevision', 'requestId', 'actor', 'claim', 'limitations', 'label', 'source'})
        actor = string(data['actor'], 'project client', 128, required=True)
        request = string(data['requestId'], 'request ID', 36, required=True)
        if str(UUID(request)) != request:
            raise ValueError('Invalid request ID')
        key = sha256(json.dumps([actor, request], separators=(',', ':')).encode()).hexdigest()
        evidence_id = 'evidence-' + key[:32]
        evidence = accept_reference('evidence')({'blockId': evidence_id}, data['label'], data['source'])
        source = evidence['source']
        if source['app'] != 'control-plane' or source['kind'] != 'run-artifact-file' or not re.fullmatch('[a-f0-9]{64}', source['version']):
            raise ValueError('Expected a pinned Run artifact')
        finding = AddFinding('finding-' + key[32:], string(data['claim'], 'claim', required=True),
                             string(data['limitations'], 'limitations'), [evidence_id])
        return cls(integer(data['baseRevision'], 'base revision'), evidence_id, finding, evidence)

    def apply(self, document):
        return apply_operations(document, [AddEvidence(self.evidence), self.finding])

    def save(self, store, entry_id):
        try:
            entry = store.commit(entry_id, self.base_revision, self.apply)
        except RevisionConflict as conflict:
            if conflict.current_revision <= self.base_revision:
                raise
            # The immutable successor of the submitted base records the original outcome,
            # even when the user subsequently edits the Finding in a newer revision.
            entry = store.read(entry_id, self.base_revision + 1)
            evidence = entry.document.block(self.evidence_id)
            finding = entry.document.block(self.finding.identity)
            if not evidence or evidence.get('attrs') != self.evidence or not finding or finding.get('attrs') != {
                'blockId': self.finding.identity, 'claim': self.finding.claim,
                'limitations': self.finding.limitations, 'evidenceIds': self.finding.evidence,
            }:
                raise conflict
        return {**entry.wire(summary=True), 'evidenceId': self.evidence_id, 'findingId': self.finding.identity}
