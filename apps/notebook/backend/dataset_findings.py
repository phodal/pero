"""Exact Notebook Finding references and append-only decisions for one dataset change."""

from contextlib import closing
from dataclasses import astuple, dataclass
from datetime import datetime, timezone
from hashlib import sha256
import json
import re
from urllib.parse import parse_qsl, urlsplit
from uuid import UUID

from document import DATASET_RUN_SOURCE as KIND, block_id, fields, integer, string
from scientific_block import _source

DIGEST = re.compile(r'[a-f0-9]{64}')


def _digest(value):
    return sha256(json.dumps(value, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


@dataclass(frozen=True)
class DatasetRunSource:
    project: str
    dataset: str
    version: str
    task: str
    run: str
    generation: str
    sha256: str

    @classmethod
    def parse(cls, value):
        return cls.from_validated_wire(_source(value))

    @classmethod
    def from_validated_wire(cls, source):
        if source['app'] != 'control-plane' or source['kind'] != KIND or not DIGEST.fullmatch(source['version']):
            raise ValueError('Expected an exact dataset analysis Run')
        # The owner never follows this URL. Its authority is navigation metadata;
        # only the pinned Run, project, dataset, version and byte digest are identity.
        location = urlsplit(source['locator'])
        run = re.fullmatch(r'/api/client/v1/tasks/([A-Za-z0-9_-]{1,128})/runs/([A-Za-z0-9_-]{1,128})', location.path)
        generation = re.fullmatch(r'generation=([1-9][0-9]{0,18})', location.query)
        fields_in_locator = parse_qsl(location.fragment, strict_parsing=True, max_num_fields=4)
        pins = dict(fields_in_locator)
        if not run or not generation or source['id'] != f'{run[2]}/{generation[1]}' \
                or len(pins) != len(fields_in_locator) or set(pins) != {'project', 'dataset', 'version', 'sha256'} \
                or not all(pins.values()) or pins['sha256'] != source['version']:
            raise ValueError('Invalid dataset analysis Run identity')
        return cls(pins['project'], pins['dataset'], pins['version'], run[1], run[2],
                   generation[1], pins['sha256'])

    def key(self):
        return _digest([KIND, *astuple(self)])


def register(store):
    store.migrate([
        '''CREATE TABLE IF NOT EXISTS notebook_dataset_findings (
            entry_id TEXT NOT NULL, source_key TEXT NOT NULL, finding_id TEXT NOT NULL,
            revision INTEGER NOT NULL, evidence_id TEXT NOT NULL,
            PRIMARY KEY (entry_id, source_key, finding_id, revision))''',
        '''CREATE TABLE IF NOT EXISTS notebook_dataset_impact_reviews (
            entry_id TEXT NOT NULL, source_key TEXT NOT NULL, change_key TEXT NOT NULL,
            finding_id TEXT NOT NULL, revision INTEGER NOT NULL, request_id TEXT NOT NULL,
            actor TEXT NOT NULL, decision TEXT NOT NULL, reason TEXT NOT NULL, created_at TEXT NOT NULL,
            PRIMARY KEY (entry_id, actor, request_id))''',
        '''CREATE INDEX IF NOT EXISTS notebook_dataset_impact_review_scope
            ON notebook_dataset_impact_reviews(entry_id, source_key, change_key, finding_id, revision)''',
        'CREATE TABLE IF NOT EXISTS notebook_dataset_index_version (version INTEGER PRIMARY KEY)',
    ])
    # Upgrade the initial locator-keyed index without editing saved Notebook
    # revisions or replacing idempotency keys in prior review receipts.
    with closing(store._connect()) as connection, connection:
        connection.execute('BEGIN IMMEDIATE')
        if connection.execute('SELECT 1 FROM notebook_dataset_index_version WHERE version=2').fetchone():
            return
        rows = connection.execute('SELECT * FROM notebook_dataset_findings').fetchall()
        keys = {}
        for row in rows:
            entry = store._read(connection, row['entry_id'], row['revision'])
            evidence = entry.document.block(row['evidence_id'])
            source = evidence['attrs']['source']
            old = row['source_key']
            stable = DatasetRunSource.parse(source).key()
            if old not in (stable, _digest(source)):
                raise ValueError('Stored dataset index does not match its original evidence')
            keys[row['entry_id'], old] = stable
        for (entry, old), stable in keys.items():
            if old == stable:
                continue
            for table in ('notebook_dataset_findings', 'notebook_dataset_impact_reviews'):
                connection.execute(f'UPDATE {table} SET source_key=? WHERE entry_id=? AND source_key=?',
                                   (stable, entry, old))
        connection.execute('INSERT INTO notebook_dataset_index_version VALUES (2)')


def index_finding(connection, entry, source, finding_id, evidence_id):
    connection.execute('INSERT INTO notebook_dataset_findings VALUES (?, ?, ?, ?, ?)',
                       (entry.identity, source.key(), finding_id, entry.revision, evidence_id))


def _scope(value):
    fields(value, {'entryId', 'source', 'change'}, {'review'})
    change = string(value['change'], 'change identity', 64, required=True)
    if not DIGEST.fullmatch(change):
        raise ValueError('Invalid change identity')
    return DatasetRunSource.parse(value['source']), change


def _finding(store, connection, identity, row, source):
    entry = store._read(connection, identity, row['revision'])
    finding = entry.document.block(row['finding_id'])
    evidence = entry.document.block(row['evidence_id'])
    if not finding or finding['type'] != 'finding' or not evidence or evidence['type'] != 'evidence' \
            or DatasetRunSource.parse(evidence['attrs'].get('source')) != source \
            or row['evidence_id'] not in finding['attrs']['evidenceIds']:
        raise ValueError('The indexed Finding and evidence no longer match their pinned revision')
    attrs = finding['attrs']
    return {'id': row['finding_id'], 'revision': entry.revision, 'title': entry.document.title,
            'claim': attrs['claim'], 'limitations': attrs['limitations'], 'source': evidence['attrs']['source']}


def inspect(store, identity, payload):
    source, change = _scope(payload)
    key = source.key()

    def read(connection, _current):
        rows = connection.execute('''SELECT finding_id, revision, evidence_id FROM notebook_dataset_findings
            WHERE entry_id=? AND source_key=? ORDER BY revision, finding_id LIMIT 21''', (identity, key)).fetchall()
        items = []
        for row in rows[:20]:
            finding = _finding(store, connection, identity, row, source)
            scope = identity, key, change, finding['id'], finding['revision']
            reviews = connection.execute('''SELECT actor, decision, reason, created_at AS createdAt
                FROM notebook_dataset_impact_reviews
                WHERE entry_id=? AND source_key=? AND change_key=? AND finding_id=? AND revision=?
                ORDER BY rowid DESC LIMIT 11''', scope).fetchall()
            items.append({**finding, 'reviews': [dict(review) for review in reviews[:10]],
                          'reviewsTruncated': len(reviews) > 10})
        return {'entryId': identity, 'findings': items, 'truncated': len(rows) > 20}

    return store.in_entry(identity, read)


def review(store, identity, payload):
    source, change = _scope(payload)
    key = source.key()
    item = fields(payload.get('review'), {'id', 'revision', 'requestId', 'actor', 'decision', 'reason'})
    finding_id = block_id(item['id'])
    revision = integer(item['revision'], 'revision')
    actor = string(item['actor'], 'project client', 128, required=True)
    request = string(item['requestId'], 'request ID', 36, required=True)
    decision = item['decision']
    reason = string(item['reason'], 'review reason', 1000, required=True).strip()
    if not reason or str(UUID(request)) != request or decision not in ('reviewed', 'dismissed'):
        raise ValueError('An explicit review decision and reason are required')

    def write(connection, _entry):
        row = connection.execute('''SELECT finding_id, revision, evidence_id FROM notebook_dataset_findings
            WHERE entry_id=? AND source_key=? AND finding_id=? AND revision=?''',
                                 (identity, key, finding_id, revision)).fetchone()
        if row is None:
            raise ValueError('Finding is not pinned to this change')
        _finding(store, connection, identity, row, source)
        intent = key, change, finding_id, revision, decision, reason
        prior = connection.execute('''SELECT source_key, change_key, finding_id, revision, decision, reason, created_at
            FROM notebook_dataset_impact_reviews WHERE entry_id=? AND actor=? AND request_id=?''',
                                   (identity, actor, request)).fetchone()
        if prior:
            if tuple(prior)[:-1] != intent:
                raise ValueError('This request ID already recorded a different review')
            created = prior['created_at']
        else:
            created = datetime.now(timezone.utc).isoformat()
            connection.execute('INSERT INTO notebook_dataset_impact_reviews VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
                               (identity, *intent[:4], request, actor, decision, reason, created))
        return {'actor': actor, 'decision': decision, 'reason': reason, 'createdAt': created}

    return store.in_entry(identity, write)
