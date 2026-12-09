"""Run the two real methods and check their packages outside the repository.

This does not call a model. PyBaMM rerun uses the locked interpreter when given.
Fisher reanalyse uses the existing standard-library checker.
"""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / 'scripts/science/pybamm-sweep'))
sys.path.insert(0, str(REPO / 'apps/paper-agent/backend'))
sys.path.insert(0, str(REPO / 'scripts/science/research-method'))

import method as shared
import research_method
from paper_agent.fisher_method import export_package as export_fisher


def run(argv, cwd):
    completed = subprocess.run(argv, cwd=cwd, capture_output=True, text=True, check=False)
    return {'argv': [Path(item).name if str(item).startswith('/') else item for item in argv],
            'code': completed.returncode, 'stdout': completed.stdout, 'stderr': completed.stderr[-500:]}


def load_report(completed):
    value, _ = json.JSONDecoder().raw_decode(completed['stdout'])
    return value


def require(condition, reason):
    if not condition:
        raise SystemExit(reason)


def pybamm(args, output):
    results = output / 'results.jsonl'
    results.write_bytes(Path(args.c05).read_bytes() + Path(args.c10).read_bytes())
    package = output / 'pybamm-package'
    research_method.export_package(package, results, args.reference, ['c05-t298', 'c10-t298'], 'c10-t298')
    clean = output / 'pybamm-clean'
    shutil.copytree(package, clean)
    envelope = run([args.python, '-I', '-S', 'verify.py'], clean)
    reanalyse = run([args.python, '-I', '-S', 'verify.py', 'reanalyse'], clean)
    rerun = run([args.pybamm_python, '-I', '-S', 'verify.py', 'rerun'], clean)
    missing_root = output / 'pybamm-no-env'
    shutil.copytree(package, missing_root)
    missing = run([args.python, '-I', '-S', 'verify.py', 'rerun'], missing_root)
    fresh = (clean / 'rerun-output.jsonl').read_bytes()
    reference_lines = (clean / 'reference.jsonl').read_bytes().splitlines()
    envelope_json = load_report(envelope)
    reanalyse_json = load_report(reanalyse)
    rerun_json = load_report(rerun)
    missing_json = load_report(missing)
    require(envelope_json['integrity'] == 'PASS', envelope)
    require(envelope_json['verdict'] != 'PASS' and 'license_unknown' in envelope_json['reasons'], envelope)
    require(reanalyse_json['scientific'] == 'PASS', reanalyse)
    require(reanalyse_json['verdict'] != 'PASS', reanalyse)
    require(rerun_json['scientific'] == 'PASS', rerun)
    require(fresh not in [line + b'\n' for line in reference_lines], 'rerun copied a reference line')
    require(missing_json['verdict'] != 'PASS' and missing_json['scientific'] == 'FAIL', missing)
    require('owner_failed' in missing_json['reasons'] and 'reused_output' not in missing_json['reasons'], missing_json)
    comparison = json.loads((clean / 'comparison.json').read_text())
    require(comparison['consistent'] is True, comparison)
    require(comparison['fresh_matches_reference_bytes'] is False, comparison)
    rows = {row['experiment']: row for row in comparison['rows']}
    require(rows['c05-t298']['current_a'] == 2.5 and rows['c10-t298']['current_a'] == 5.0, rows)
    require(rows['c05-t298']['voltage_end_v'] != rows['c10-t298']['voltage_end_v'], rows)
    return {'envelope': envelope_json, 'reanalyse': reanalyse_json, 'rerun': rerun_json,
            'missing_environment': missing_json, 'currents_a': [2.5, 5.0],
            'voltage_end_v': [rows['c05-t298']['voltage_end_v'], rows['c10-t298']['voltage_end_v']],
            'fresh_sha256': shared.sha256(fresh), 'commands': {
                'verify': envelope['argv'], 'reanalyse': reanalyse['argv'],
                'rerun': rerun['argv'], 'rerun_without_environment': missing['argv']}}


def fisher(args, output):
    with_pdf = output / 'fisher-package'
    without = output / 'fisher-without-pdf'
    export_fisher(with_pdf, args.fisher_attempt, include_pdf=True)
    export_fisher(without, args.fisher_attempt, include_pdf=False)
    clean = output / 'fisher-clean'
    shutil.copytree(with_pdf, clean)
    reanalyse = run([args.python, '-I', '-S', 'verify.py', 'reanalyse'], clean)
    denied = run([args.python, '-I', '-S', 'verify.py', 'reanalyse'], without)
    rerun = run([args.python, '-I', '-S', 'verify.py', 'rerun'], clean)
    reanalyse_json = load_report(reanalyse)
    denied_json = load_report(denied)
    rerun_json = load_report(rerun)
    require(reanalyse_json['scientific'] == 'PASS', reanalyse)
    require(reanalyse_json['verdict'] != 'PASS' and 'license_unknown' in reanalyse_json['reasons'], reanalyse)
    require(denied_json['verdict'] != 'PASS' and denied_json['scientific'] != 'PASS', denied)
    require(rerun_json['verdict'] != 'PASS' and 'unsupported_action' in rerun_json['reasons'], rerun)
    return {'reanalyse': reanalyse_json, 'missing_pdf': denied_json, 'rerun': rerun_json,
            'owner_output': reanalyse['stdout'][-800:]}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--python', required=True)
    parser.add_argument('--pybamm-python', required=True)
    parser.add_argument('--c05', type=Path, required=True)
    parser.add_argument('--c10', type=Path, required=True)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--fisher-attempt', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args(argv)
    require(not args.output.exists(), 'output exists')
    args.output.mkdir()
    report = {'pybamm': pybamm(args, args.output), 'fisher': fisher(args, args.output)}
    args.output.joinpath('acceptance.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({'pybamm_scientific': report['pybamm']['reanalyse']['scientific'],
                      'pybamm_rerun': report['pybamm']['rerun']['scientific'],
                      'pybamm_missing_env': report['pybamm']['missing_environment']['verdict'],
                      'fisher_scientific': report['fisher']['reanalyse']['scientific'],
                      'fisher_missing_pdf': report['fisher']['missing_pdf']['scientific'],
                      'fisher_rerun': report['fisher']['rerun']['verdict'],
                      'voltages': report['pybamm']['voltage_end_v']}, indent=2))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
