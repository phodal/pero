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

### Fisher model and independent review handoff

Prepare a Fisher-specific prompt from the reviewed Table I CSV and bibliographic
locations, with no expected value, checker answer, alternate control policy,
reviewer notes, or PDF bytes in model input:

```sh
export PERO_RESEARCH_PYTHON=/path/to/paper-python
quality=test-results/fisher-scientific-quality
handoff=test-results/fisher-model-handoff
node tests/runtime/paper-fisher-model.mjs prepare "$quality" "$handoff"
```

For a previously obtained answer, use `attach-answer "$quality" "$handoff" answer.txt`
with the same command. An imported answer is explicitly **not** proof of a
provider run. Alternatively, after authorizing the provider, public-input
sharing and spend, set an explicit approved `DEEPSEEK_BASE_URL` (HTTPS),
`DEEPSEEK_MODEL` and `PERO_RESEARCH_AGENT`, and securely configure the existing
`DEEPSEEK_API_KEY`. Then run:

```sh
PERO_FISHER_MODEL_LIVE=1 node tests/runtime/paper-fisher-model.mjs live "$quality" "$handoff"
```

The existing Go Harness uses a clean ACP session with no native-file or shell
tools, plugins, MCP servers or client actions enabled. It permits one audited
provider request, zero retries and a 1,536-output-token limit. These are not a
monetary cap. Failed calls keep the local audit rather than silently retrying.
The separate literature runner is **not** used to test the Fisher response.

Give the reviewer `question.txt`, `answer.txt`, the checked original source
location and `checker-report.json`. Copy `review-template.json`, fill a reviewer
name and a reasoned verdict for each of three claims (result, grouping/method,
and scope), and record the completed copy:

```sh
node tests/runtime/paper-fisher-model.mjs record-review "$quality" "$handoff" reviewed.json
```

The template starts blank. Changing the question, answer, pinned PDF/region,
the artifact binding or checker report invalidates review recording. Reviewer
identity is self-declared rather than authenticated. A recorded review is not a
whole-paper verdict and does not claim that a live provider produced an imported
answer. The gate has not been qualified with a paid provider or independent human
review. The transport test uses the real Harness and a loopback scripted response,
and produces no live-model or scientific acceptance claim.

Re-run the focused tests with the original PDF and built Harness selected:

```sh
PERO_FISHER_PDF=/absolute/path/fisher1936.pdf \
PERO_RESEARCH_PYTHON=/path/to/paper-python \
PERO_RESEARCH_AGENT=/path/to/pero-agent-acp \
node --test tests/runtime/paper-fisher-model.test.mjs
```
