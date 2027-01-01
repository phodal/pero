<p align="center">
  <img src="docs/assets/openpero-mark.svg" width="72" alt="Pero logo">
</p>

<h1 align="center">Pero</h1>

<p align="center">
  <b>Read papers, run research Apps, and inspect the evidence behind a result.</b>
</p>

<p align="center">
  <a href="#our-approach">Our approach</a> ·
  <a href="#paper-from-reading-to-evidence">Paper</a> ·
  <a href="#research-apps">Apps</a> ·
  <a href="#the-workbench">Workbench</a> ·
  <a href="#a-research-example">Research example</a> ·
  <a href="#try-pero">Try Pero</a> ·
  <a href="DEVELOPMENT.md">Development</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

Pero brings original papers, research Apps and Agent conversations into one desktop workspace. Start with a PDF: read it, ask a question, then follow the answer's citations back to the source. Keep the evidence in a research project, run a fixed computation on a machine you control, and reopen the same result from another device.

[Watch the Pero introduction on Bilibili](https://www.bilibili.com/video/BV13ZyQzhEiN/) for a walkthrough of Pero and its architecture built around pluggable research Apps.

## Our approach

- **Keep the original evidence.** Save papers and link report claims to observed passages. Earlier answers do not replace source evidence.
- **Define the method before computing.** Fix inputs, method and comparison rules, then check independently. The [Fisher case](#a-research-example) applies this to one published number.
- **Continue from a record.** Retain findings and unresolved gaps for explicit follow-up questions.

![Target research workflow: question, task, execution, review and project memory](docs/assets/openpero-overview.svg)

*Target workflow: shared cross-person project memory and the complete research loop remain planned.*

## Paper: from reading to evidence

To follow along, see [Try Pero](#try-pero) below.

*These are simplified illustrations, not screenshots. The steps use the labels in current source; the illustrations predate the current navigation.*

### 1. Import

Open **Papers**. If prompted, choose **Prepare environment** and wait for **Environment ready**; first use may download uv, CPython 3.12 and PDF dependencies. Select **Add papers → PDF → Import PDF**, or drop in a public PDF with selectable text. Scanned pages are not automatically searchable. See [offline/Python setup](DEVELOPMENT.md#python-environments-and-advanced-overrides).

![Add a paper: library entry and PDF import](docs/assets/openpero-paper-research-01-add.svg)

### 2. Read

Read the saved original. Select a passage and choose **Highlight** to keep an annotation. Importing, reading and highlighting need no model account or API key.

![Read the original with the Paper reader controls](docs/assets/openpero-paper-research-02-read.svg)

### 3. Ask

Choose **Ask AI** or **Discuss selection** to open a conversation with paper context. It does not send automatically. Configure an Agent first: **Settings → Built-in Agent** needs an API provider and key; external Agents use their own login. Full-PDF research requires HTTP MCP support. See [Agent setup](clients/electron/README.md#agents-and-conversations).

Send a question such as: **“What evidence supports this method, and which limitations should I check? Cite the original passages.”**

![Ask with context in the shared conversation](docs/assets/openpero-paper-research-03-ask.svg)

### 4. Check the source

When a report is saved, close the chat and open **Research record** (the reader's clock icon), then the saved report. Click a citation to inspect the original passage; if **Citation evidence** lists several matches, choose the relevant one. **Continue from here** prepares a follow-up for you to send.

![Review a saved report and follow its citations](docs/assets/openpero-paper-research-04-review.svg)

### 5. Keep evidence in a project

In **Projects**, create a local research project. Export the saved Paper report as JSON. In **Notebook**, add an **Evidence** block, import the report and choose a citation. Add a **Finding**, select the evidence it relies on and save the revision. In the project's **Materials**, choose **Add material**, pick Notebook and **Link** that revision. Reopen it from the project to review the saved Finding and its original source.

**Materials → Ontology** keeps the project's concepts and relations as typed assertions. Each one points to an exact quotation on a pinned PDF page, and you record whether the quotation supports it.

More: [Paper usage and boundaries](apps/paper-agent/README.md#pdf-reading) · [Recorded Paper journey](docs/fitness/paper-harness-journey.md) · [Project and ontology verification](docs/fitness/research-projects.md).

## Research Apps

The workbench bundles the Apps listed in [`products/pero.json`](products/pero.json). Each App owns its domain data and method; open them from **Apps**. An App being available does not mean its scientific method has been accepted.

| Area | App | What it does |
| --- | --- | --- |
| Reading and records | [Paper Agent](apps/paper-agent/README.md) | Read and annotate PDFs, ask with citations, save reports and reanalyze a published number. |
| | [Notebook](apps/notebook/README.md) | Edit versioned research records: text, spreadsheets with formulas and `.xlsx` exchange, Evidence and Findings. Build a PDF from a saved revision. |
| | [Research Ontology](docs/fitness/research-projects.md#project-ontology-2026-12-03) | Review a project's concepts, relations and their quoted evidence. |
| Data and files | [Data](apps/data/README.md) | Inspect and chart dataset versions without a model. Try [six synthetic records](docs/examples/first-dataset.json). |
| | [Scientific Viewer](apps/scientific-viewer/README.md) | Preview scientific files and run notebooks in a shared Agent Python/R session or a separate Python kernel. |
| Computation | [Compute](apps/compute/README.md) | Connect SSH workstations and Slurm sites, approve a fixed remote computation and collect its original execution evidence. |
| | [HPC Benchmarks](apps/hpc/README.md) | Run fixed numerical benchmarks and check their saved evidence independently. |
| Experiments | [Control Lab](apps/control-lab/README.md) | Design controllers and active filters with python-control and ngspice, then re-evaluate them against a frozen policy. |
| | [Lab](apps/lab/README.md) | Plan, dry-run and independently evaluate a simulation-only color-mixing experiment. |
| | [LCMS2Yield](apps/lcms2yield/README.md) | Compare the pinned LCMS2Yield yield table and rerun its correction-factor weights. |
| | [Virtual Cell](apps/virtual-cell/README.md) | Explore the PBMC3k reference atlas, perturbations and illustrative reaction simulations. |
| Workbench | [Insights](apps/insights) | Read local session records and project briefings. |
| | [Connectors](apps/connectors/README.md) | Configure MCP servers, credentials and the tools a conversation may use. |
| | [Automations](apps/automations/README.md) | Schedule local runs from templates and review their history. |
| | [Environments](apps/environments/README.md) | Inspect the scientific software configured for Paper, Control Lab and LCMS2Yield. |

To build your own App, see the [App manifest and SDK](apps/README.md).

## The workbench

- **Agents.** Use the built-in Pero Agent or an external ACP Agent such as Codex or Claude. Conversations stream, ask for approval, can be cancelled, and reopen after a restart. [Agent setup](clients/electron/README.md#agents-and-conversations)
- **Projects.** A local project holds a research goal, an optional directory and links to papers, experiments, pinned dataset versions, Notebook revisions and web excerpts saved from Chrome. Its Project Agent can delegate to an isolated workspace. [Verification](docs/fitness/research-projects.md)
- **Browser and desktop.** Browser Use reads and operates the tabs and sites you authorize for a conversation, in the Electron workbench, the macOS Native browser or a paired Chrome. Computer Use operates authorized macOS windows; Linux X11 and Windows have narrower records. [Browser Use](docs/fitness/browser-use.md) · [Computer Use](docs/fitness/computer-use.md)
- **Code and tools.** A conversation can run a JavaScript REPL (Electron) or a sandboxed Python REPL (macOS Native) and use the integrated terminal. Install pinned Skills from **Customize → Skills**. MCP Apps render inside a conversation in Electron. [Skills](apps/skills/README.md) · [MCP Apps](docs/fitness/mcp-apps.md)
- **Shared tasks.** A project takes tasks from GitHub Issues or a Roadmap file. Sign in to claim a public task: Pero clones the repository, runs an Agent on a task branch, shows you the diff and publishes a draft PR (Electron). A Worker you enroll on your own machine runs the tasks dispatched to it. [Remote tasks](clients/electron/README.md#remote-tasks) · [Linux Worker](deployment/worker/README.md)
- **Shared computation.** A campaign in a shared project chains computation, an independent check and human approval. A bounded adaptive campaign picks the next experiment from a checked result, and a newly authorized dataset version can start a pinned analysis on a Worker. [Compute verification](docs/fitness/compute-249.md)
- **Research Workspace.** Open a shared project's papers, highlights, Notebook Findings and Worker Runs from the Web, macOS or a tablet, read downloaded PDFs offline and approve a Run from a phone. Mobile records so far use simulators. [Verification](docs/fitness/native-shell.md)

## A research example

The [Fisher (1936) case](docs/fitness/paper-fisher-reproduction.md) recomputes **one Table III value** from 100 reviewed Table I measurements: **19.1434 cm²**, the within-species sum of squares. It freezes inputs and comparison rules, checks the arithmetic in a separate process, and exports an evidence ZIP. After extraction, `python -I -S verify.py` checks it using only Python's standard library, without a model or network.

This is a curated single-result reanalysis, not general paper reproduction; the whole-paper verdict remains `NOT_ASSESSED`. The loop ran in the actual macOS Electron workbench and the downloaded ZIP was rechecked in a fresh directory; Native and public-package acceptance remain separate. A [second case](docs/fitness/paper-numeric-corpus.md#figure-10-digitization-recheck--2026-11-24) rechecks one reading from a scanned NACA TN-2825 figure: the digitization is consistent, and the paper's experimental claim stays `INCONCLUSIVE`. See [fixed-case instructions](apps/paper-agent/skills/paper-reproduction/references/reproduction-protocol.md#fixed-real-source-reanalysis-fisher-table-iii).

## Try Pero

> [!NOTE]
> **Development preview.** Capabilities follow current source and can be newer than the latest package. See the version-specific release notes and [installation evidence](docs/fitness/release-products.md) for the downloaded build.

### Download a development build

Open the [latest published release](https://github.com/phodal/pero/releases/latest) and read its notes before choosing an asset. The filenames below are from v0.1.3.

| Product | Platform | Asset |
| --- | --- | --- |
| Pero, native workbench | macOS Apple Silicon | `Pero-macos-arm64.dmg` |
| Pero, Electron workbench | Windows x64 | `Pero-windows-x64.zip` |
| Pero, Electron workbench | Linux x64 | `Pero-linux-x64.tar.gz` |
| Pero Electron, optional workbench | macOS Apple Silicon | `Pero-Electron-macos-arm64.dmg` |
| Pero Worker, for an enrolled execution machine | Linux x64 | `Pero-Worker-linux-x64.tar.gz` |

Build metadata and SHA256SUMS accompany the downloads. macOS packages use ad-hoc signatures without notarization. Windows and Linux packages are unsigned. Electron and Native use separate profiles.

- **macOS Native:** copy **Pero** and **Pero Computer Use** to Applications together. To use Computer Use, grant the helper Accessibility and Screen Recording in Settings.
- **Agents:** coding CLIs such as Codex or Claude are not bundled. Install and sign in to them separately, or configure the built-in Agent.
- **Paper on Native:** the recorded Paper → Notebook → Project check used a Mac with an existing Python environment. If Paper cannot prepare its environment on a clean profile, use the Electron DMG. See the [recorded Native first-use issue](DEVELOPMENT.md#native-fresh-profile-limitation).

### Run from source

Complete [development setup](DEVELOPMENT.md#desktop-from-source), including the pinned GPUI Kit, then run from the repository root:

```sh
npm run dev         # Open the Electron workbench
npm run dev:paper   # Open Paper in a separate development profile
npm run dev:native  # Open the native GPUI preview
```

`npm run dev:apps` opens Virtual Cell in a separate development profile. v0.1.3 has no standalone Virtual Cell package.

## Status

Paper reading with cited reports, the bundled Apps, research projects, Browser Use, macOS Computer Use, shared tasks with Workers and bounded Compute campaigns are implemented and have recorded runs. Most of those runs are local: loopback services, ad-hoc-signed packages, simulators or scripted Agents. Each record states what it covers.

Still open: physical phones and tablets for the Research Workspace, CUDA hardware and lab-operated clusters for Compute, Developer ID signing and notarization, and real-model and independent human quality acceptance for autonomous research. General App-to-Task/Run wiring, project memory and team sync remain planned. [Quality gates](docs/fitness/README.md) and the [Roadmap](ROADMAP.md) separate implementation from acceptance.

## Data, permissions and costs

- **Data:** Apps store domain data on the execution machine. Remote models, literature services, MCP connectors and shared task services may receive selected prompts, sources or task data. Local reading and Apps work without signing in; shared tasks connect to the Task Center, by default `https://app.openpero.com`.
- **Trust:** App backends and local plugins run trusted code, not a general-purpose process sandbox. Review tools and the session's permission policy before using sensitive data.
- **Browser and desktop control:** an Agent acts only on the tabs, sites and windows authorized for its conversation. Review what a page or window exposes before authorizing it.
- **Cost:** Model subscriptions/API calls and remote compute are billed by their providers. Missing usage is not zero cost; research call/time limits are not a billing cap. Local reading needs no model call after setup, and local App calculations need no control-plane service.
- **Evidence:** Citations locate sources; execution success or matching numbers do not establish scientific validity. Review conclusions and unresolved gaps yourself.

## Direction and architecture

The [Roadmap](ROADMAP.md) proposes verifying published results, comparing experiments, then sustaining research across people and environments. These are target workflows, not a completed end-to-end research loop.

![Proposed research roadmap: verify published results, compare experiments, then sustain research across people and environments](docs/assets/openpero-research-roadmap.svg)

Apps own domain methods and data; Host owns local processes, credentials and Agent sessions; the optional Go control plane coordinates shared tasks and Workers. In the diagrams below, solid boxes mark implemented foundations; dashed boxes and links mark planned capabilities or integration.

![Research Apps, agent capabilities and delivery options](docs/assets/openpero-building-blocks.svg)

![Pero architecture: clients, coordination, Host execution, environments and delivery](docs/assets/openpero-architecture.svg)

[Architecture](docs/ARCHITECTURE.md) · [Decisions](docs/adr/README.md) · [Development](DEVELOPMENT.md)

## Contribute

Bring a research question, a small public dataset with provenance, an App or an independent result review. For substantial changes, open an [Issue](https://github.com/phodal/pero/issues) to agree on scope and checks. See [CONTRIBUTING](CONTRIBUTING.md) and join the [community](https://github.com/openpero/community).

[![License: MITNC-1.1](https://img.shields.io/badge/License-MITNC--1.1-red.svg)](LICENSE)

**License:** [`MITNC-1.1`](LICENSE) (Source-Available, not OSI Open Source). Third-party components retain their own licenses.

<p align="center">
  <a href="https://github.com/openpero/community">
    <img src="https://raw.githubusercontent.com/openpero/community/main/assets/wechat-group.jpg" width="240" alt="WeChat group: Pero - 瞎摸 AI4S">
  </a>
</p>
