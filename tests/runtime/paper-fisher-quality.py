"""Run the bounded Fisher numerical quality gate, offline, on the pinned original scan.

A fresh execution means the gate observed the local Fisher owner complete a new
attempt in its own clean workspace; persisted file consistency is not attestation.
"""
import argparse
from dataclasses import asdict, dataclass
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
BACKEND = ROOT / "apps/paper-agent/backend"
CHECKER = BACKEND / "paper_agent/fisher_verify.py"


def read(path):
    return json.loads(path.read_bytes())


def digest(data):
    return hashlib.sha256(data).hexdigest()


@dataclass(frozen=True)
class AttemptEvidence:
    """One exact owner's artifact plus its observer-side fresh execution status."""

    artifact: str
    spec_id: str
    attempt_id: str
    observations_sha256: str
    scientific_payload_sha256: str
    artifact_integrity: str
    fresh_local_execution: str
    numerical_recomputation: str
    scientific_comparison: str
    exact_numerator: int
    exact_denominator: int
    exit_code: int | None

    @classmethod
    def inspect(cls, output, target, *, observed=None):
        # Recheck through the versioned independent checker, never by executing
        # the copied verify.py from the artifact under evaluation.
        code, checked = execute([sys.executable, "-I", "-S", str(CHECKER),
                                 "--bundle", str(target)], allowed=(0, 3))
        observations = read(target / "observations.json")
        spec_id = observations.pop("spec_id")
        attempt_id = observations.pop("attempt_id")
        if observed is not None and observed != (code, spec_id, attempt_id):
            raise ValueError("Independent checker did not confirm the observed owner attempt")
        scientific_payload = json.dumps(observations, sort_keys=True, separators=(",", ":"),
                                        allow_nan=False).encode("utf-8")
        return cls(str(target.relative_to(output)), spec_id, attempt_id,
                   digest((target / "observations.json").read_bytes()), digest(scientific_payload),
                   "PASS", "PASS" if observed is not None else "NOT_OBSERVED",
                   checked["numeric_recomputation"], checked["result_verdict"],
                   checked["exact_numerator"], checked["exact_denominator"],
                   code if observed is not None else None)


def execute(command, *, env=None, allowed):
    child = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True,
                           timeout=60, check=False)
    if child.returncode not in allowed:
        raise ValueError(f"Unexpected exit {child.returncode}: {child.stdout.strip()} "
                         f"{child.stderr.strip()}")
    return child.returncode, json.loads(child.stdout)


def gate(pdf, output):
    output.mkdir(parents=True, exist_ok=False, mode=0o700)
    # Do not forward provider credentials or configure a network/model path.
    env = {key: os.environ[key] for key in ("PATH", "SYSTEMROOT") if key in os.environ}
    env["PYTHONPATH"] = str(BACKEND)
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    owner = [sys.executable, "-m", "paper_agent.fisher_reproduction"]

    def freeze(name, policy=None):
        bundle = output / name
        if policy is None:
            execute([*owner, "prepare", "--pdf", str(pdf), "--output", str(bundle)],
                    env=env, allowed=(0,))
        else:
            # The public CLI only exposes the absolute tolerance option. Use its
            # same owner prepare function for the deliberately excluding bounds.
            execute([sys.executable, "-c",
                     "import json, sys; from paper_agent.fisher_reproduction import prepare; "
                     "print(json.dumps(prepare(sys.argv[1], sys.argv[2], json.loads(sys.argv[3]))))",
                     str(pdf), str(bundle), json.dumps(policy)], env=env, allowed=(0,))
        return bundle

    def fresh_attempt(bundle):
        spec = read(bundle / "spec.json")
        attempts = bundle / "attempts"
        before = {entry.name for entry in attempts.glob("*")}
        code, report = execute([*owner, "run", "--bundle", str(bundle), "--spec-sha", spec["id"],
                                "--confirm-execution"], env=env, allowed=(0, 3))
        current = report["attempt_id"]
        produced = {entry.name for entry in attempts.glob("*")} - before
        if (produced != {current} or report["spec_id"] != spec["id"]
                or report["execution_status"] != "completed" or report["annotation_status"] != "saved"):
            raise ValueError("Fisher owner did not produce one new completed attempt")
        return AttemptEvidence.inspect(output, attempts / current, observed=(code, spec["id"], current))

    baseline_bundle = freeze("baseline")
    baseline = fresh_attempt(baseline_bundle)
    rerun = fresh_attempt(baseline_bundle)
    if (baseline.spec_id != rerun.spec_id or baseline.attempt_id == rerun.attempt_id
            or baseline.scientific_payload_sha256 != rerun.scientific_payload_sha256
            or baseline.observations_sha256 == rerun.observations_sha256
            or (baseline.scientific_comparison, rerun.scientific_comparison)
            != ("REPRODUCED", "REPRODUCED")):
        raise ValueError("Deterministic rerun did not produce identical scientific bytes under a new attempt")

    copied = output / "copied-prior-artifact"
    shutil.copytree(output / baseline.artifact, copied)
    copy_evidence = AttemptEvidence.inspect(output, copied)
    if (copy_evidence.attempt_id != baseline.attempt_id
            or copy_evidence.observations_sha256 != baseline.observations_sha256
            or copy_evidence.fresh_local_execution != "NOT_OBSERVED"
            or copy_evidence.scientific_comparison != "REPRODUCED"):
        raise ValueError("A copied historical artifact must not qualify as a fresh execution")

    mismatch_bundle = freeze("excluding-policy", {"mode": "bounds", "lower": 0, "upper": 1})
    outside = fresh_attempt(mismatch_bundle)
    if (outside.spec_id == baseline.spec_id or outside.attempt_id in (baseline.attempt_id, rerun.attempt_id)
            or outside.scientific_payload_sha256 != baseline.scientific_payload_sha256
            or outside.scientific_comparison != "MISMATCH"):
        raise ValueError("A genuinely observed run outside its frozen policy must not qualify scientifically")

    receipt = {
        "schema": "pero.fisher-scientific-quality.v1",
        "gate": "PASS",
        "scope": "One numerical result; no whole-paper, live-model or human acceptance",
        "freshness_basis": "Observed local owner subprocess and a new matching attempt in a fresh gate workspace; not attestation",
        "review": {"state": "needs_independent_human_review"},
        "live_model": {"state": "not_run"},
        "frozen_protocols": [read(bundle / "spec.json") for bundle in (baseline_bundle, mismatch_bundle)],
        "attempts": {name: asdict(attempt) for name, attempt in
                     (("baseline", baseline), ("byte_identical_rerun", rerun),
                      ("copied_prior_artifact", copy_evidence), ("outside_frozen_policy", outside))},
    }
    (output / "quality-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pdf", type=Path, required=True, help="Exact reviewed original Fisher PDF (not downloaded)")
    parser.add_argument("--output", type=Path, required=True, help="New directory for local evidence; never commit contents")
    args = parser.parse_args()
    try:
        # absolute() retains a PDF symlink for the owner's existing rejection.
        output = args.output.parent.resolve() / args.output.name
        receipt = gate(args.pdf.absolute(), output)
    except (KeyError, OSError, TypeError, ValueError, subprocess.TimeoutExpired) as error:
        print(json.dumps({"gate": "FAIL", "reason": str(error)}))
        return 1
    print(json.dumps(receipt, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
