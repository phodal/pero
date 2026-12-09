"""Re-execute one recorded experiment, then compare it with the existing checker.

run.py solves. check.py decides whether the new result agrees with the archived one.
"""
import json
import subprocess
import sys
from pathlib import Path

from research_reanalyse import report


def main(argv):
    if len(argv) != 3:
        print(json.dumps({'consistent': False, 'reason': 'usage', 'scientific_acceptance': 'not_assessed'}))
        return 2
    experiment, output = argv[1], argv[2]
    root = Path(__file__).resolve().parent
    product = Path(output)
    if not product.is_absolute():
        product = root / product
    if product.exists():
        if product.is_symlink() or not product.is_file():
            print(json.dumps({'consistent': False, 'reason': 'output', 'scientific_acceptance': 'not_assessed'}))
            return 2
        product.unlink()
    completed = subprocess.run([sys.executable, str(root / 'run.py'), experiment, str(product)], check=False)
    if completed.returncode != 0:
        return completed.returncode or 1
    try:
        value = report(root / 'reference.jsonl', product)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(json.dumps({'consistent': False, 'reason': str(error), 'scientific_acceptance': 'not_assessed'}))
        return 2
    rows = value['rows']
    ok = len(rows) == 1 and rows[0]['experiment'] == experiment and rows[0]['consistent']
    print(json.dumps({'experiment': experiment, 'consistent': ok, 'scientific_acceptance': 'not_assessed'}))
    return 0 if ok else 1


if __name__ == '__main__':
    raise SystemExit(main(sys.argv))
