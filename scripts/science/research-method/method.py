"""Shared method card and research-package checks.

A method card describes one frozen method. A research package is one immutable
attempt. Solvers and domain checkers stay with their owners; this module only
decides whether a card, a preflight or a package may be treated as ready or PASS.
The same file is copied into an exported package as verify.py.
"""
from decimal import Decimal, InvalidOperation
import hashlib
import json
from pathlib import Path
import sys

SCHEMA_METHOD = 'pero.scientific-method.v1'
SCHEMA_PACKAGE = 'pero.research-package.v1'
ACTIONS = ('verify', 'reanalyse', 'rerun', 'new_input')
PACKAGE_COMMANDS = ('verify', 'reanalyse', 'rerun')
ROLES = ('included', 'reference', 'reference_only')
ENTRYPOINTS = ('verify', 'reanalyse', 'rerun')
MAX_FILE_BYTES = 16 * 1024 * 1024


class Reject(ValueError):
    pass


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False).encode()


def sha256(data):
    if isinstance(data, str):
        data = data.encode()
    return 'sha256:' + hashlib.sha256(data).hexdigest()


def _without(document, key):
    clone = dict(document)
    clone.pop(key, None)
    return clone


def _require(condition, reason):
    if not condition:
        raise Reject(reason)


def _text(value, reason):
    _require(isinstance(value, str) and value.strip() and len(value) <= 500 and '\x00' not in value, reason)
    return value


def _private(value):
    if not isinstance(value, str):
        return False
    if value.startswith('/') or '\\' in value or '-----BEGIN ' in value:
        return True
    markers = ('/Users/', '/home/', '/private/', '/srv/', '/tmp/', '/var/')
    return any(marker in value for marker in markers)


