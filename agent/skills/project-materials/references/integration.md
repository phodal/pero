# Project material intake

## Pasted text and selected text

The primary Agent asks how to use material when the user provides it without a request. An explicit request to organize or save it calls `project_materials_save_note` with a stable request ID, a short exact quote, and a structured draft. Host finds the original message or selected text in the bound conversation. Notebook stores the draft and verbatim source in revision 1. The Project links that revision and receives its location and source digest.

If the Notebook save succeeds but the association fails, the receipt says `association_pending` and still includes the saved revision link. Retry with the same draft and request ID. Notebook reuses the original revision, and Host retries the association. This path uses the project's existing local storage and Notebook's existing enable and environment settings.

## GitHub intake available in the Project Agent

The primary Project Agent advertises `project_materials` under the existing `pero-project` MCP server. `ingest` accepts one public GitHub repository URL. `list` and `read` reopen captured materials in the current Project. `status` reads the Automation receipt in that Project. The server derives the Project from the authenticated primary conversation.

Paper's public read transport observes the README at a resolved commit, a cited DOI or arXiv HTML page when available, and a documentation page linked by the repository. Project Materials stores the readable snapshots and the repository's typed links to their saved versions. This path captures the paper's HTML as project evidence. Paper's library and PDF acquisition remain separate actions.

The intake automatically submits an exact-input Automation request after saving. Its Agent selects from passages cut out of the saved material, and the Host resolves the selected passage, stores the source digest and byte range, and proposes the assertion for human review. An invalid candidate stays in the run's rejected list. The same observed revision reuses its receipt.

## Interface plan

The Project Agent takes an explicit request such as “整理这个链接，放到当前项目并关联论文”. A configured Automation rule can take the same workflow from a permitted incoming source. The project association comes from the authenticated primary conversation or the rule's project binding. The source payload supplies evidence.

| Capability | Use and return | Existing owner and gap |
| --- | --- | --- |
| `resolve_source` | Read one selected chat input or URL. Return a source observation with exact identity or observed revision, accessible text and scope, an evidence locator, and a status such as metadata only or inaccessible. | Composer already snapshots selected text. Reuse Paper acquisition and reviewed Chrome captures. Add a Project Agent route for authorized GitHub object reads and public webpage captures, and route eligible Paper links to Paper. The GitHub task connector already ingests issues and ROADMAP for its own workflow. |
| `save_source` and `list/read` | Save or reopen a source under its owner, with a stable reference and receipt carrying project association and exact revision or digest. Accept a Host-resolved observation. | Project Sources already saves and reads reviewed web excerpts. Paper owns its saved papers. Expose those paths through the bound Project, add a typed path for text and GitHub observations, and return the owner navigation link. A Paper that's already available should link to its saved revision. |
| `link_materials` | Save a source-to-source relation with both versioned endpoints and a supporting locator. Examples include a README that cites a paper or a project tutorial that documents a repository's method. | A project resource link currently associates one resource with a Project. It does not express a relationship between materials. Add this operation only for explicit, source-supported relations. Keep uncertain associations in the analysis or review results. |
| `project_ontology.propose` | Propose a typed scientific relationship with evidence; return the assertion ID and review state. | The current tool reads linked PDF page ranges and stores reviewable assertions. Saved project materials use a source revision and byte range; the Host resolves and quotes that fragment. Text, issue, and Notebook intake still need their own locators. Keep the existing schema and review owner. |

A DOI, repository object, or canonical page address locates a source. A version or digest pins what the analysis read. For mutable text, retain the inspected snapshot and its scope. Two sources can cross-reference the same work while retaining their own identities and versions. When a source cannot be read, the URL and status can be saved for follow-up without attaching a conclusion to it.

## Automation

For automatic intake, the user enables a rule for a project, a source channel and an action such as saving links sent to a project inbox. Ordinary conversation URLs stay conversational unless the user asks to save them or that specific input channel is covered by a rule. Existing permissions still govern private pages and Paper acquisition.

