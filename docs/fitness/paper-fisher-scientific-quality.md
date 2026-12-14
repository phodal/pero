# Fisher scientific-quality gate

This is the first bounded numerical acceptance case for [#143](https://github.com/phodal/pero/issues/143).
It does not replace that issue's two live-provider literature cases and their
independent scientific review. The gate uses the existing
[Fisher Paper workflow](paper-fisher-reproduction.md), not a new experiment
store, runner, checker, approval path or review service.

## Run locally

Supply the exact [reviewed Fisher scan](https://lgross.utk.edu/Math589Fall2020/RAFisher1936measurementsFlowerTaxa.pdf)
(SHA-256 `d3a49aaa4f2d283931544f58cb12b1174f537642b83def7ae9119a1d8717b740`).
Use the staged Paper backend and its Python environment (including the existing
PDF dependencies). The gate does not download anything, make a model call, or
attach to a live profile. The command explicitly runs three local calculations.
Use a fresh local directory; do not check the output or PDF into Git.

```sh
node scripts/build/source-parsers.mjs
/path/to/paper-python tests/runtime/paper-fisher-quality.py \
  --pdf /absolute/path/fisher1936.pdf \
  --output test-results/fisher-scientific-quality
```

`quality-receipt.json` is written only if all controls behave as expected.
A successful gate is a pass for the controls, **not** a single aggregate
scientific verdict. Each row points to the existing named attempt and artifact
bundle, including the frozen original page-4 rectangle, Table I data digest,
method/checker digest, Python version and executable digest, and comparison policy.
The real arithmetic uses all 100 Table I measurements; expected Table III result
is 19.1434 cm². Independent exact recomputation uses raw moments and gives
95717/5000 cm².

| Control | Artifact integrity | Fresh local execution | Numerical recomputation | Scientific comparison |
| --- | --- | --- | --- | --- |
| Baseline under frozen absolute tolerance 0.00005 cm² | PASS | PASS | PASS | REPRODUCED |
| New attempt, same spec and identical scientific payload | PASS | PASS | PASS | REPRODUCED |
| Copy the complete old bundle without running the owner again | PASS | NOT_OBSERVED | PASS | REPRODUCED (historical) |
| New attempt under pre-frozen excluding bounds [0, 1] cm² | PASS | PASS | PASS | MISMATCH (deliberate control) |

The payload hash covers the scientific fields, excluding only the spec and
attempt envelope IDs. Complete observations file hashes are preserved separately,
and differ across fresh attempts because those envelopes identify the attempt.
The excluding-policy case changes the **acceptance policy**, not the data or
computed value; it is not evidence that Fisher was wrong.

A local run qualifies as fresh only when the gate observes the real owner process
and its new attempt, with the same identities confirmed by the independent
checker. A later copy or isolated verification of that bundle can check its
integrity and result, but cannot attest that it was executed again. Rewriting an
attempt ID, timestamps or hashes does not supply the missing observed process. This profile
does not assert a signed Worker receipt, remote environment identity, or
interoperability with every runtime.

## Human review and real model

A reviewer can reopen each attempt's source selection, Table I data and
checker output and inspect the actual/expected comparison. The gate explicitly
reports `needs_independent_human_review`; it neither fabricates review decisions
nor confuses independent arithmetic with an independent human review.
`paper_verdict` remains `NOT_ASSESSED`.

For the separate real-provider literature workflow, first run
`node tests/runtime/paper-program-live.mjs --preflight` and use the existing
[opt-in live runner and review workflow](paper-research-quality-readiness.md)
after provider, model, public-input and budget authorization. Neither this
Fisher pilot nor a successful preflight substitutes for those live results.
