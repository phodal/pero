"""Opt-in deterministic ACP adapter for exactly one versioned Metal reference."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import uuid

METHOD_SHA256 = '88fe54642e4c94ddc0a6aae98188664433fc7617ee8492bd427aa23c7d5fb8ad'
PROMPT = ('Run the fixed Pero Metal matrix reference.\n\nAcceptance criteria:\n'
          'Publish the raw result for independent analytic verification.')
METHOD = Path(__file__).resolve().with_name('metal_matmul.py')


def send(**payload):
    print(json.dumps({'jsonrpc': '2.0', **payload}), flush=True)


def execute():
    if sys.version_info[:3] != (3, 12, 11):
        raise ValueError('Expected CPython 3.12.11')
    script = METHOD.read_bytes()
    if hashlib.sha256(script).hexdigest() != METHOD_SHA256:
        raise ValueError('Fixed Metal payload changed')
    with tempfile.TemporaryDirectory(prefix='pero-metal-v1-') as root:
        entry = Path(root) / 'method.py'
        entry.write_bytes(script)
        subprocess.run([sys.executable, '-I', str(entry)], cwd=root,
                       stdout=sys.stderr, timeout=45, check=True)
        with (Path(root) / 'result.json').open('rb') as output:
            raw = output.read(1025)
        if not 0 < len(raw) <= 1024:
            raise ValueError('Metal output was outside its declared size')
        return raw.decode('utf-8')


def serve():
    session = None
    started = False
    for line in sys.stdin:
        request = json.loads(line)
        method, rid, params = request.get('method'), request.get('id'), request.get('params', {})
        if rid is None:
            # Worker owns cancellation via the existing supervised process tree.
            continue
        try:
            if method == 'initialize':
                send(id=rid, result={'protocolVersion': 1, 'agentCapabilities': {},
                    'agentInfo': {'name': 'pero-metal-matmul-v1', 'version': '1'}})
            elif method == 'session/new' and session is None:
                session = str(uuid.uuid4())
                send(id=rid, result={'sessionId': session})
            elif method == 'session/prompt':
                if session is None or started or params.get('sessionId') != session:
                    raise ValueError('Expected one prompt for the active method session')
                blocks = params['prompt']
                if len(blocks) != 1 or blocks[0].get('type') != 'text' or blocks[0].get('text') != PROMPT:
                    raise ValueError('Expected the frozen Metal method prompt')
                started = True
                raw = execute()
                send(method='session/update', params={'sessionId': session, 'update': {
                    'sessionUpdate': 'agent_message_chunk',
                    'content': {'type': 'text', 'text': 'PERO_METAL_MATMUL_V1 ' + raw}}})
                send(id=rid, result={'stopReason': 'end_turn'})
            else:
                send(id=rid, error={'code': -32601, 'message': 'Unsupported method'})
        except (ValueError, OSError, KeyError, subprocess.SubprocessError):
            send(id=rid, error={'code': -32603, 'message': 'Fixed Metal method failed'})


if __name__ == '__main__':
    serve()