1. Save the original or the permitted excerpt through its owner. On successful durable save, hand off an event carrying the project, source identity, revision and digest. The same source revision has a stable event identity across retry. A genuinely new revision can trigger another run.
2. Reuse local Automation's exact-input admission and run tracking. Add a project-bound material analysis action with access to the saved source, project materials, note save and proposal actions it needs. The generic `agent` Automation launches with `app_use: false` and has no Project Agent tool binding.
3. Analyze why the material matters, find supported material links, and submit source-backed ontology candidates. A run may finish with no candidates. A failed analysis keeps sources and earlier assertions accessible. The user reviews scientific assertions and identity alignments in the existing Ontology view.
4. Record the material and analysis outcomes separately. A retry for a source that was already saved resumes analysis of that revision. Publishing analysis outputs does not re-trigger intake on those outputs. A new upstream revision can prompt a comparison and review of affected links while old citations remain resolvable.

Implementation anchors: [Project Agent broker](../../../../crates/pero-host/src/project_tools.rs), [Project Sources operations](../../../../crates/pero-host/src/project_sources.rs), [Paper import workflow](../../../../apps/paper-agent/skills/research-resource-import/SKILL.md), [Notebook project association](../../../../crates/pero-host/src/notebook_projects.rs), [Automation contract](../../../../protocol/automation.tsp), [Automation Agent admission](../../../../crates/pero-host/src/automation_agent.rs), and [Ontology evidence](../../../../crates/pero-contracts/src/project_ontology.rs).

## Acceptance example with public sources

Starting with just the PyBaMM GitHub URL, the README's citation gives DOI `10.5334/jors.309` and the README links to PyBaMM's documentation. The README establishes that the repository cites the paper. The article's architecture section describes symbolic expression trees and the processing pipeline. Tutorial 1 separately shows selection of the DFN model, creation of a simulation, and a one-hour solve using the default settings. The tutorial links back to the notebook at tag `pybamm-v26.11.0.1`. [GitHub README](https://github.com/pybamm-team/PyBaMM/blob/main/README.md) · [Paper full text](https://reference-global.com/article/10.5334/jors.309?tab=article) · [Tutorial](https://docs.pybamm.org/en/stable/source/examples/notebooks/getting_started/tutorial-1-how-to-run-a-model.html) · [Tagged notebook](https://github.com/pybamm-team/PyBaMM/blob/pybamm-v26.11.0.1/docs/source/examples/notebooks/getting_started/tutorial-1-how-to-run-a-model.ipynb)

- Save three materials with their actual observed identities and link the repository to the DOI and the tutorial. The paper names release `v0.2.4` in its software availability section. Keep that release reference distinct from the repository and tutorial observations. [GitHub release](https://github.com/pybamm-team/PyBaMM/releases/tag/v0.2.4)
- Once the paper PDF is saved and linked, read the exact lines on page 2 under Implementation and Architecture and try the ontology candidate **PyBaMM battery simulation method → uses → symbolic expression tree representation**, with both concepts typed as methods. The association and evidence can be reviewed without running the tutorial. Keep any measured result unresolved until a real Run and its inputs are available. [Paper PDF, page 2](https://ora.ox.ac.uk/objects/uuid%3A862a4fdb-7b85-4ed9-bbaf-686055fc966a/download_file?safe_filename=Sulzer_et_al_2021_Python_battery_mathematical.pdf&type_of_work=Journal+article#page=2)
- Run the same intake from an enabled local Automation rule, replay the same source event, and reopen the material after restart. Expect one saved source per observed revision and one candidate for a repeated submission from the same evidence. Introduce a changed webpage snapshot and verify the previous citation still opens. Deny or remove access to one source and verify the others remain visible with their observed scope.

The source reading for this example was checked against the public pages. The save, replay, and review steps are product acceptance conditions for the proposed integration.
