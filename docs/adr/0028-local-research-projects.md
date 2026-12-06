# Local research Projects and App-owned resources

Status: implemented in source, 2026-11-02. Runtime acceptance is recorded in
[research Projects verification](../fitness/research-projects.md).

Extends [local ROADMAP execution](0011-local-roadmap.md),
[workspace content tabs](0013-workspace-content-tabs.md) and
[App Use](0014-app-use.md).

## Context

Projects previously combined local workspace directories and optional shared
Cloud project identifiers. A project opened directly into its task list. Its
Sources page listed GitHub repositories; scientific records remained in their
individual Apps. A research question could not have an independent title or
collect related papers, reading studies and experiments without becoming a code
repository or Cloud task.

Point's project composition provides a useful direction: retain one identity
while assembling goals, context, work and evidence. This increment applies that
principle to local scientific work without importing another runtime or making
App records into Cloud Runs.

## Decision

`ResearchProject` in `pero-contracts` owns a stable caller-supplied ID, title,
research goal, optional workspace and `ProjectResourceRef` values. It validates
creation, editing and links as pure value operations. Renaming or moving a
research project does not change its identity. Two questions may use the same
local directory.

`WorkbenchPreferences.research_projects` persists through the existing
runtime-owned settings workflow. The field defaults to an empty list for older
profiles. There is no separate renderer storage, project database or background
sync process.

The workbench overlays saved research projects on the existing directory/shared
catalog. A saved project's key is `research:<id>`. If its directory belongs to an
existing shared project, it retains that association and the known checkout
aliases. Unrelated local and Cloud entries remain available. Creating or linking
resources to an existing directory upgrades that entry; ordinary directory
navigation remains supported.

Project details open an Overview before the existing Tasks, Sources, Execution
and Settings views. Overview presents the research goal and linked objects.
Creating a project does not require login, a directory or an Agent. When supplied,
a directory is persisted only after the existing Host workspace command resolves
its canonical path. An optional
directory continues to support the existing local ROADMAP and ACP workflow.

The first supported links are:

- Paper App: saved papers and frozen reading studies.
- Control Lab and Lab: existing experiment records.

`ProjectResourceCatalog` contains public observations acquired through the
existing Host-owned App backend boundary. The parent UI displays summaries and
opens the owning App using its location; it does not read backend files or
invent substitute scientific state. Resource content stays with the App. A link
contains only App, kind, object ID and observed revision. Relinking the same
object updates its revision; unlinking changes only the project association.

For papers, a revision is the content digest. Other catalog revisions fingerprint
the observed summary fields, including recorded state when available. They are
not immutable snapshots of a complete experiment, all outputs or its numerical
evidence. If the current observed revision differs, the old reference stays
until the user explicitly updates it. Missing objects and failed catalog reads
remain visible with recovery actions. Recorded check verdicts remain separate
from execution status, so completed execution can still display a failed check.

## Boundaries

The Project is an organizing context, not an execution engine. App backends keep
scientific input validation, studies, experiment specifications, trials,
observations and reports. Host/ACP keep Agent sessions, permissions and
cancellation; existing Cloud tasks and Workers keep their current owners.

A link grants no new App permission, starts no computation and copies no source
document. The Project neither reinterprets an experiment's state as scientific
acceptance nor treats a reading report as an executed experiment. Simulations,
recorded outputs, verification and scientific conclusions retain the owning
App's distinctions.

This increment does not add shared research-project synchronization, cross-App
experiment scheduling, automatic evidence promotion, full result-version
storage or a universal scientific verification policy. Those require their own
concrete contracts and acceptance evidence.

## Project Agent — 2026-11-14

A saved ResearchProject can bind one primary Agent and its delegated ACP
conversations. `ProjectSessionBinding` lives in the original `session_created`
journal entry. Goal and resource references still belong to the saved project;
session identity, messages, approvals, tool evidence and cancellation still
belong to Host/ACP. Execution status is projected by the existing App Agent
transcript owner, rather than stored as a second project task state machine.

The primary receives frozen project context and the `project_work` MCP tool.
Delegation starts an ordinary independent ACP session with a retained workspace,
returns its exact thread identity, and lets the primary inspect original
receipts or send follow-ups and cancellation. Repository children use detached
Git worktrees so their existing workspace leases can coexist with the primary
turn. Changes are available for inspection in that workspace; no implicit merge
or promotion to a shared Task/Run takes place.

