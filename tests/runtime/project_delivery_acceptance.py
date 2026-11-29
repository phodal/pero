"""Project evidence handoff for the opt-in physical Worker acceptance."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from urllib.error import HTTPError
from uuid import uuid4


def exact(run):
    return {"task_id": run["task_id"], "run_id": run["id"], "generation": run["generation"]}


def require_status(call, status):
    try:
        call()
    except HTTPError as error:
        with error:
            assert error.code == status, (error.code, error.read())
        return
    raise AssertionError(f"expected HTTP {status}")


class ProjectDelivery:
    def __init__(self, api, project, base, analysis, output):
        self.api, self.project, self.base, self.output = api, project, base, output
        self.manifest = {"title": "Task Inbox archive and restore", "base_sha": base, "analysis": exact(analysis)}
        self.collection = f"/api/client/v1/projects/{project}/coding-deliveries"
        created = api.call("POST", self.collection, self.manifest, "archive-and-restore-delivery")
        self.id = created["id"]
        self.route = self.collection + "/" + self.id
        assert api.call("POST", self.collection, self.manifest, "archive-and-restore-delivery")["id"] == self.id
        self.attach("proposal", exact(analysis), output / "proposal.md")

    def stage(self, kind, run, campaign=None):
        self.manifest[kind] = run
        if campaign is not None:
            self.manifest["campaign_id"] = campaign
        self.api.call("PUT", self.route, self.manifest)

    def attach(self, kind, run, path):
        content = path.read_bytes()
        digest = hashlib.sha256(content).hexdigest()
        entry = {"run": run, "base_sha": self.base, "sha256": digest, "content": content.decode("utf-8")}
        route = self.route + "/evidence/" + kind
        ref = self.api.call("PUT", route, entry)
        assert ref == self.api.call("PUT", route, entry)
        saved = self.api.call("GET", route)
        assert saved["content"] == entry["content"] and saved["sha256"] == digest and saved["run_id"] == run["run_id"]
        return digest

    def wait_for_approval(self, reviewer, outsider, candidate_sha, wait, organizer):
        params = {"approved": True, "base_sha": self.base, "patch_sha256": candidate_sha}
        require_status(lambda: self.api.call("POST", self.route + "/review", params), 404)
        require_status(lambda: outsider.call("POST", self.route + "/review", params), 404)
        require_status(lambda: reviewer.call("POST", self.route + "/review", {**params, "patch_sha256": "0" * 64}), 409)
        before = self.api.call("GET", self.route)
        assert before["outputs"]["candidate"]["sha256"] == candidate_sha and "verification" not in before
        organizer()
        after = self.api.call("GET", self.route)
        assert after["outputs"] == before["outputs"] and "approval" not in after["outputs"]
        path = self.output / "review-request.json"
        request = {"origin": reviewer.origin, "token": reviewer.token, "path": self.route + "/review", "body": params}
        with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as stream:
            json.dump(request, stream)
        print("Project candidate ready for human review", flush=True)

        def approval():
            try:
                return self.api.call("GET", self.route + "/evidence/approval")
            except HTTPError as error:
                with error:
                    if error.code == 404:
                        return None
                    raise

        result = wait(approval, "human decision on the exact Project candidate", timeout=1800)
        content = json.loads(result["content"])
        assert content["approved"] is True and content["base_sha"] == self.base and content["patch_sha256"] == candidate_sha
        repeat = reviewer.call("POST", self.route + "/review", params)
        assert repeat == content
        approval_path = self.output / "approval.json"
        approval_path.write_text(result["content"])
        return approval_path

    def verify(self, worker, repo, wait, launch):
        label = "verify-reviewed-inbox"
        operation = self.id + "-verify"
        approved_patch = json.loads((self.output / "approval.json").read_text())["patch_sha256"]
        task = self.api.call("POST", "/api/client/v1/tasks", {
            "title": label, "prompt": "Run the independent Task Inbox verifier on the approved candidate.",
            "acceptance": "Record the exact verified candidate and executed HTTP/SQLite checks.",
            "project_id": self.project, "workspace_key": "verification", "agent_id": "inbox-verifier",
            "tags": [f"delivery:{self.id}", f"candidate-sha256:{approved_patch}"],
        }, operation + "-task")
        dispatch_key = operation + "-dispatch"
        run = self.api.call("POST", f"/api/client/v1/tasks/{task['id']}/dispatch",
                            {"worker_id": worker[0]}, dispatch_key)
        assert self.api.call("POST", f"/api/client/v1/tasks/{task['id']}/dispatch",
                             {"worker_id": worker[0]}, dispatch_key)["id"] == run["id"]
        ref = exact(run)
        self.stage("verification", ref)
        params = {"instance_id": "inbox-verifier-" + uuid4().hex, "generation": ref["generation"]}
        claim = worker[1].call("POST", "/api/worker/v1/claims",
                               {"instance_id": params["instance_id"], "request_id": label})["run"]
        assert exact(claim) == ref
        route = f"/api/worker/v1/runs/{ref['run_id']}"
        report = self.output / "verified.json"
        verify = launch(sys.executable, "independent-verifier", (
            str(Path(__file__).with_name("verify-agent-delivery.py")), "--repo", str(repo),
            "--patch", str(self.output / "candidate.patch"), "--approval", str(self.output / "approval.json"),
            "--output", str(report),
        ))

        def completion():
            try:
                verify.wait(timeout=1)
            except subprocess.TimeoutExpired:
                renewal = worker[1].call("POST", route + "/renew", params)
                if renewal.get("cancel_requested"):
                    verify.terminate()
                    verify.wait(timeout=8)
                    return "cancelled"
                return None
            return "succeeded" if verify.returncode == 0 else "failed"

        outcome = wait(completion, "independent HTTP/SQLite verification", timeout=120)
        worker[1].call("POST", route + "/complete", {**params, "outcome": outcome, "summary": "Independent Task Inbox verification"})
        assert outcome == "succeeded", (self.output / "independent-verifier.log").read_text()
        self.attach("report", ref, report)
        return ref
