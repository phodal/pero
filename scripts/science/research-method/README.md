# Shared scientific method and research package

Two existing methods share one description and one package check. PyBaMM stays
owned by `scripts/science/pybamm-sweep`. Fisher stays owned by
`paper_agent.fisher_result`, `paper_agent.fisher_reproduction`, and
`paper_agent.fisher_verify`. This directory does not schedule work, store a
second registry, or call a model.

`method.py` is the standard-library core. `seal_method` and `seal_package`
set the digest from canonical JSON. `preflight` and `admit` only report gaps.
`admit()["execute"]` is the execution gate. `build_package` copies this file
into the package as `verify.py`. A clean directory runs:

```sh
python -I -S verify.py
python -I -S verify.py reanalyse
python -I -S verify.py rerun
```

`verify` checks the envelope. `reanalyse` recomputes from archived outputs.
`rerun` re-executes the original method. `new_input` is the record of a run
on another legal input; it is not a third solver. A copied reference file is
not a fresh output. An unknown license or a missing export grant cannot
produce an export PASS, and the top-level verdict follows that export result.
A tampered digest, missing file, wrong unit, changed checker, reused output,
or unauthorized export cannot produce a PASS.

## Shared fields

`schema`, `id`, `version`, `name`, `digest`, `applicability`, `inputs`,
`environment`, `code_commit`, `entrypoints` (`verify`, `reanalyse`, `rerun`),
`outputs`, `checker`, `resources.budget`, `license`, and `domain`.

Each input has `kind` (`enum`, `sha256`, or `number`) and a unit. Each
entrypoint has `supported`, `owner`, `argv`, and `digest`. `code_commit` is
null here; the content digest identifies the method.

## What stays different

| | PyBaMM | Fisher 1936 Table III |
| --- | --- | --- |
| Owner | `run.py` solves; `check.py` checks | `fisher_verify` recomputes; `fisher_reproduction` would rerun |
| Version | `25.10.2` | `1` |
| Input | one of six frozen experiments | Table I `sha256`, unit `cm` |
| Output | terminal voltage `V`, current `A`, capacity `Ah` | within-species sum of squares `cm^2` |
| Environment | Python `3.12.11` and the lock digest | Python `3.12` |
| Reanalyse | checks archived solver output; it does not solve | exact recomputation; not an original-experiment rerun |
| Rerun | supported through `run.py` | `supported: false` |
| Domain | DFN / Chen2020 / IDAKLU, dependency license `BSD-3-Clause`, scientific acceptance `not_assessed` | reported `19.1434`, paper verdict `NOT_ASSESSED` |

The PyBaMM wrapper license and the Fisher wrapper license are `unknown`.
`BSD-3-Clause` is the upstream PyBaMM dependency license, not a license for
this repository. The Fisher PDF is included only when the caller already has
those bytes; otherwise the package names it as reference-only and a check
without the file fails.

`cli.py` serves the project method desk. `preflight` and `preview` do not solve.
`preview` lists included files, reference files, reference-only assets, and gaps.
`run` calls the existing owner only after `admit` allows it. Fisher `run`
exports the attempt in `PERO_FISHER_ATTEMPT` and runs `python -I -S verify.py reanalyse`.
Without that attempt, the run reports `paper.pdf` missing and does not claim a
scientific pass. Package verification checks declared fresh outputs; package
`rerun` also checks the new product. Either flags `reused_output` for matching
reference bytes, lines, or JSON objects/arrays (ignoring formatting and equivalent
numeric spellings). This does not cover archived non-fresh outputs or the desk
CLI's separate `run` path.
Saved history in `history.json` is a receipt: opening it does not start a model
or a solver.
