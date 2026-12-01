#!/usr/bin/env python3
"""Materialize and run the frozen OpenFOAM pipe case inside an allocation."""
import csv
from dataclasses import dataclass
import hashlib
from itertools import islice
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

VERSION = '1912'
RADIUS = 0.05
LENGTH = 1.0
MEAN_SPEED = 0.01
KINEMATIC_VISCOSITY = 1e-5
RANKS = 4
CELLS_PER_SIDE = 16
RADIAL_CELLS = 12
AXIAL_CELLS = 64
STEPS = 600
INTERVAL = 25
SAMPLE_STEPS = tuple(range(500, STEPS + 1, INTERVAL))
COLUMNS = ('time', 'inlet_kinematic_pressure', 'outlet_kinematic_pressure', 'inlet_flux', 'outlet_flux')


@dataclass(frozen=True)
class PipePatch:
    start: int
    areas: tuple[float, ...]
    radii_squared: tuple[float, ...]



def write_foam(case, name, body, kind='dictionary'):
    path = case / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        f'FoamFile {{ version 2.0; format ascii; class {kind}; object {path.name}; }}\n{body}\n',
        encoding='utf-8',
    )


def pipe_mesh():
    inner = RADIUS * 0.43
    corner = RADIUS / math.sqrt(2)
    def square(a):
        return [(a, a), (-a, a), (-a, -a), (a, -a)]

    ring = square(corner)
    vertices = [(x, y, z) for z in (0.0, LENGTH) for x, y in square(inner) + ring]
    blocks = [(0, 1, 2, 3)] + [
        (i, i + 4, (i + 1) % 4 + 4, (i + 1) % 4) for i in range(4)
    ]
    hexes = []
    for i, face in enumerate(blocks):
        indexes = (*face, *(index + 8 for index in face))
        cells = (RADIAL_CELLS if i else CELLS_PER_SIDE, CELLS_PER_SIDE, AXIAL_CELLS)
        hexes.append(f'hex ({fmt(indexes)}) ({fmt(cells)}) simpleGrading (1 1 1)')
    edges = []
    for offset, z in ((0, 0.0), (8, LENGTH)):
        for i, (x, y) in enumerate(ring):
            j = (i + 1) % 4
            mx, my = x + ring[j][0], y + ring[j][1]
            scale = RADIUS / math.hypot(mx, my)
            edges.append(f'arc {offset + 4 + i} {offset + 4 + j} ({fmt((mx * scale, my * scale, z))})')
    inlet = ' '.join(f'({fmt(reversed(face))})' for face in blocks)
    outlet = ' '.join(f'({fmt(index + 8 for index in face)})' for face in blocks)
    walls = ' '.join(f'({i + 4} {((i + 1) % 4) + 4} {((i + 1) % 4) + 12} {i + 12})' for i in range(4))
    points = ' '.join(f'({fmt(point)})' for point in vertices)
    return f'''
scale 1;
vertices ({points});
blocks ({' '.join(hexes)});
edges ({' '.join(edges)});
boundary
(
    inlet {{ type patch; faces ({inlet}); }}
    outlet {{ type patch; faces ({outlet}); }}
    wall {{ type wall; faces ({walls}); }}
);
mergePatchPairs ();
'''


def fmt(values):
    return ' '.join(str(value) for value in values)


def materialize(case):
    write_foam(case, 'system/blockMeshDict', pipe_mesh())
    write_foam(case, 'constant/transportProperties',
               f'transportModel Newtonian; nu [0 2 -1 0 0 0 0] {KINEMATIC_VISCOSITY};')
    write_foam(case, 'constant/turbulenceProperties', 'simulationType laminar;')
    write_foam(case, 'system/decomposeParDict',
               f'numberOfSubdomains {RANKS}; method simple; simpleCoeffs {{ n (1 1 {RANKS}); delta 0.001; }}')
    write_foam(case, 'system/controlDict', f'''
application simpleFoam;
startFrom startTime;
startTime 0;
stopAt endTime;
endTime {STEPS};
deltaT 1;
writeControl timeStep;
writeInterval {INTERVAL};
writeFormat ascii;
writePrecision 12;
purgeWrite {len(SAMPLE_STEPS)};
runTimeModifiable false;
''')
    write_foam(case, 'system/fvSchemes', '''
ddtSchemes { default steadyState; }
gradSchemes { default Gauss linear; }
divSchemes { default none; div(phi,U) Gauss linear; div((nuEff*dev2(T(grad(U))))) Gauss linear; }
laplacianSchemes { default Gauss linear corrected; }
interpolationSchemes { default linear; }
snGradSchemes { default corrected; }
''')
    write_foam(case, 'system/fvSolution', '''
solvers {
    p { solver GAMG; smoother GaussSeidel; tolerance 1e-10; relTol 0.01; }
    U { solver smoothSolver; smoother symGaussSeidel; tolerance 1e-10; relTol 0.01; }
}
SIMPLE { nNonOrthogonalCorrectors 1; }
relaxationFactors { fields { p 0.3; } equations { U 0.7; } }
''')
    write_foam(case, '0/p', '''
dimensions [0 2 -2 0 0 0 0];
internalField uniform 0;
boundaryField {
    inlet { type zeroGradient; }
    outlet { type fixedValue; value uniform 0; }
    wall { type zeroGradient; }
}
''', 'volScalarField')

