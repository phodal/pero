"""Read-only preflight, package preview, and an admitted run. History is not handled here."""
import argparse
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / 'scripts/science/pybamm-sweep'))
sys.path.insert(0, str(REPO / 'apps/paper-agent/backend'))
sys.path.insert(0, str(Path(__file__).parent))

import method
import research_method
from paper_agent.fisher_method import card as fisher_card
from paper_agent.fisher_method import describe as fisher_describe
from paper_agent.fisher_method import export_package
from paper_agent.fisher_method import preflight_table
from paper_agent.fisher_result import DATA_SHA256

PYBAMM = 'pybamm-dfn-chen2020-v1'


def emit(value, code=0):
    json.dump(value, sys.stdout)
    sys.stdout.write('\n')
    return code


def preflight(args):
    if args.method == PYBAMM:
        observed = research_method.observe(args.python) if args.python else {
            'python': None, 'lock_digest': None, 'image_digest': None}
        report = research_method.preflight_input(args.input, observed, args.action)
    elif args.method == fisher_card()['id']:
        version = args.python and subprocess.run(
            [args.python, '-c', 'import platform; print(platform.python_version())'],
            capture_output=True, text=True, check=False)
        python = version.stdout.strip() if version and version.returncode == 0 else platform.python_version()
        table = 'sha256:' + DATA_SHA256 if args.input == 'table' else args.input
        report = preflight_table(table, python, args.action)
    else:
        return emit({'ready': False, 'execute': False, 'gaps': [{'code': 'input_rejected', 'name': 'method'}]}, 2)
    report['execute'] = False
    return emit(report, 0 if report['ready'] else 2)


def fresh_result():
    """A path run.py can create exclusively. The file must not exist yet."""
    directory = Path(tempfile.mkdtemp(prefix='pero-method-'))
    return directory, directory / 'results.jsonl'


def run(args):
    if args.method == PYBAMM:
        observed = research_method.observe(args.python)
        report = research_method.preflight_input(args.input, observed, args.action)
        if not report['execute']:
            return emit(report, 2)
        directory, output = fresh_result()
        try:
            completed = subprocess.run(
                [args.python, str(REPO / 'scripts/science/pybamm-sweep/run.py'), args.input, str(output)],
                capture_output=True, text=True, check=False)
            if completed.returncode != 0:
                return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'owner_failed', 'name': 'run.py'}]}, 2)
            from research_reanalyse import report as check_report
            checked = check_report(REPO / 'scripts/science/pybamm-sweep/reference.jsonl', output)
            rows = checked['rows']
            if len(rows) != 1 or rows[0]['experiment'] != args.input or not rows[0]['consistent']:
                return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'owner_failed', 'name': 'check.py'}]}, 2)
            termination = 'checked'
            try:
                termination = json.loads(completed.stdout.strip().splitlines()[-1])['termination']
            except (json.JSONDecodeError, IndexError, KeyError):
                pass
            return emit({'execute': True, 'experiment': rows[0]['experiment'], 'termination': termination,
                         'voltage_end_v': rows[0]['voltage_end_v'], 'unit': 'V'})
        finally:
            shutil.rmtree(directory, ignore_errors=True)
    if args.method != fisher_card()['id']:
        return emit({'ready': False, 'execute': False, 'gaps': [{'code': 'input_rejected', 'name': 'method'}]}, 2)
    version = subprocess.run([args.python, '-c', 'import platform; print(platform.python_version())'],
                             capture_output=True, text=True, check=False)
    python = version.stdout.strip() if version.returncode == 0 else None
    table = 'sha256:' + DATA_SHA256 if args.input == 'table' else args.input
    report = preflight_table(table, python, args.action)
    if not report['execute']:
        return emit(report, 2)
    return reanalyse_fisher(args)


def fisher_attempt():
    raw = os.environ.get('PERO_FISHER_ATTEMPT', '').strip()
    if not raw:
        return None
    path = Path(raw)
    if path.is_symlink() or not path.is_dir():
        return None
    return path


def quoted(text, key):
    marker = f'"{key}":'
    for line in text.splitlines():
        if marker not in line:
            continue
        piece = line.split(marker, 1)[1].strip().rstrip(',')
        try:
            return json.loads(piece)
        except json.JSONDecodeError:
            continue
    return None


def reanalyse_fisher(args):
    """Export the saved attempt and run its checker. No attempt means the PDF is missing."""
    attempt = fisher_attempt()
    if attempt is None:
        return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'missing_file', 'name': 'paper.pdf'}]}, 2)
    pdf = attempt / 'paper.pdf'
    include_pdf = pdf.is_file() and not pdf.is_symlink()
    directory = Path(tempfile.mkdtemp(prefix='pero-fisher-'))
    try:
        package = directory / 'package'
        try:
            export_package(package, attempt, include_pdf)
        except method.Reject as error:
            return emit({'execute': False, 'ready': False, 'gaps': [{'code': str(error), 'name': getattr(error, 'artifact', 'package export')}]}, 2)
        completed = subprocess.run(
            [args.python, '-I', '-S', 'verify.py', 'reanalyse'],
            cwd=package, capture_output=True, text=True, check=False)
        try:
            value, _ = json.JSONDecoder().raw_decode(completed.stdout)
        except json.JSONDecodeError:
            return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'owner_failed', 'name': 'fisher_verify'}]}, 2)
        actual = quoted(completed.stdout, 'actual')
        if value.get('scientific') != 'PASS' or isinstance(actual, bool) or not isinstance(actual, (int, float)):
            return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'owner_failed', 'name': 'fisher_verify'}]}, 2)
        return emit({
            'execute': True, 'experiment': 'table', 'actual': actual, 'unit': 'cm^2',
            'result_verdict': quoted(completed.stdout, 'result_verdict'),
            'paper_verdict': quoted(completed.stdout, 'paper_verdict'),
            'export': value.get('export'), 'license': value.get('license'),
        })
    finally:
        shutil.rmtree(directory, ignore_errors=True)


def preview_document(files, missing):
    return {
        'license': 'unknown', 'export': 'FAIL',
        'reasons': ['license_unknown', 'unauthorized_export'],
        'files': files,
        'reference': [item['path'] for item in files if item['role'] == 'reference'],
        'reference_only': [item['path'] for item in files if item['role'] == 'reference_only'],
        'missing': missing,
        'included': sum(item['role'] == 'included' for item in files),
        'execute': False,
    }


def preview(args):
    if args.method == PYBAMM:
        return emit(preview_document(research_method.describe(), []))
    if args.method == fisher_card()['id']:
        attempt = fisher_attempt()
        pdf = attempt / 'paper.pdf' if attempt is not None else None
        include_pdf = pdf is not None and pdf.is_file() and not pdf.is_symlink()
        files, missing = fisher_describe(include_pdf)
        return emit(preview_document(files, missing))
    return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'input_rejected', 'name': 'method'}]}, 2)


def catalog():
    return emit({'methods': [research_method.card(), fisher_card()]})


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    check = commands.add_parser('preflight')
    execute = commands.add_parser('run')
    shown = commands.add_parser('preview')
    commands.add_parser('catalog')
    shown.add_argument('--method', required=True)
    for item in (check, execute):
        item.add_argument('--method', required=True)
        item.add_argument('--action', default='new_input')
        item.add_argument('--input', default='')
        item.add_argument('--python', default=sys.executable)
    args = parser.parse_args(argv)
    if args.command == 'catalog':
        return catalog()
    if args.command == 'preview':
        return preview(args)
    if args.command == 'preflight':
        return preflight(args)
    return run(args)


if __name__ == '__main__':
    raise SystemExit(main())
