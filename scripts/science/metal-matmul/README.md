# Fixed Metal reference from a shared Project

This opt-in method runs exactly one 1024 × 1024 MLX reference. It needs
Apple Silicon Metal, at least 4096 MiB of reported unified memory, and
CPython 3.12.11 with MLX and mlx-metal 0.32.1. Use a dedicated virtual
environment. The fixed script and its uv lock are retained here.

Configure an existing Worker workspace and an Agent entry with ID
`pero-metal-matmul-v1`, `supervision: "gate"`, the absolute venv Python path
as `command` and the absolute path to this directory's `acp.py` as its only
argument. Enroll that workspace/method pair for the intended Project. This
adapter uses the Worker ACP transport but runs no model and accepts no
arbitrary prompt, input, or executable. The Worker must stay available and
must actually claim with a qualifying Metal observation; enrolment alone
does not prove hardware availability.

In Research Workspace → Runs → New run, select this Worker then **Use fixed
Metal benchmark** and dispatch. Successful completion makes `result.json`
and the server-generated `checker.json` available from the same Run.
The checker computes the expected sum analytically and names the original
Task, Run, generation and result digest. It does not independently attest
which GPU executed the method. Missing, ambiguous or out-of-contract outcomes
do not produce a verified artifact. Keep this reference separate from
arbitrary scientific compute or full numerical accuracy claims.

## Observed acceptance

The Studio's isolated project control plane dispatched Run
`run_5c2ea96ca12eb980052e000318990275` (generation 1). The selected Air M3
Worker advertised Metal with 16,384 MiB and completed the fixed computation
over the private LAN. The matching, non-selected Worker could not claim it.
The result matched the Studio's reference byte for byte. The project API
downloaded both files, rehashed them and rejected a foreign project. The
standalone macOS Research Workspace opened both previews again after it was
relaunched. Two fresh Chromium sessions separately verified the exact download
bytes and displayed the calculated value and checker. This was not a signed
distribution or the full Pero Desktop embedding.
