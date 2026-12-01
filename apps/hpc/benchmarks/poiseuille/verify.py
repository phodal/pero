#!/usr/bin/env python3
"""Independently check the frozen Re=100 pipe-flow evidence."""
import csv
import json
import math
from pathlib import Path
import re
import sys

# OpenFOAM p is kinematic pressure. Convert to Pa before comparing with
# Hagen–Poiseuille, using the frozen density and dynamic viscosity.
DENSITY = 1000.0
DIAMETER = 0.1
LENGTH = 1.0
MEAN_SPEED = 0.01
DYNAMIC_VISCOSITY = 0.01
EXPECTED_PRESSURE = 32 * DYNAMIC_VISCOSITY * MEAN_SPEED * LENGTH / DIAMETER ** 2
EXPECTED_FLOW = math.pi * DIAMETER ** 2 * MEAN_SPEED / 4
SAMPLE_STEPS = tuple(range(500, 601, 25))
COLUMNS = ('time', 'inlet_kinematic_pressure', 'outlet_kinematic_pressure', 'inlet_flux', 'outlet_flux')


def verify(directory):
    with (directory / 'pressure.csv').open(encoding='utf-8', newline='') as stream:
        reader = csv.reader(stream)
        if tuple(next(reader, ())) != COLUMNS:
            raise ValueError('Unexpected pressure sample columns')
        samples = [tuple(map(float, row)) for row in reader]
    if any(len(row) != len(COLUMNS) or not all(map(math.isfinite, row)) for row in samples):
        raise ValueError('Pressure samples must contain finite values')
    if tuple(row[0] for row in samples) != SAMPLE_STEPS:
        raise ValueError('Frozen sample times are incomplete')
    _, inlet_p, outlet_p, inlet_flux, outlet_flux = samples[-1]
    pressure = DENSITY * (inlet_p - outlet_p)
    mass_error = abs(inlet_flux + outlet_flux) / EXPECTED_FLOW
    pressure_error = abs(pressure - EXPECTED_PRESSURE) / EXPECTED_PRESSURE
    inlet_error = abs(-inlet_flux - EXPECTED_FLOW) / EXPECTED_FLOW
    recent = [DENSITY * (row[1] - row[2]) for row in samples[-5:]]
    steady_error = (max(recent) - min(recent)) / EXPECTED_PRESSURE

    if not all(map(math.isfinite, (pressure, mass_error, pressure_error, inlet_error, steady_error))):
        raise ValueError('Derived pressure and flow metrics must be finite')

    environment = dict(line.split('=', 1) for line in (directory / 'environment.txt').read_text().splitlines())
    nodes = set((directory / 'nodes.txt').read_text().splitlines())
    ranks = [line.split() for line in (directory / 'ranks.txt').read_text().splitlines()]
    with (directory / 'solver.log').open(encoding='utf-8') as log:
        completed = any(line.rstrip() == 'End' for line in log)
    checks = {
        'environment': environment.get('openfoam') == 'v1912'
        and environment.get('solver') == 'simpleFoam'
        and bool(re.fullmatch(r'[0-9a-f]{64}', environment.get('solver_sha256', '')))
        and bool(re.fullmatch(r'[1-9][0-9]*', environment.get('job_id', '')))
        and environment.get('ntasks') == '4',
        'allocation': len(ranks) == 4 and all(len(rank) == 2 for rank in ranks)
        and {rank[0] for rank in ranks} == {'0', '1', '2', '3'}
        and all(rank[1] in nodes for rank in ranks),
        'solverCompleted': completed,
        'flowDirection': inlet_flux < 0 < outlet_flux,
        'massBalance': mass_error <= 0.001,
        'pressureDrop': pressure_error <= 0.02,
        'inletFlow': inlet_error <= 0.02,
        'steadyPressure': steady_error <= 0.001,
    }
    return {
        'benchmarkId': 'openfoam-poiseuille-v1',
        'status': 'pass' if all(checks.values()) else 'fail',
        'jobId': environment.get('job_id'),
        'checks': checks,
        'metrics': {'pressureDropPa': pressure, 'expectedPressureDropPa': EXPECTED_PRESSURE,
                    'pressureDropRelativeError': pressure_error, 'massImbalance': mass_error,
                    'inletFlowRelativeError': inlet_error, 'steadyPressureRelativeRange': steady_error,
                    'sampleCount': len(samples), 'mpiRankCount': len(ranks)},
    }


def main():
    if len(sys.argv) != 2:
        sys.exit('Usage: python3 -I verify.py EVIDENCE_DIRECTORY')
    try:
        result = verify(Path(sys.argv[1]))
    except (OSError, ValueError) as error:
        result = {'benchmarkId': 'openfoam-poiseuille-v1', 'status': 'incomplete', 'error': str(error)}
    print(json.dumps(result, allow_nan=False, sort_keys=True))
    return {'pass': 0, 'fail': 1, 'incomplete': 2}[result['status']]


if __name__ == '__main__':
    sys.exit(main())