def _walk(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for key, item in value.items():
            yield key
            yield from _walk(item)
    elif isinstance(value, list):
        for item in value:
            yield from _walk(item)


def _no_private(value, reason):
    _require(not any(_private(item) for item in _walk(value)), reason)


def _rel_path(path):
    _text(path, 'path')
    parts = path.split('/')
    _require(parts and '..' not in parts and '.' not in parts and '' not in parts, 'path')
    name = parts[-1].lower()
    _require(name not in {'.env', 'id_rsa', 'credentials.json', 'credentials'} and not name.endswith('.pem'), 'path')
    return path


def _digest_field(value):
    _require(isinstance(value, str) and len(value) == 71 and value.startswith('sha256:'), 'digest')
    hex_part = value[7:]
    _require(len(hex_part) == 64 and all(c in '0123456789abcdef' for c in hex_part), 'digest')


def _script(argv):
    for token in argv:
        if token in ('-I', '-S', '--bundle'):
            continue
        if token.startswith('-'):
            raise Reject('argv')
        return _rel_path(token)
    raise Reject('argv')


def seal_method(card):
    """Return the card with its digest. The caller does not choose the digest."""
    card = json.loads(canonical(card))
    card.pop('digest', None)
    _require(card.get('schema') == SCHEMA_METHOD, 'schema')
    _text(card.get('id'), 'id')
    _text(card.get('version'), 'version')
    _text(card.get('name'), 'name')
    applicability = card.get('applicability')
    _require(isinstance(applicability, list) and 0 < len(applicability) <= 12, 'applicability')
    for item in applicability:
        _text(item, 'applicability')
    inputs = card.get('inputs')
    _require(isinstance(inputs, list) and 0 < len(inputs) <= 16, 'inputs')
    names = []
    for item in inputs:
        _require(isinstance(item, dict), 'input')
        names.append(_text(item.get('name'), 'input'))
        _text(item.get('unit'), 'unit')
        kind = item.get('kind')
        if kind == 'enum':
            values = item.get('values')
            _require(isinstance(values, list) and values and all(isinstance(v, str) and v for v in values), 'input')
        elif kind == 'sha256':
            _digest_field(item.get('sha256'))
        elif kind == 'number':
            _require('minimum' in item and 'maximum' in item, 'input')
            _require(isinstance(item['minimum'], (int, float)) and isinstance(item['maximum'], (int, float)), 'input')
            _require(item['minimum'] <= item['maximum'], 'input')
        else:
            raise Reject('input')
    _require(len(names) == len(set(names)), 'input')
    environment = card.get('environment')
    _require(isinstance(environment, dict), 'environment')
    _text(str(environment.get('python')), 'environment')
    _require(isinstance(environment.get('required'), bool), 'environment')
    for key in ('lock_digest', 'image_digest'):
        if environment.get(key) is not None:
            _digest_field(environment[key])
    if card.get('code_commit') is not None:
        commit = card['code_commit']
        _require(isinstance(commit, str) and len(commit) in (40, 64) and all(c in '0123456789abcdef' for c in commit), 'commit')
    entrypoints = card.get('entrypoints')
    _require(isinstance(entrypoints, dict) and set(entrypoints) == set(ENTRYPOINTS), 'entrypoint')
    for name, entry in entrypoints.items():
        _require(isinstance(entry, dict) and isinstance(entry.get('supported'), bool), 'entrypoint')
        _text(entry.get('owner'), 'entrypoint')
        argv = entry.get('argv')
        _require(isinstance(argv, list) and len(argv) <= 8, 'argv')
        if entry['supported']:
            _require(argv, 'argv')
            for token in argv:
                if token in ('-I', '-S', '--bundle'):
                    continue
                _require(not str(token).startswith('-'), 'argv')
                _rel_path(token)
            _script(argv)
            _digest_field(entry.get('digest'))
        else:
            _require(argv == [] and entry.get('digest') is None, 'entrypoint')
    _require(entrypoints['verify']['supported'], 'entrypoint')
    outputs = card.get('outputs')
    _require(isinstance(outputs, list) and outputs, 'output')
    for item in outputs:
        _text(item.get('name'), 'output')
        _text(item.get('unit'), 'unit')
        _text(item.get('rule'), 'output')
    checker = card.get('checker')
    _require(isinstance(checker, dict), 'checker')
    _text(checker.get('id'), 'checker')
    _text(checker.get('version'), 'checker')
    _digest_field(checker.get('digest'))
    _text(checker.get('threshold'), 'checker')
    _rel_path(checker.get('path'))
    resources = card.get('resources')
    _require(isinstance(resources, dict), 'resources')
    _text(resources.get('budget'), 'budget')
    _text(card.get('license'), 'license')
    _require(isinstance(card.get('domain'), dict), 'domain')
    _no_private(card, 'private_path')
    card['digest'] = sha256(canonical(card))
    return card


def _sealed_method(method):
    clone = dict(method)
    digest = clone.pop('digest', None)
    sealed = seal_method(clone)
    _require(sealed['digest'] == digest == method.get('digest'), 'method_digest')
    return sealed


def _python_matches(expected, actual):
    expected, actual = str(expected), str(actual)
    if expected.count('.') >= 2:
        return actual == expected or actual.startswith(expected + ' ')
    return actual == expected or actual.startswith(expected + '.')


def _input_gap(spec, value):
    if spec['kind'] == 'enum':
        return None if value in spec['values'] else 'input_rejected'
    if spec['kind'] == 'sha256':
        return None if value == spec['sha256'] else 'input_rejected'
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return 'input_rejected'
    if value < spec['minimum'] or value > spec['maximum']:
        return 'input_rejected'
    return None


def preflight(method, proposal, observation):
    """Gaps block execution. This function does not run a solver or a checker."""
    method = _sealed_method(method)
    _require(isinstance(proposal, dict) and isinstance(observation, dict), 'proposal')
    action = proposal.get('action')
    gaps = []
    if action not in ('reanalyse', 'rerun', 'new_input'):
        gaps.append({'code': 'unsupported_action', 'name': str(action)})
    elif action in ('reanalyse', 'rerun') and not method['entrypoints'][action]['supported']:
        gaps.append({'code': 'unsupported_action', 'name': action})
    supplied = proposal.get('inputs')
    if not isinstance(supplied, dict):
        gaps.append({'code': 'input_missing', 'name': '*'})
        supplied = {}
    for spec in method['inputs']:
        if spec['name'] not in supplied:
            gaps.append({'code': 'input_missing', 'name': spec['name']})
            continue
        code = _input_gap(spec, supplied[spec['name']])
        if code:
            gaps.append({'code': code, 'name': spec['name']})
    environment = method['environment']
    python = observation.get('python')
    if environment['required'] and not python:
        gaps.append({'code': 'environment_missing', 'name': 'python'})
    elif environment['required'] and not _python_matches(environment['python'], python):
        gaps.append({'code': 'environment_mismatch', 'name': 'python'})
    for key in ('lock_digest', 'image_digest'):
        expected = environment.get(key)
        if expected is None:
            continue
        if observation.get(key) != expected:
            gaps.append({'code': 'environment_mismatch' if observation.get(key) else 'environment_missing', 'name': key})
    return {'ready': not gaps, 'gaps': gaps, 'action': action if isinstance(action, str) else '',
            'method_id': method['id'], 'method_version': method['version'], 'method_digest': method['digest']}


def admit(method, proposal, observation):
    """The only execution gate. A caller runs an owner after execute is true."""
    report = preflight(method, proposal, observation)
    report['execute'] = report['ready']
    return report


def _line_hashes(data):
    return [sha256(line) for line in data.splitlines() if line.strip()]


def _json_identity(value):
    """Tag JSON types and normalize numbers exactly, without Decimal context rounding."""
    if isinstance(value, Decimal):
        if not value.is_finite():
            raise ValueError('non-finite JSON number')
        if not value:
            return ['number', 0, 0, '0']
        sign, digits, exponent = value.as_tuple()
        end = len(digits)
        while digits[end - 1] == 0:
            end -= 1
        return ['number', sign, exponent + len(digits) - end,
                ''.join(map(str, digits[:end]))]
    if isinstance(value, list):
        return ['array', [_json_identity(item) for item in value]]
    if isinstance(value, dict):
        return ['object', {key: _json_identity(item) for key, item in value.items()}]
    return ['literal', value]


def _content_hashes(data):
    """Bytes, lines, and JSON values. Key order and whitespace do not make a new result."""
    found = set(_line_hashes(data))
    found.add(sha256(data))
    pieces = [line.strip() for line in data.splitlines() if line.strip()]
    whole = data.strip()
    if isinstance(whole, bytes):
        whole = whole.decode('utf-8', 'replace')
    decoded = []
    for piece in pieces:
        decoded.append(piece.decode('utf-8', 'replace') if isinstance(piece, bytes) else piece)
    if whole and whole not in decoded:
        decoded.append(whole)
    for piece in decoded:
        try:
            value = json.loads(piece, parse_int=Decimal, parse_float=Decimal, parse_constant=Decimal)
            if isinstance(value, (dict, list)):
                found.add('json:' + sha256(canonical(_json_identity(value))))
        except (ValueError, InvalidOperation, RecursionError):
            # Preserve byte/line matching for malformed or unsupported JSON.
            continue
    return found


def seal_package(method, package):
    method = _sealed_method(method)
    package = json.loads(canonical(package))
    package.pop('digest', None)
    _require(package.get('schema') == SCHEMA_PACKAGE, 'schema')
    _require(package.get('method_id') == method['id'], 'method')
    _require(package.get('method_version') == method['version'], 'method')
    _require(package.get('method_digest') == method['digest'], 'method_digest')
    action = package.get('action')
    _require(action in ('reanalyse', 'rerun', 'new_input'), 'action')
    fresh = package.get('fresh_execution')
    _require(isinstance(fresh, bool), 'action')
    _require(fresh is (action != 'reanalyse'), 'action')
    if action == 'reanalyse':
        _require(method['entrypoints']['reanalyse']['supported'], 'entrypoint')
        _require(package.get('limitations'), 'limitation')
    if action == 'rerun':
        _require(method['entrypoints']['rerun']['supported'], 'entrypoint')
    for item in package.get('limitations') or []:
        _text(item, 'limitation')
    _require(isinstance(package.get('missing'), list), 'missing')
    for item in package['missing']:
        _text(item, 'missing')
    _text(package.get('license'), 'license')
    _require(package['license'] == method['license'], 'license')
    _require(package.get('export_authorization') in ('granted', 'denied', 'unknown'), 'authorization')
    _text(package.get('finding_revision'), 'finding')
    attempt = package.get('attempt')
    _require(isinstance(attempt, dict), 'attempt')
    _text(attempt.get('id'), 'attempt')
    _require(isinstance(package.get('parameters'), dict) and isinstance(package.get('seeds'), list), 'parameters')
    _require(isinstance(package.get('prior_output_sha256'), list), 'prior')
    for item in package['prior_output_sha256']:
        _digest_field(item)
    inputs = package.get('inputs')
    _require(isinstance(inputs, list) and inputs, 'input')
    for item in inputs:
        _text(item.get('name'), 'input')
        _text(item.get('unit'), 'unit')
        _digest_field(item.get('sha256'))
    known_units = {item['name']: item['unit'] for item in method['outputs']}
    outputs = package.get('outputs')
    _require(isinstance(outputs, list) and outputs, 'output')
    for item in outputs:
        _text(item.get('name'), 'output')
        _require(item.get('unit') == known_units.get(item['name']), 'unit')
        _rel_path(item.get('path'))
        _digest_field(item.get('sha256'))
        _require(item.get('fresh') is fresh, 'output')
    check = package.get('check')
    _require(isinstance(check, dict), 'check')
    _require(check.get('checker_id') == method['checker']['id'], 'checker')
    _require(check.get('checker_version') == method['checker']['version'], 'checker')
    _require(check.get('checker_digest') == method['checker']['digest'], 'checker')
    _require(check.get('status') in ('pass', 'fail', 'not_run'), 'check')
    _digest_field(check.get('receipt_sha256'))
    _require(package.get('entrypoints') == method['entrypoints'], 'entrypoint')
    files = package.get('files')
    _require(isinstance(files, list) and files, 'file')
    seen = set()
    by_path = {}
    for item in files:
        path = _rel_path(item.get('path'))
        _require(path not in seen and item.get('role') in ROLES, 'file')
        seen.add(path)
        _digest_field(item.get('sha256'))
        by_path[path] = item
    _require(method['checker']['path'] in by_path, 'checker')
    _require(by_path[method['checker']['path']]['sha256'] == method['checker']['digest'], 'checker')
    _require(by_path[method['checker']['path']]['role'] == 'included', 'checker')
    for name, entry in method['entrypoints'].items():
        if not entry['supported']:
            continue
        script = _script(entry['argv'])
        _require(script in by_path and by_path[script]['sha256'] == entry['digest'], 'entrypoint')
    for item in outputs:
        _require(item['path'] in by_path and by_path[item['path']]['sha256'] == item['sha256'], 'output')
        _require(by_path[item['path']]['role'] == 'included', 'output')
    if fresh:
        _require(package['prior_output_sha256'] or any(item['role'] == 'reference' for item in files), 'prior')
    _no_private(package, 'private_path')
    package['digest'] = sha256(canonical(package))
    return package


def build_package(root, method, package, blobs):
    """Write a package directory. blobs maps a relative path to (role, bytes or None)."""
    root = Path(root)
    _require(not root.exists(), 'destination_exists')
    files = []
    written = {}
    for path in sorted(blobs):
        role, data = blobs[path]
        _rel_path(path)
        _require(role in ROLES, 'file')
        if role == 'reference_only':
            _digest_field(data)
            files.append({'path': path, 'role': role, 'sha256': data})
            continue
        _require(isinstance(data, bytes) and 0 < len(data) <= MAX_FILE_BYTES, 'file')
        files.append({'path': path, 'role': role, 'sha256': sha256(data)})
        written[path] = data
    verifier = Path(__file__).read_bytes()
    verify_digest = sha256(verifier)
    _require(method['entrypoints']['verify']['digest'] == verify_digest, 'entrypoint')
    files.append({'path': 'verify.py', 'role': 'included', 'sha256': verify_digest})
    files.append({'path': 'method.json', 'role': 'included', 'sha256': sha256(canonical(method))})
    body = dict(package)
    body['files'] = files
    # package.json's own hash cannot include itself; it is not in the file list.
    sealed = seal_package(method, body)
    root.mkdir()
    (root / 'method.json').write_bytes(canonical(method))
    (root / 'package.json').write_bytes(canonical(sealed))
    (root / 'verify.py').write_bytes(verifier)
    for path, data in written.items():
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        _require(root.resolve() in target.resolve().parents, 'path')
        target.write_bytes(data)
    return sealed


def _read_exact(root, path):
    target = root / path
    if target.is_symlink() or not target.is_file():
        raise Reject('missing_file')
    data = target.read_bytes()
    if len(data) > MAX_FILE_BYTES:
        raise Reject('missing_file')
    return data


def _integrity(root):
    reasons = []
    root = Path(root)
    try:
        method = json.loads((root / 'method.json').read_bytes())
        package = json.loads((root / 'package.json').read_bytes())
        method = _sealed_method(method)
        expected = seal_package(method, _without(package, 'digest'))
        if expected['digest'] != package.get('digest'):
            reasons.append('package_digest')
    except Reject as error:
        return {'integrity': 'FAIL', 'reasons': [str(error)], 'method': None, 'package': None, 'export': 'FAIL'}
    except (OSError, json.JSONDecodeError, TypeError, KeyError, UnicodeError):
        return {'integrity': 'FAIL', 'reasons': ['package_unreadable'], 'method': None, 'package': None, 'export': 'FAIL'}
    if any(_private(item) for item in _walk(method)) or any(_private(item) for item in _walk(package)):
        reasons.append('private_path')
    fresh_hashes = []
    for item in package['files']:
        path = root / item['path']
        if item['role'] == 'reference_only':
            if path.exists():
                reasons.append('restricted_included')
            continue
        try:
            data = _read_exact(root, item['path'])
        except Reject:
            reasons.append('missing_file')
            continue
        if sha256(data) != item['sha256']:
            reasons.append('file_digest')
        if item['path'] in ('verify.py', 'method.json', 'package.json'):
            continue
        if b'-----BEGIN ' in data:
            reasons.append('secret')
        if item['role'] == 'reference':
            fresh_hashes.extend(_content_hashes(data))
    prior = set(package['prior_output_sha256']) | set(fresh_hashes)
    for item in package['outputs']:
        if not item['fresh']:
            continue
        try:
            data = _read_exact(root, item['path'])
        except Reject:
            reasons.append('missing_file')
            continue
        if _content_hashes(data) & prior:
            reasons.append('reused_output')
    export_reasons = []
    if package['license'] == 'unknown':
        export_reasons.append('license_unknown')
    if package['export_authorization'] != 'granted':
        export_reasons.append('unauthorized_export')
    if 'restricted_included' in reasons:
        export_reasons.append('unauthorized_export')
    integrity = 'FAIL' if reasons else 'PASS'
    export = 'FAIL' if export_reasons or integrity == 'FAIL' else 'PASS'
    return {'integrity': integrity, 'export': export, 'reasons': reasons + export_reasons,
            'method': method, 'package': package}


def _prior_hashes(root, package):
    priors = set(package['prior_output_sha256'])
    root = Path(root)
    for item in package['files']:
        if item['role'] != 'reference':
            continue
        try:
            data = _read_exact(root, item['path'])
        except Reject:
            continue
        priors.update(_content_hashes(data))
    return priors


def _rerun_argv(method, package, entry):
    argv = list(entry['argv'])
    if len(argv) != 1:
        return argv
    experiment = package.get('parameters', {}).get('experiment')
    _text(experiment, 'input')
    _rel_path(experiment)
    allowed = {value for item in method['inputs'] if item.get('kind') == 'enum' for value in item.get('values') or []}
    recorded = {item.get('value') for item in package['inputs']}
    _require(experiment in allowed and experiment in recorded, 'input')
    return [argv[0], experiment, 'rerun-output.jsonl']


def _rerun_product(root, argv):
    path = argv[-1]
    try:
        _rel_path(path)
        data = _read_exact(Path(root), path)
    except (Reject, OSError):
        return None
    if not data.strip():
        return None
    return _content_hashes(data)


def _run_owner(root, argv):
    import subprocess
    completed = subprocess.run([sys.executable, *argv], cwd=root, capture_output=True, text=True, check=False)
    return completed.returncode, (completed.stdout or '') + (completed.stderr or '')


def verify_directory(root, command='verify'):
    """Envelope check, then a declared owner command. Never turns a gap into PASS."""
    if command not in PACKAGE_COMMANDS:
        return {'verdict': 'FAIL', 'integrity': 'FAIL', 'scientific': 'NOT_RUN', 'export': 'FAIL',
                'license': 'unknown', 'reasons': ['unsupported_action'], 'owner_output': ''}
    report = _integrity(root)
    package = report.get('package')
    license_name = package['license'] if package else 'unknown'
    if report['integrity'] != 'PASS':
        return {'verdict': 'FAIL', 'integrity': 'FAIL', 'scientific': 'NOT_RUN', 'export': 'FAIL',
                'license': license_name, 'reasons': report['reasons'], 'owner_output': ''}
    scientific = 'NOT_RUN'
    output = ''
    reasons = list(report['reasons'])
    if command != 'verify':
        entry = package['entrypoints'][command]
        if not entry['supported']:
            reasons.append('unsupported_action')
            scientific = 'FAIL'
        else:
            try:
                argv = _rerun_argv(report['method'], package, entry) if command == 'rerun' else entry['argv']
                code, output = _run_owner(root, argv)
            except Reject as error:
                scientific = 'FAIL'
                reasons.append(str(error))
            else:
                scientific = 'PASS' if code == 0 else 'FAIL'
                if command == 'rerun':
                    produced = _rerun_product(root, argv)
                    if produced is None:
                        scientific = 'FAIL'
                        reasons.append('owner_failed')
                    elif produced & _prior_hashes(root, package):
                        scientific = 'FAIL'
                        reasons.append('reused_output')
                    elif scientific == 'FAIL':
                        reasons.append('owner_failed')
                elif scientific == 'FAIL':
                    reasons.append('owner_failed')
    if command == 'verify':
        verdict = 'PASS' if report['integrity'] == 'PASS' and report['export'] == 'PASS' and not reasons else 'FAIL'
    else:
        verdict = 'PASS' if report['integrity'] == 'PASS' and report['export'] == 'PASS' and scientific == 'PASS' and not any(
            reason in reasons for reason in ('reused_output', 'owner_failed', 'unsupported_action')) else 'FAIL'
    return {'verdict': verdict, 'integrity': report['integrity'], 'scientific': scientific,
            'export': report['export'], 'license': license_name, 'reasons': reasons,
            'owner_output': output[-4000:]}


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    command = argv[0] if argv else 'verify'
    root = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parent
    report = verify_directory(root, command)
    json.dump({key: value for key, value in report.items() if key != 'owner_output'}, sys.stdout, indent=2)
    sys.stdout.write('\n')
    if report['owner_output']:
        sys.stdout.write(report['owner_output'])
        if not report['owner_output'].endswith('\n'):
            sys.stdout.write('\n')
    return 0 if report['verdict'] == 'PASS' else 2


if __name__ == '__main__':
    raise SystemExit(main())