Delegation inherits the primary's acknowledged permission setting through the
existing ACP configuration owner before the child's first prompt. An
incompatible Agent policy fails visibly instead of falling back to its default.
Model-facing evidence contains bounded original tool receipts, including tool
IDs, observed status and output excerpts. Child narrative remains reported
evidence; it is not independent verification.

Saved research projects open the Project Agent conversation centrally, using
the existing ChatPanel and its single composer, approvals and cancellation.
Primary and child conversations appear in the global sidebar. The right
context uses existing Project resource links and the retained conversation
artifact/Viewer owners. An explicit evidence-summary request returns to the
primary conversation. Bound empty sessions cannot retarget or replace their
original identity through ordinary new-conversation controls. After restart, journal replay
restores membership. Continuing explicitly loads the acknowledged original ACP
session; unsupported or unavailable loads fail visibly, without substituting a
new session. Interrupted execution is not automatically retried.

Implementation scope and limitations are tracked in
[the Project Agent task record](../exec-plans/2026-11-14-project-agent.md), with
observed verification in the existing research-project record.

## Project work briefs

Overview puts the saved research goal above recent progress and items to
verify. The existing React Insights App renders those sections on the same
surface in Electron and Native. A missing goal has one add action. Progress
uses the saved brief's changes and reported completions. Items to verify
show its watch items, risks and decisions, with links to existing sources.
The Host selects the Project's Agent conversations and ordinary conversations
whose workspace belongs to a single Project. A checkout shared by multiple
Projects cannot by itself assign a conversation to one of them.

Generate brief uses the saved research goal as context. It starts an App
session on explicit request and freezes the Project ID in the existing
binding. The same binding selects the latest readable brief after reopening
or restarting. Existing brief links open their original publication from
the session journal.

## Project materials

Materials shows App references and reviewed web excerpts in one list with
type filters. Clicking a linked record opens its owner. Clicking a web
excerpt opens the saved content in the project, with the collection reason
and research question. The capture's local or shared scope follows the
existing source destination. The Add material picker links existing App
records or shows how to save from Chrome.

## Project ontology

Materials opens the ontology for the selected Research Project. The local
profile stores assertions and review decisions by stable Project ID. The
ontology MVP uses a shared v1 schema of concept types and directed relations.
Projects can open the schema and review saved assertions with Paper disabled.

The primary Project Agent can propose typed assertions through its scoped
MCP tool. Paper resolves the Project's linked revision and returns the exact
saved PDF page and line range. Each assertion includes the original quote and
the PDF identity for reopening the evidence. The Project records acceptance
or rejection. Paper remains the owner of the original document and reader.

### Object identity and review log

An assertion names its concepts by label. A label identifies nothing: two
Datasets called "Measurements" stay two things until a person aligns them.
An ontology object has a Host-generated `obj-` ID, a display name and an
optional owner `ProjectResourceRef`. The owner's App, kind and ID give the
stable identity. Its revision is the version frozen at alignment, so a newer
Data version never changes an object. An end of an assertion is verified when
a review record links it to an object. Otherwise the page reports a same-name
candidate or an unaligned name, and it offers "merge into existing" or
"create new". Nothing merges by name. An unaligned name is its concept type
and its label exactly as saved. One rule uses that key both to group
references on one page and graph node and to mark an object as a same-name
candidate, so "MEASUREMENTS" or "Measurements " is a different name from
"Measurements". The merge choice still lists every object of the type.

Review decisions and identity links form one append-only log per Project.
Each record holds the action, the local profile, the time and a required
reason. One fold derives the current decision and links: an assertion is
accepted or rejected once, a revert appends a record, and an unlink precedes
a new link. Repeating the current decision, as a double click or a retry
does, succeeds and appends nothing; a different decision needs a revert.
Every write passes the fold's own transition step, so Pero never saves a
record the fold cannot apply. A record in an edited or damaged file that
names an unknown assertion or object, links an object of another concept
type, or makes an impossible transition changes no state. The fold reports
it by log position. The view lists these records, the App shows a warning
and the object page marks each one in its history. Saving keeps them in the
file. A file that does not parse is reported as an error and is never
rewritten. Assertions are never rewritten. An object's page history keeps
every record of each assertion the fold ever linked to it, so an unlink does
not hide the decisions made while the assertion was linked. A link or unlink
appears only on the page of the object or name it changed. A v1 file keeps its `decision`
field as the seed of that fold, and its labels read as unaligned names.

The object page reads owner attributes from the owner App only while the
Project links that owner. Another Project's object is reported the same as a
missing one. Only the Research Ontology App origin can review or align; the
Project Agent still only proposes assertions.
