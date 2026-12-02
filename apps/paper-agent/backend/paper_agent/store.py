"""App-local immutable documents. Host owns processes and session execution.

Behavior ported from Point Paper Agent (Apache-2.0, Point contributors).
"""
from dataclasses import dataclass, replace
import json
import os
import stat
from pathlib import Path
import tempfile
import threading

from .model import ID, Invalid, PaperSnapshot, ResearchInput, ConversationTurn, RetrievalSnapshot, canonical, digest, text
from .reports import ResearchReport
from .matrix_edits import MatrixRevision
from .discovery import DiscoveryBatch, SavedDiscovery
from .pdf import PdfDocument, PdfAnnotation
from .reading_matrix import ReadingCell
from .retrieval import METHOD, SearchQuery, SourceVersion, chunks, terms
from .research import ResearchPlan, RetrievalBatch, QueryProposal, EvidenceSelection
from .search_index import SearchIndex
from .context_file import ContextFile, ContextSelection, ContextRead
from .passage_reading import PassageReading
from .research_resources import ArxivPaper
from .studies import ResearchStudy, ResearchStep, StudyCommand, StudyContinuation


@dataclass(frozen=True)
class SavedReport:
    id: str
    report: ResearchReport
    input_digest: str
    created_at: str
    session_id: str | None = None
    provenance: str = "user-imported"

    @classmethod
    def create(cls, report, intent, now, session_id=None, provenance=None):
        origin = provenance or ("client-reported" if session_id else "user-imported")
        binding = dict(provenance=origin, sessionId=session_id) if session_id else dict(provenance=origin)
        input_digest = "sha256:" + digest(intent.to_dict(False))
        identity = digest({**report.to_dict(), "binding": binding, "inputDigest": input_digest})
        return cls(identity, report, input_digest, now, session_id, origin)

    def to_dict(self):
        return {**self.report.to_dict(), "id": self.id, "inputDigest": self.input_digest, "createdAt": self.created_at,
                "binding": dict(provenance=self.provenance, sessionId=self.session_id) if self.session_id else dict(provenance=self.provenance)}


