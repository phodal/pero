"""Read-only preflight and an admitted run. History is not handled here."""
import argparse
import json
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

import research_method
from paper_agent.fisher_method import card as fisher_card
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
    version = subprocess.run([args.python, '-c', 'import platform; print(platform.python_version())'],
                             capture_output=True, text=True, check=False)
    python = version.stdout.strip() if version.returncode == 0 else None
    table = 'sha256:' + DATA_SHA256 if args.input == 'table' else args.input
    report = preflight_table(table, python, args.action)
    if not report['execute']:
        return emit(report, 2)
    return emit({'execute': False, 'ready': False, 'gaps': [{'code': 'missing_file', 'name': 'paper.pdf'}]}, 2)


def catalog():
    return emit({'methods': [research_method.card(), fisher_card()]})


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    check = commands.add_parser('preflight')
    execute = commands.add_parser('run')
    commands.add_parser('catalog')
    for item in (check, execute):
        item.add_argument('--method', required=True)
        item.add_argument('--action', default='new_input')
        item.add_argument('--input', default='')
        item.add_argument('--python', default=sys.executable)
    args = parser.parse_args(argv)
    if args.command == 'catalog':
        return catalog()
    if args.command == 'preflight':
        return preflight(args)
    return run(args)


if __name__ == '__main__':
    raise SystemExit(main())