def mesh_rows(path):
    with path.open(encoding='utf-8') as stream:
        for line in stream:
            if line.strip() == '(':
                break
        for line in stream:
            if line.strip() == ')':
                return
            yield line.strip()


def pipe_patch(mesh, points, name):
    boundary = (mesh / 'boundary').read_text(encoding='utf-8')
    patch = re.search(rf'\b{name}\s*\{{([^}}]+)\}}', boundary)[1]
    count = int(re.search(r'\bnFaces\s+(\d+);', patch)[1])
    start = int(re.search(r'\bstartFace\s+(\d+);', patch)[1])
    faces = [tuple(map(int, line[2:-1].split())) for line in islice(mesh_rows(mesh / 'faces'), start, start + count)]
    if len(faces) != count or any(len(face) != 4 for face in faces):
        raise RuntimeError('Unexpected frozen pipe mesh topology')
    areas, radii_squared = [], []
    for face in faces:
        a, b, c, d = [points[index] for index in face]
        # Area-weighted centroid of the planar quadrilateral.
        left = abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
        right = abs((c[0] - a[0]) * (d[1] - a[1]) - (c[1] - a[1]) * (d[0] - a[0]))
        x, y = ((left * (a[i] + b[i] + c[i]) + right * (a[i] + c[i] + d[i]))
                / (3 * (left + right)) for i in (0, 1))
        areas.append((left + right) / 2)
        radii_squared.append(x*x + y*y)
    return PipePatch(start, tuple(areas), tuple(radii_squared))


def prescribe_inlet(case, inlet):
    # decomposePar partitions these face-order values along with the mesh.
    values = []
    for radius_squared in inlet.radii_squared:
        speed = 2 * MEAN_SPEED * max(0, 1 - radius_squared / RADIUS**2)
        values.append(f'(0 0 {speed:.15g})')
    count = len(values)
    write_foam(case, '0/U', f'''
dimensions [0 1 -1 0 0 0 0];
internalField uniform (0 0 {MEAN_SPEED});
boundaryField {{
    inlet {{ type fixedValue; value nonuniform List<vector> {count} ({' '.join(values)}); }}
    outlet {{ type zeroGradient; }}
    wall {{ type noSlip; }}
}}
''', 'volVectorField')


def foam_scalars(text, entry, count=None):
    value = re.search(rf'\b{entry}\s+((?:nonuniform|uniform)[^;]+);', text)[1].strip()
    if value.startswith('uniform'):
        if count is None:
            raise ValueError(f'Expected a nonuniform field for {entry}')
        return [float(value.split()[1])] * count
    raw = re.fullmatch(r'nonuniform\s+List<scalar>\s+(\d+)\s*\(([^)]*)\)', value)
    if raw is None:
        raise ValueError(f'Unexpected ASCII field for {entry}')
    values = list(map(float, raw[2].split()))
    if len(values) != int(raw[1]) or (count is not None and len(values) != count):
        raise ValueError(f'Unexpected value count for {entry}')
    return values