class ResearchStore:
    def __init__(self, root, embedder=None):
        self.root = Path(root).resolve() / "research-v1"
        self.lock = threading.RLock()
        self.embedder = embedder
        from .research_imports import ResearchImports
        self.imports = ResearchImports(self)
        from .pdf_downloads import PdfDownloads
        self.pdf_downloads = PdfDownloads(self)
        from .source_downloads import SourceDownloads
        self.source_downloads = SourceDownloads(self)
        from .pcgym_app import PcgymApp
        self.pcgym = PcgymApp(self)

    def _read(self, kind, identity):
        if not isinstance(identity, str) or not ID.fullmatch(identity):
            raise Invalid("Invalid research record reference")
        try:
            return json.loads((self.root / kind / (identity + ".json")).read_text("utf-8"))
        except FileNotFoundError as error:
            raise Invalid("Research record not found", 404) from error

    def _list(self, kind):
        directory = self.root / kind
        if not directory.exists():
            return []
        names = sorted(path.stem for path in directory.glob("*.json") if ID.fullmatch(path.stem))
        if len(names) > 200:
            raise Invalid("Research library exceeds the 200-record limit", 413)
        return names

    def _write(self, kind, identity, value):
        with self.lock:
            directory = self.root / kind
            directory.mkdir(parents=True, exist_ok=True)
            target = directory / (identity + ".json")
            if target.exists():
                if self._read(kind, identity) != value:
                    raise Invalid("Immutable research document conflict", 409)
                return
            if len(self._list(kind)) >= 200:
                raise Invalid("Research library reached the 200-record limit", 413)
            descriptor, name = tempfile.mkstemp(dir=directory, prefix=".research-")
            try:
                with os.fdopen(descriptor, "wb") as output:
                    output.write(canonical(value))
                    output.flush()
                    os.fsync(output.fileno())
                os.replace(name, target)
            finally:
                if os.path.exists(name):
                    os.unlink(name)

    def save_context(self, selection: ContextSelection):
        self.paper(selection.paper_id)
        if selection.document_id:
            if selection.tex_preview_id:
                from .tex_preview import TexPreviews
                from .pdf_files import PdfFiles
                previews = TexPreviews(self, PdfFiles())
                preview = previews.record(selection.tex_preview_id)
                previews.file(preview.id)
                document = preview.document
            else:
                document = self.pdf(selection.document_id)
            if document.paper_id != selection.paper_id:
                raise Invalid('Context PDF does not belong to the source')
            document.page(selection.page)
            if selection.anchor:
                selection.anchor.check(document, selection.content)
        identity = selection.id
        path = (self.root / 'context-files' / (identity + '.txt')).resolve()
        data = selection.content.encode('utf-8')
        record = ContextFile(identity, str(path), digest(data), selection.paper_id,
                             selection.document_id, selection.page, selection.anchor, selection.tex_preview_id)
        with self.lock:
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists():
                path.write_bytes(data)
            self._write('contexts', record.id, record.to_dict())
        return record

    def context_file(self, request):
        if not request.context_id:
            return None
        return self.stored_context(request.context_id).for_sources(request.paper_ids)

    def stored_context(self, identity):
        return ContextFile.from_record(self._read('contexts', identity))

    def read_context(self, record: ContextFile, reading: ContextRead):
        data = Path(record.path).read_bytes()
        if digest(data) != record.content_digest:
            raise Invalid('Context file integrity check failed')
        return dict(contextFile=record.to_dict(), **reading.observation(data.decode('utf-8')))

    def paper(self, identity):
        return PaperSnapshot.from_record(self._read("papers", identity))

    def pdf(self, identity):
        return PdfDocument.from_record(self._read('pdfs', identity))

    def bind_shared_project(self, project):
        self._write('shared-owner', digest('shared-paper-project'), {'project': project})

    def pdf_with_digest(self, revision):
        for identity in self._list('pdfs'):
            document = self.pdf(identity)
            if document.file_digest == revision:
                return document
        return None

    def paper_pdf(self, paper_id):
        self.paper(paper_id)
        documents = [self.pdf(i) for i in self._list('pdfs')]
        return max((doc for doc in documents if doc.paper_id == paper_id), key=lambda doc: (doc.created_at, doc.id), default=None)

    def pdf_bytes(self, document):
        return (self.root / 'pdf-files' / (document.file_digest + '.pdf')).read_bytes()

    def pdf_available(self, file_digest, size):
        directory = self.root / 'pdf-files'
        path = directory / (file_digest + '.pdf')
        try:
            return (not directory.is_symlink() and not path.is_symlink() and path.is_file()
                    and path.stat().st_size == size and digest(path.read_bytes()) == file_digest)
        except OSError:
            return False

    def save_pdf(self, document, data):
        directory = self.root / 'pdf-files'
        if digest(data) != document.file_digest:
            raise Invalid('PDF bytes do not match the original SHA-256', 409)
        if directory.is_symlink():
            raise Invalid('PDF cache directory must not be a symbolic link', 409)
        directory.mkdir(parents=True, exist_ok=True)
        target = directory / (document.file_digest + '.pdf')
        with self.lock:
            if not self.pdf_available(document.file_digest, len(data)):
                descriptor, name = tempfile.mkstemp(dir=directory)
                try:
                    with os.fdopen(descriptor, 'wb') as output:
                        output.write(data)
                    os.replace(name, target)
                finally:
                    if os.path.exists(name):
                        os.unlink(name)
            try:
                return self.pdf(document.id)
            except Invalid as error:
                if error.status != 404:
                    raise
            self._write('pdfs', document.id, document.to_record())
        return document

    def annotations(self, document_id):
        items = [self.annotation(i) for i in self._list('annotations')]
        return sorted((item for item in items if item.document_id == document_id), key=lambda item: (item.page, item.created_at))

    def annotation(self, identity):
        return PdfAnnotation.from_record(self._read('annotations', identity))

    def save_annotation(self, annotation, image=None):
        with self.lock:
            try:
                return self.annotation(annotation.id)
            except Invalid as error:
                if error.status != 404:
                    raise
            if image is not None:
                directory = self.root / 'pdf-images'
                directory.mkdir(parents=True, exist_ok=True)
                (directory / (annotation.id + '.png')).write_bytes(image)
            self._write('annotations', annotation.id, annotation.to_dict())
        return annotation

    def annotation_image(self, identity):
        annotation = self.annotation(identity)
        if annotation.kind != 'figure':
            raise Invalid('This annotation has no image', 404)
        return (self.root / 'pdf-images' / (annotation.id + '.png')).read_bytes()

    def reading_matrix(self):
        cells = [ReadingCell.from_record(self._read('reading-cells', i)) for i in self._list('reading-cells')]
        cells.sort(key=lambda cell: (cell.created_at, cell.id))
        return [dict(**cell.to_dict(), annotation=self.annotation(cell.annotation_id).to_dict()) for cell in cells]

    def add_reading_cell(self, annotation_id, column, now):
        cell = ReadingCell.create(self.annotation(annotation_id), column, now)
        with self.lock:
            try:
                return ReadingCell.from_record(self._read('reading-cells', cell.id))
            except Invalid as error:
                if error.status != 404:
                    raise
            self._write('reading-cells', cell.id, cell.to_dict())
        return cell

    def intent(self, identity):
        return ResearchInput.from_record(self._read("intents", identity))

    def report(self, identity):
        value = self._read("reports", identity)
        intent = self.intent(value["intentId"])
        report = ResearchReport.parse(value, intent)
        binding = value.get("binding", {})
        result = SavedReport.create(report, intent, value["createdAt"], binding.get("sessionId"), binding.get("provenance"))
        if result.id != value.get("id") or result.input_digest != value.get("inputDigest"):
            raise Invalid("Stored report integrity check failed")
        return result

    def library(self):
        # A cheap Save affordance, not an integrity or evidence verdict. Keep
        # original-byte hashing at the actual acquisition/export boundary.
        documents = sorted((self.pdf(i) for i in self._list('pdfs')), key=lambda doc: (doc.created_at, doc.id))
        latest = {document.paper_id: document for document in documents}
        cached = set()
        directory = self.root / 'pdf-files'
        if not directory.is_symlink():
            for paper_id, document in latest.items():
                try:
                    info = (directory / (document.file_digest + '.pdf')).lstat()
                except OSError:
                    continue
                if stat.S_ISREG(info.st_mode) and info.st_size > 0:
                    cached.add(paper_id)
        snapshots = {identity: self.paper(identity) for identity in self._list('papers')}
        associated = {(doc.file_digest, doc.source_url) for identity, doc in latest.items()
                      if identity in cached and identity in snapshots and snapshots[identity].source != 'local-pdf'}
        acquisition_copies = set()
        for identity in self._list('pdf-downloads'):
            receipt = self.pdf_downloads._read(identity).receipt
            if receipt and (receipt.fileDigest, receipt.requestUrl) in associated:
                acquisition_copies.add(receipt.paperId)
        # Keep receipt-owned snapshots addressable for citations and imports, but
        # show their explicitly associated original paper once in the Library.
        papers = [dict(ArxivPaper.reading_view(paper, False), hasSavedText=bool(paper.content.strip()),
                       hasCachedPdf=identity in cached, hasSearchablePdf=identity in cached and latest[identity].has_selectable_text)
                  for identity, paper in snapshots.items()
                  if identity not in acquisition_copies or paper.source != 'local-pdf']
        intents = []
        for identity in self._list("intents"):
            intent = self.intent(identity)
            intents.append(dict(id=intent.id, question=intent.question, paperIds=[paper.id for paper in intent.papers],
                                verifyCode=intent.verify_code, createdAt=intent.created_at))
        reports = []
        for identity in self._list("reports"):
            saved = self.report(identity)
            reports.append(dict(id=saved.id, intentId=saved.report.intent_id, title=saved.report.title,
                                acceptance="unverified", createdAt=saved.created_at))
        discoveries = [self.discovery(i) for i in self._list('discoveries')]
        discoveries.sort(key=lambda batch: batch.fetched_at, reverse=True)
        favorites = [self.favorite(i).to_dict() for i in self._list('favorites')]
        return dict(papers=papers, intents=intents, reports=reports, favorites=favorites,
                    bundles=[b.to_dict() for b in self.imports.bundles()],
                    studies=[self.study(i).summary() for i in self._list('studies')], matrixCount=len(self._list('reading-cells')),
                    discoveries=[dict(id=b.id, seedId=b.seed_id, seedTitle=b.seed_title, relation=b.relation,
                                      page=b.page, fetchedAt=b.fetched_at) for b in discoveries])

    def discovery(self, identity):
        return DiscoveryBatch.from_record(self._read('discoveries', identity))

    def save_discovery(self, batch):
        self._write('discoveries', batch.id, batch.to_dict())
        return batch

    def favorite(self, identity):
        value = self._read('favorites', identity)
        batch = self.discovery(value.get('batchId'))
        result = SavedDiscovery(batch, batch.paper(value.get('paper', {}).get('id')))
        if result.id != value.get('id'):
            raise Invalid('Stored favorite integrity check failed')
        return result

    def save_favorite(self, batch_id, work_id):
        batch = self.discovery(batch_id)
        result = SavedDiscovery(batch, batch.paper(work_id))
        with self.lock:
            try:
                return self.favorite(result.id)
            except Invalid as error:
                if error.status != 404:
                    raise
            self._write('favorites', result.id, result.to_dict())
        return result

    def import_pdf(self, upload, files, now):
        with self.lock:
            document = self.pdf_with_digest(upload.file_digest)
            if document is not None:
                return self.paper(document.paper_id)
            paper, document = files.import_local(upload, now)
            return self.import_prepared_pdf(paper, document, upload.data)

    def import_prepared_pdf(self, paper, document, data):
        with self.lock:
            for identity in self._list('pdfs'):
                saved = self.pdf(identity)
                if saved.file_digest == document.file_digest:
                    try:
                        existing = self.paper(saved.paper_id)
                    except Invalid as error:
                        if error.status != 404:
                            raise
                        # A crash between the two immutable writes is repairable.
                        continue
                    # A work snapshot may point at newer PDFs later. Only a
                    # bytes-addressed snapshot is stable for the imported version.
                    if existing.source == 'local-pdf' and existing.source_id == document.file_digest:
                        self.save_pdf(saved, data)  # Restore missing bytes without replacing the version.
                        return existing
            paths = (self.root / 'pdfs' / (document.id + '.json'),
                     self.root / 'papers' / (paper.id + '.json'),
                     self.root / 'pdf-files' / (document.file_digest + '.pdf'))
            created = tuple(path for path in paths if not path.exists())
            try:
                self.save_pdf(document, data)
                self.save_paper(paper)
            except Exception:
                # Roll back only this import's new files; shared bytes and older
                # citations stay untouched. Crash orphans are retried above.
                for path in created:
                    path.unlink(missing_ok=True)
                raise
            return paper

    def save_paper(self, paper):
        with self.lock:
            try:
                return self.paper(paper.id)
            except Invalid as error:
                if error.status != 404:
                    raise
            self._write("papers", paper.id, paper.to_record())
            return paper

    def search(self, query: SearchQuery):
        with self.lock, SearchIndex(self.root / 'search-v1.sqlite3', self.embedder) as index:
            paper_ids, pdf_ids = self._list('papers'), self._list('pdfs')
            # JSON is authoritative. Index only new immutable versions; removing
            # a source also removes its derived search rows on the next query.
            current = set(paper_ids) | set(pdf_ids)
            index.retain({s.id for s in index.sources() if s.id in current and s.paper_id in paper_ids})
            indexed = {source.id for source in index.sources()}
            for identity in paper_ids:
                if identity not in indexed:
                    paper = self.paper(identity)
                    index.replace(SourceVersion.of(paper), chunks(paper))
            for identity in pdf_ids:
                if identity not in indexed:
                    document = self.pdf(identity)
                    if document.paper_id in paper_ids:
                        paper = self.paper(document.paper_id)
                        index.replace(SourceVersion.of(paper, document), chunks(paper, document))
            return index.search(query)

    def conversation(self, request):
        turns, parent = [], request.parent_intent_id
        reports = tuple(self.report(i) for i in self._list('reports')) if parent else ()
        while parent and len(turns) < 3:
            intent = self.intent(parent)
            candidates = [r for r in reports if r.report.intent_id == parent]
            latest = max(candidates, key=lambda r: (r.created_at, r.id)) if candidates else None
            answer = '\n\n'.join(section.content for section in latest.report.sections)[:1500] if latest else ''
            if latest and latest.report.matrix:
                matrix = latest.report.matrix
                revisions = self.matrix_revisions(latest.id)
                for revision in revisions:
                    matrix = revision.apply(matrix)
                label = 'Matrix (manually corrected)' if revisions else 'Matrix (Agent output)'
                values = [dict(column=c.column_id, value=c.value, status=c.status) for c in matrix.cells]
                answer += '\n' + label + ': ' + json.dumps(values, ensure_ascii=False)[:1000]
            turns.append(ConversationTurn(intent.id, intent.question[:1000], answer, intent.context_file))
            parent = intent.parent_intent_id
        return tuple(reversed(turns))

    def research_plan(self, request, now):
        with self.lock:
            papers = tuple(self.paper(i) for i in request.paper_ids)
            documents = tuple(self.paper_pdf(p.id) for p in papers)
            if not request.full_text or any(d is None for d in documents):
                raise Invalid('Model-assisted retrieval needs saved PDFs for the selected papers')
            plan = ResearchPlan(request, papers, self.conversation(request),
                                tuple(SourceVersion.of(p, d) for p, d in zip(papers, documents)), now, self.context_file(request))
            self._write('research-plans', plan.id, plan.to_dict())
            return plan

    def create_study(self, request, now):
        with self.lock:
            identity = digest(request.request_id.encode('utf-8'))
            if identity in self._list('studies'):
                existing = self.study(identity)
                if existing.request != request:
                    raise Invalid('The Host request ID is already bound to different research input', 409)
                return existing
            papers = tuple(self.paper(i) for i in request.paper_ids)
            documents = tuple(self.paper_pdf(p.id) for p in papers)
            parent = self.intent(request.parent_intent_id) if request.parent_intent_id else None
            study = ResearchStudy.create(request, papers, documents, self.conversation(request), now, parent, self.context_file(request))
            self._write('studies', study.id, study.to_record())
            return study

    def study(self, identity):
        study = ResearchStudy.from_record(self._read('studies', identity))
        step_kind = 'study-steps/' + identity
        steps = [self._read(step_kind, i) for i in self._list(step_kind)]
        for value in sorted((s for s in steps if s['studyId'] == identity), key=lambda s: s['number']):
            study = study.append(ResearchStep.from_record(value, study))
        continuation_kind = 'study-continuations/' + identity
        continuations = [StudyContinuation.from_record(self._read(continuation_kind, i))
                         for i in self._list(continuation_kind)]
        return replace(study, continuations=tuple(sorted((c for c in continuations if c.study_id == identity),
                                                        key=lambda c: c.number)))

    def study_view(self, identity):
        study = self.study(identity)
        result = study.to_dict()
        if study.report_id:
            result.update(intent=self.intent(study.id).to_dict(), report=self.report(study.report_id).to_dict())
        return result

    def continue_study(self, identity, request_id, now):
        with self.lock:
            study = self.study(identity)
            continuation = study.continue_with(request_id, now)
            self._write('study-continuations/' + identity, continuation.id, continuation.to_dict())
            return self.study_view(identity)

    def study_step(self, value, now):
        with self.lock:
            study = self.study(value.get('studyId'))
            command = StudyCommand.parse(value, study)
            if command.action == 'context':
                return dict(**study.compact(), observation=self.read_context(command.context_file, command.context_read))
            if command.action == 'recall':
                passage = command.passage
                return dict(**study.compact(), observation=dict(passages=[PassageReading(passage).to_dict()],
                    locator=dict(paperId=passage.paper_id, documentId=passage.document_id,
                                 fileDigest=passage.file_digest, page=passage.page,
                                 start=passage.start, end=passage.start + len(passage.content))))
            common = dict(study_id=study.id, number=len(study.steps) + 1, action=command.action, created_at=now)
            if command.action == 'read':
                step = ResearchStep.read(study, command, self.pdf(command.source.document_id), now)
            elif command.action == 'search':
                with SearchIndex(self.root / 'study-search' / (study.id + '.sqlite3'), self.embedder) as index:
                    indexed = {s.id for s in index.sources()}
                    for paper, source in zip(study.papers, study.sources):
                        if source.document_id not in indexed:
                            document = self.pdf(source.document_id)
                            index.replace(SourceVersion.of(paper, document), chunks(paper, document))
                    found = index.search(SearchQuery(command.query,
                        (command.source.paper_id,) if command.source else study.request.paper_ids, pdf_only=True))
                step = ResearchStep(**common, paper_id=command.source.paper_id if command.source else None,
                    query=command.query, passages=tuple(hit.chunk.pdf_passage() for hit in found.hits),
                    total_matches=found.total_matches)
            elif command.action == 'note':
                step = ResearchStep(**common, finding=command.finding, gaps=command.gaps, evidence=command.evidence)
            else:
                saved = SavedReport.create(command.report, command.intent, now, provenance='app-submitted')
                step = ResearchStep(**common, report_id=saved.id)
                self._write('intents', command.intent.id, command.intent.to_dict(False))
                self._write('reports', saved.id, saved.to_dict())
            self._write('study-steps/' + study.id, step.id, step.to_dict())
            result = study.append(step).compact()
            observation = step.observation()
            if command.action == 'finalize':
                observation.update(report=saved.to_dict(), intent=command.intent.to_dict())
                citations = [dict(label=f"[{index + 1}] p. {next(p.page for p in command.intent.passages if p.id == ref.passage_id)}", location=f"report/{saved.id}/citation/{index}")
                    for index, (section, ref) in enumerate((section, ref) for section in saved.report.sections for ref in section.evidence)]
                result['links'] = citations
                observation['chatCitations'] = [dict(label=link['label'], url=f"pero-app-location://paper-agent/main/{link['location']}") for link in citations]
            return dict(**result, observation=observation)

    def retrieval_batch(self, identity):
        value = self._read('retrieval-batches', identity)
        return RetrievalBatch.from_record(value, ResearchPlan.from_record(self._read('research-plans', value['planId'])))

    def search_plan(self, identity, response):
        plan = ResearchPlan.from_record(self._read('research-plans', identity))
        proposal = QueryProposal.parse(response)
        return self._retrieve(plan, (proposal.query,))

    def _retrieve(self, plan, queries):
        passages, total, used = {}, 0, 0
        allowed = {s.document_id for s in plan.sources}
        for query in queries:
            found = self.search(SearchQuery(query, plan.request.paper_ids, pdf_only=True))
            total += found.total_matches
            for hit in found.hits:
                p = hit.chunk.pdf_passage()
                if p.document_id not in allowed:
                    raise Invalid('A selected PDF version changed. Start a new question.')
                if p.id not in passages and used + len(p.content) <= 24000:
                    passages[p.id] = p; used += len(p.content)
        batch = RetrievalBatch(plan, queries, tuple(passages.values()), total)
        self._write('retrieval-batches', batch.id, batch.to_dict())
        return batch

    def select_research(self, identity, response):
        with self.lock:
            batch = self.retrieval_batch(identity)
            selection = EvidenceSelection.parse(response, batch)
            query = selection.next_query(batch)
            if query:
                return self._retrieve(batch.plan, (*batch.queries, query))
            passages = selection.select(batch)
            matched = {p.paper_id for p in passages}
            gaps = selection.gaps + (('Search budget exhausted.',) if selection.followup_query else ())
            retrieval = RetrievalSnapshot(METHOD + '+model-selection.v1', tuple(s.id for s in batch.plan.sources),
                tuple(p.id for p in passages), batch.total_matches,
                tuple(p.id for p in batch.plan.papers if p.id not in matched),
                tuple(dict.fromkeys(t for q in batch.queries for t in terms(q)))[:64], False, batch.queries, gaps)
            intent = ResearchInput.prepare(batch.plan.request, batch.plan.papers, batch.plan.created_at,
                passages=passages, retrieval=retrieval, conversation=batch.plan.conversation, context_file=batch.plan.context_file)
            self._write('intents', intent.id, intent.to_dict(False))
            return intent

    def prepare(self, request, now):
        with self.lock:
            identity = digest(request.request_id.encode("utf-8"))
            try:
                existing = self.intent(identity)
            except Invalid as error:
                if error.status != 404:
                    raise
                existing = None
            papers = tuple(self.paper(identity) for identity in request.paper_ids)
            passages = existing.passages if existing else ()
            retrieval = existing.retrieval if existing else None
            if request.full_text and existing is None:
                documents = tuple(self.paper_pdf(paper.id) for paper in papers)
                if any(doc is None for doc in documents):
                    raise Invalid('Open and save a PDF for each selected paper first')
                found = self.search(SearchQuery(request.question, request.paper_ids, pdf_only=True))
                passages = tuple(hit.chunk.pdf_passage() for hit in found.hits)
                if not passages:
                    raise Invalid('No matching PDF passages. Try keywords in the source language, or read the saved PDF directly.')
                retrieval = found.freeze()
            result = ResearchInput.prepare(request, papers, existing.created_at if existing else now, passages,
                                           existing.frozen_prompt if existing else None, retrieval,
                                           existing.conversation if existing else self.conversation(request), self.context_file(request))
            self._write("intents", result.id, result.to_dict(False))
            return result

    def save_report(self, intent_id, source, now, session_id=None, provenance=None):
        intent = self.intent(intent_id)
        if session_id is not None:
            session_id = text(session_id, 250, "session reference")
        report = ResearchReport.from_text(source, intent)
        result = SavedReport.create(report, intent, now, session_id, provenance)
        with self.lock:
            try:
                return self.report(result.id)
            except Invalid as error:
                if error.status != 404:
                    raise
            self._write("reports", result.id, result.to_dict())
            return result

    def matrix_revisions(self, report_id):
        saved = self.report(report_id)
        intent = self.intent(saved.report.intent_id)
        revisions = []
        for identity in self._list('matrix-revisions'):
            value = self._read('matrix-revisions', identity)
            if value['reportId'] == report_id:
                revisions.append(MatrixRevision.from_record(value, saved, intent))
        return tuple(sorted(revisions, key=lambda r: r.version))

    def report_matrix(self, report_id):
        matrix = self.report(report_id).report.matrix
        revisions = self.matrix_revisions(report_id)
        for revision in revisions:
            matrix = revision.apply(matrix)
        return dict(matrix=matrix.to_dict() if matrix else None, revisions=[r.to_dict() for r in revisions])

    def edit_matrix(self, report_id, value, now):
        with self.lock:
            saved = self.report(report_id)
            intent = self.intent(saved.report.intent_id)
            revision = MatrixRevision.create(value, saved, intent, len(self.matrix_revisions(report_id)) + 1, now)
            self._write('matrix-revisions', revision.id, revision.to_dict())
            return self.report_matrix(report_id)

    def export(self, identity, format):
        saved = self.report(identity)
        if format == "json":
            value = saved.to_dict()
            revisions = self.matrix_revisions(identity)
            if revisions:
                value.update(editedMatrix=self.report_matrix(identity)['matrix'], matrixRevisions=[r.to_dict() for r in revisions])
            intent = self.intent(saved.report.intent_id)
            if intent.retrieval:
                value.update(retrieval=intent.retrieval.to_dict(), sources=[p.to_dict(False) for p in intent.papers],
                             passages=[p.to_dict() for p in intent.passages])
            return dict(filename=f"research-{identity[:12]}.json", content=json.dumps(value, ensure_ascii=False, indent=2), mime="application/json")
        if format == "markdown":
            report = saved.report
            revisions = self.matrix_revisions(identity)
            for revision in revisions:
                report = replace(report, matrix=revision.apply(report.matrix))
            content = report.markdown(self.intent(saved.report.intent_id))
            if revisions:
                content += '\n\n## Manual matrix corrections\n' + '\n'.join(f'- Revision {r.version}: {r.reason or "Manual correction"} ({r.id})' for r in revisions)
            return dict(filename=f"research-{identity[:12]}.md", content=content, mime="text/markdown")
        raise Invalid("Choose markdown or json export")
