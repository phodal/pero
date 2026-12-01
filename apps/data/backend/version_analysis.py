"""Retained local inspection of one immutable dataset version."""
from dataclasses import dataclass

from datasets import PARSER_VERSION


@dataclass(frozen=True)
class VersionAnalysis:
    datasetId: str
    assetId: str
    sha256: str
    status: str
    rows: int | None
    parserVersion: str = PARSER_VERSION

    @classmethod
    def from_inspection(cls, dataset_id, asset_id, digest, inspection):
        if inspection is None:
            return cls(dataset_id, asset_id, digest, 'unavailable', None)
        return cls(dataset_id, asset_id, digest, 'ready', inspection.report.rowCount)