def pressure_samples(case, mesh, inlet, outlet, destination):
    # p has a zeroGradient inlet and a fixed-value outlet. Its inlet face
    # pressure is the pressure of the adjacent cell. phi is signed volume flux.
    inlet_owners = list(map(int, islice(mesh_rows(mesh / 'owner'),
                                       inlet.start, inlet.start + len(inlet.areas))))
    with destination.open('w', encoding='utf-8', newline='') as stream:
        writer = csv.writer(stream)
        writer.writerow(COLUMNS)
        for step in SAMPLE_STEPS:
            sample = case / str(step)
            p = (sample / 'p').read_text(encoding='utf-8')
            phi = (sample / 'phi').read_text(encoding='utf-8')
            p_cells = foam_scalars(p, 'internalField')
            outlet_p = foam_scalars(re.search(r'\boutlet\s*\{([^}]+)\}', p)[1], 'value', len(outlet.areas))
            fluxes = []
            for name, patch in (('inlet', inlet), ('outlet', outlet)):
                values = foam_scalars(re.search(rf'\b{name}\s*\{{([^}}]+)\}}', phi)[1], 'value', len(patch.areas))
                fluxes.append(math.fsum(values))
            inlet_p = math.fsum(p_cells[index] * area for index, area in zip(inlet_owners, inlet.areas, strict=True))
            outlet_p = math.fsum(value * area for value, area in zip(outlet_p, outlet.areas, strict=True))
            writer.writerow((step, inlet_p / math.fsum(inlet.areas), outlet_p / math.fsum(outlet.areas), *fluxes))


def run(args):
    print('+', ' '.join(args), flush=True)
    subprocess.run(args, check=True)


def probe():
    # WM_PROJECT_VERSION is supplied by the site's OpenFOAM environment.
    version = os.environ.get('WM_PROJECT_VERSION', '').removeprefix('v')
    if version != VERSION or any(not shutil.which(tool) for tool in (
        'blockMesh', 'decomposePar', 'reconstructPar', 'simpleFoam', 'srun', 'scontrol',
    )):
        raise RuntimeError('OpenFOAM v1912 and compatible Slurm MPI tools are required in PATH')
    inspected = subprocess.run(['simpleFoam', '-help'], capture_output=True, text=True)
    if inspected.returncode:
        raise RuntimeError('OpenFOAM v1912 cannot load its runtime configuration')
    help_text = inspected.stdout + inspected.stderr
    observed = re.search(r'^Using:\s+OpenFOAM[^\n(]*\((\d+)\)', help_text, re.MULTILINE)
    if observed is None or observed[1] != VERSION:
        raise RuntimeError('The simpleFoam executable in PATH is not OpenFOAM v1912')
    print(f'OpenFOAM v{version}', flush=True)


def main():
    probe()
    if sys.argv[1:] == ['--probe']:
        return
    if sys.argv[1:]:
        raise ValueError('Only the frozen pipe case is supported')
    job = os.environ.get('SLURM_JOB_ID', '')
    if not re.fullmatch(r'[1-9][0-9]*', job) or os.environ.get('SLURM_NTASKS') != str(RANKS):
        raise RuntimeError(f'The frozen method requires a Slurm allocation of {RANKS} MPI ranks')
    nodes = subprocess.check_output(
        ['scontrol', 'show', 'hostnames', os.environ['SLURM_JOB_NODELIST']], text=True,
    )
    Path('nodes.txt').write_text(nodes, encoding='utf-8')
    binary = Path(shutil.which('simpleFoam')).resolve()
    with binary.open('rb') as stream:
        solver_digest = hashlib.file_digest(stream, 'sha256').hexdigest()
    Path('environment.txt').write_text(
        f'openfoam=v{VERSION}\nsolver=simpleFoam\nsolver_sha256={solver_digest}\n'
        f'job_id={job}\nntasks={RANKS}\n',
        encoding='utf-8',
    )
    case = Path('case')
    case.mkdir()
    materialize(case)
    run(['blockMesh', '-case', str(case)])
    mesh = case / 'constant/polyMesh'
    points = [tuple(map(float, line.strip('()').split())) for line in mesh_rows(mesh / 'points')]
    inlet, outlet = (pipe_patch(mesh, points, name) for name in ('inlet', 'outlet'))
    prescribe_inlet(case, inlet)
    run(['decomposePar', '-case', str(case)])
    with Path('solver.log').open('w', encoding='utf-8') as log:
        subprocess.run(
            ['srun', f'--ntasks={RANKS}', '--kill-on-bad-exit=1', '/bin/sh', '-c',
             'printf "PERO_RANK %s %s\\n" "$SLURM_PROCID" "$SLURMD_NODENAME"; '
             'exec simpleFoam -parallel -case case -noFunctionObjects'],
            stdout=log, stderr=subprocess.STDOUT, check=True,
        )
    with Path('solver.log').open(encoding='utf-8') as log:
        ranks = [line.removeprefix('PERO_RANK ') for line in log if line.startswith('PERO_RANK ')]
    Path('ranks.txt').write_text(''.join(ranks), encoding='utf-8')
    run(['reconstructPar', '-case', str(case), '-fields', '(p phi)'])
    pressure_samples(case, mesh, inlet, outlet, Path('pressure.csv'))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
