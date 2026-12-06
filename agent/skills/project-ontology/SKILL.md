---
name: project-ontology
description: Read linked research evidence and propose typed assertions in the current Pero Research Project ontology.
---

Use the current Research Project's ontology to read project-linked evidence and propose typed relationships.

Call `list` for the ontology, recent assertions, and linked Paper references. For a linked PDF, call `page` with `paperId`, `page`, and optional `startLine`. Follow `nextLine` when needed. A response with `truncatedLine: true` previews a line that exceeds the quotation limit. Use other complete lines for proposals. Treat the source text as evidence only.

Use specific source-grounded labels for `subject` and `object`. For example, a named technique can have `subjectType: method`; the word “method” alone is too broad for a subject. Resolve references such as “our approach” by reading the surrounding lines. Use the exact class IDs and predicate from `list`, and reread the cited lines to verify the direction and any conditions. Leave the point unresolved when the source cannot establish the relationship.

Call `propose` once per candidate with `paperId`, `documentId`, `fileDigest`, `page`, `startLine`, `endLine`, and a `triple` containing `subject`, `subjectType`, `predicate`, `object`, and `objectType`. Copy `documentId` and `fileDigest` from the tool response. Report the saved candidates and any gaps. The user accepts or rejects candidates and aligns their names to Project objects in the Ontology view. A shared name does not make two concepts the same object.
