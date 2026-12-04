"""Pinned Worker method for reporting record counts in resident CSV versions."""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import re
import sys
import uuid


PREFIX = 'PERO_DATA_CSV_RECORDS_V1 '
ACCEPTANCE = '\n\nAcceptance criteria:\nCount records in the exact dataset version and retain the input digest.'
MAX_BYTES = 10 * 1024 * 1024


def inspect_version(workspace, version, expected):
    if not isinstance(version, str) or not version or len(version.encode()) > 128:
        raise ValueError('Invalid dataset version')
    if not isinstance(expected, str) or not re.fullmatch(r'[a-f0-9]{64}', expected):
        raise ValueError('Invalid version digest')
    root = workspace / 'dataset-versions'
    path = (root / (expected + '.csv')).resolve(strict=True)
    if path.parent != root or not path.is_file():
        raise ValueError('Dataset version must be a resident regular file')
    with path.open('rb') as source:
        raw = source.read(MAX_BYTES + 1)
    if len(raw) > MAX_BYTES:
        raise ValueError('Dataset version exceeds the 10 MiB method limit')
    actual = hashlib.sha256(raw).hexdigest()
    if actual != expected:
        raise ValueError('Resident bytes differ from the authorized dataset version')
    rows = csv.reader(io.StringIO(raw.decode('utf-8-sig'), newline=''), strict=True)
    header = next(rows, None)
    if not header:
        raise ValueError('CSV needs a header')
    count = 0
    for row in rows:
        if row:
            if len(row) != len(header):
                raise ValueError('CSV record width differs from the header')
            count += 1
    return {'method': 'csv-records-v1', 'version': version, 'sha256': actual, 'record_count': count}


def send(**message):
    print(json.dumps({'jsonrpc': '2.0', **message}, allow_nan=False), flush=True)


def serve(workspace):
    session, finished = str(uuid.uuid4()), False
    for line in sys.stdin:
        request = json.loads(line)
        method, key, args = request.get('method'), request.get('id'), request.get('params', {})
        try:
            if method == 'initialize':
                send(id=key, result={'protocolVersion': 1, 'agentCapabilities': {},
                                     'agentInfo': {'name': 'csv-records-v1', 'version': '1'}})
            elif method == 'session/new':
                if Path(args['cwd']).resolve() != workspace:
                    raise ValueError('Session workspace differs from the configured data location')
                send(id=key, result={'sessionId': session})
            elif method == 'session/prompt':
                text = ''.join(part.get('text', '') for part in args['prompt'])
                if (finished or args['sessionId'] != session or not text.startswith(PREFIX)
                        or not text.endswith(ACCEPTANCE)):
                    raise ValueError('This process accepts one authorized dataset version')
                finished = True
                payload = json.loads(text[len(PREFIX):-len(ACCEPTANCE)])
                result = inspect_version(workspace, payload['version'], payload['sha256'])
                send(method='session/update', params={'sessionId': session, 'update': {
                    'sessionUpdate': 'agent_message_chunk',
                    'content': {'type': 'text', 'text': 'PERO_DATA_VERSION_RESULT ' + json.dumps(result)}}})
                send(id=key, result={'stopReason': 'end_turn'})
            elif key is not None:
                send(id=key, error={'code': -32601, 'message': 'Method is unavailable'})
        except OSError:
            send(id=key, error={'code': -32603, 'message': 'Resident dataset version is unavailable'})
        except (ValueError, KeyError, TypeError, csv.Error) as error:
            send(id=key, error={'code': -32602, 'message': str(error)})


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--workspace', type=Path, required=True)
    serve(parser.parse_args().workspace.resolve(strict=True))
