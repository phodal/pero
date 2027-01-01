---
kind: incident
status: verifying
date: 2027-01-01
---

# Standalone Python package builds could not read their license

[PR #382](https://github.com/phodal/pero/pull/382) changed the project license to
MITNC-1.1. Seven Python manifests used paths outside their distribution roots.
The documented Paper Agent `pip install ./apps/paper-agent` failed during
metadata generation, independently reproduced on Linux with setuptools 68.1.2
and 84.2.1 against `079bb68e`. Merely making those paths local still left three
pre-existing flat-layout discovery failures (Data, Notebook, Scientific Viewer).

The package roots now contain byte-identical copies of the root LICENSE.
PEP 639 metadata uses `LicenseRef-MITNC-1.1` and an explicit setuptools build
requirement, including existing third-party notice files; this also avoids
relying on the deprecated license table. The root LICENSE and all existing
third-party texts are unchanged. Three flat layouts explicitly include their
script sources under distinct distribution-specific package names; the Host
continues to run the existing backend files. The quadrature project remains a
virtual uv recipe, and new remote attempts stage and freeze its license with
the project manifest. Existing attempts retain their stored frozen input list.

Verification on Python 3.12.16 in a clean Linux environment:

- The documented Paper Agent command installed from source using default build
  isolation with setuptools 68.1.2 in the host venv; Paper Agent 0.1.0,
  pypdfium2 5.0.0 and Pillow 12.0.0 imported successfully outside the checkout.
- All seven distributions produced an sdist and a wheel rebuilt from that sdist
  with both setuptools 77.0.3 and 84.2.1. The 31 license/notice files per pass
  matched source bytes in both archives; wheel License-Expression and
  License-File metadata matched. Negative controls rejected a modified LICENSE
  and omitted Paper Agent notices.
- `uv lock --check --offline` and `uv sync --locked --offline --no-dev
  --no-install-project` passed without a quadrature lockfile change.
- The Linux core CI now runs the standalone package gate. The remote Rust
  staging assertions have not been executed locally (Rust toolchain unavailable);
  hosted CI and opt-in SSH acceptance remain separate. This is not a full
  Desktop, App UI, or scientific-runtime acceptance test.
