"""Re-check archived PyBaMM output with the existing checker. This does not solve."""
import json
import sys
from pathlib import Path

from bundle import load_identity
from check import check, read_results


def report(reference, results):
    identity = load_identity()
    references = read_results(Path(reference))
    produced = read_results(Path(results))
    rows = []
    for experiment_id in sorted(produced):
        if experiment_id not in references:
            rows.append({'experiment': experiment_id, 'errors': ['missing reference'], 'consistent': False})
            continue
        errors = list(check(produced[experiment_id], references[experiment_id], identity))
        rows.append({'experiment': experiment_id, 'errors': errors, 'consistent': not errors,
                     'current_a': produced[experiment_id].current_a[0],
                     'voltage_end_v': produced[experiment_id].voltage_v[-1],
                     'unit_voltage': 'V', 'unit_current': 'A', 'unit_capacity': 'Ah'})
    return {'rows': rows, 'scientific_acceptance': 'not_assessed', 'owner': 'scripts/science/pybamm-sweep/check.py'}


def main(argv):
    if len(argv) != 3:
        print(json.dumps({'consistent': False, 'reason': 'usage', 'scientific_acceptance': 'not_assessed'}))
        return 2
    try:
        value = report(argv[1], argv[2])
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(json.dumps({'consistent': False, 'reason': str(error), 'scientific_acceptance': 'not_assessed'}))
        return 2
    print(json.dumps(value))
    produced = {row['experiment'] for row in value['rows']}
    complete = produced == set(read_results(Path(argv[1]))) and value['rows'] and all(
        row['consistent'] for row in value['rows'])
    return 0 if complete else 1


if __name__ == '__main__':
    raise SystemExit(main(sys.argv))
