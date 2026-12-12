"""Authenticated Pero App transport; domain and literature work stay separate."""
from datetime import datetime, timezone
import hmac
from http.server import BaseHTTPRequestHandler
import json
import re
import sqlite3
from urllib.parse import parse_qs, urlsplit

from .literature import LiteratureClient
from .model import Invalid, PaperSnapshot, ResearchInput, ResearchRequest, canonical, mapping
from .reports import EvidenceReference
from .discovery import DiscoveryQuery, DiscoveryBatch
from .pdf import PdfAnnotation
from .pdf_files import PdfFiles
from .paper_documents import PaperDocuments
from .scientific_document import DocumentError
from .library_files import LibraryFiles, locate_passage
from .research_resources import ArxivPaper
from .paper_reading import reading_command
from .retrieval import SearchQuery
from .local_pdf import LocalPdf, MAX_PDF_BYTES
from .source_text import SourceText
from .context_file import ContextSelection, ContextRead
from .research import ResearchPlan
from .thumbnails import PaperThumbnails
from .source_reading import source_read, source_image
from .tex_preview import TexPreviews
from .pcgym_domain import Invalid as PcgymInvalid, fields as reproduction_fields
from .numeric_records import NumericRecords

MAX_BODY = 1024 * 1024


def utc_now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00", "Z")


def research_stage(record):
    if isinstance(record, ResearchPlan):
        return dict(stage='plan', id=record.id, requestId=record.request.request_id + '-p', question=record.request.question, prompt=record.prompt())
    if isinstance(record, ResearchInput):
        return dict(stage='answer', id=record.id, requestId=record.request_id, question=record.question, prompt=record.prompt(), intent=record.to_dict())
    return dict(stage='select', id=record.id, requestId=record.plan.request.request_id + '-r' + str(len(record.queries)), question=record.plan.request.question, prompt=record.prompt(), round=len(record.queries))


def handler(store, secret, literature=None, now=utc_now, pdf_files=None, thumbnails=None, compute_secret=None, documents=None, shared_project=None):
    if shared_project:
        store.bind_shared_project(shared_project)
    literature = literature if literature is not None else LiteratureClient()
    pdf_files = pdf_files if pdf_files is not None else PdfFiles()
    thumbnails = thumbnails if thumbnails is not None else PaperThumbnails()
    documents = documents if documents is not None else PaperDocuments(store)
    tex = TexPreviews(store, pdf_files)
    numeric = NumericRecords(store)
    from .fisher_app import FisherApp
    fisher = FisherApp(store, pdf_files)
    from .research_program_store import ResearchPrograms
    from .research_program_access import program_request
    programs = ResearchPrograms(store)
    from .research_jobs import ResearchJobs
    programs.jobs = ResearchJobs(programs)
    store.program_jobs = programs.jobs

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_args):
            pass

        def reply(self, status, value):
            body = canonical(value)
            self.binary(status, body, 'application/json; charset=utf-8')

        def binary(self, status, body, mime):
            self.send_response(status)
            self.send_header("Content-Type", mime)
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(body)))
            self.send_header("X-Content-Type-Options", "nosniff")
            self.end_headers()
            self.wfile.write(body)

        def dispatch(self):
            if self.command == "GET" and self.path == "/health":
                return self.reply(200, {"ok": True})
            try:
                if self.headers.get("Transfer-Encoding"):
                    raise Invalid("Transfer encoding is unsupported")
                parsed = urlsplit(self.path)
                path = parsed.path
                local_pdf = self.command == "POST" and path == "/api/pdf/import"
                length = int(self.headers.get("Content-Length", 0))
                if not 0 <= length <= (MAX_PDF_BYTES if local_pdf else MAX_BODY):
                    raise Invalid("Request exceeds the upload limit", 413)
                if not secret or not hmac.compare_digest(secret, self.headers.get("X-Pero-App-Token", "")):
                    raise Invalid("Host proxy authentication required", 401)
                if path.startswith('/internal/research-') and self.headers.get('X-Pero-Research-Internal') != '1':
                    raise Invalid('Private research metadata access required', 403)
                self.connection.settimeout(15)
                body = self.rfile.read(length)
                if len(body) != length:
                    raise Invalid("Incomplete request body")
                data = {}
                if local_pdf:
                    if not self.headers.get('Content-Type', '').startswith('application/pdf'):
                        raise Invalid('PDF content type is required', 415)
                    upload = LocalPdf.parse(body, parse_qs(parsed.query).get('filename', ['paper.pdf'])[0])
                    return self.reply(201, store.import_pdf(upload, pdf_files, now()).to_dict())
                if self.command == "POST":
                    if not self.headers.get("Content-Type", "").startswith("application/json"):
                        raise Invalid("JSON is required", 415)
                    data = mapping(json.loads(body), "request")
                    if path == '/internal/research-project-materials':
                        from .project_materials import github_materials
                        return self.reply(200, github_materials(data))
                    if path in ('/api/programs', '/internal/research-program'):
                        return self.reply(200, program_request(programs, data, now(), internal=path.startswith('/internal/')))
                    if path in ('/api/data-evidence', '/internal/research-data-evidence'):
                        from .data_evidence import request as data_evidence_request
                        return self.reply(200, data_evidence_request(store, data, internal=path.startswith('/internal/')))
                    if path == '/internal/research-record':
                        from .research_watch import save_with_data
                        return self.reply(200, save_with_data(store, data, now()))
                    if path == '/internal/research-watch':
                        from .research_watch import check
                        from .resource_fetch import PublicMetadata
                        return self.reply(200, check(store, data['recordId'], data['datasets'], PublicMetadata().fetch, now()))
                    tex_location = re.fullmatch(r'/api/tex-previews/([a-f0-9]{64})/locate', path)
                    if tex_location:
                        from .tex_navigation import TexNavigation, locate_tex
                        return self.reply(200, locate_tex(tex, tex_location[1], TexNavigation.parse(data)))
                matrix_match = re.fullmatch(r'/api/reports/([a-f0-9]{64})/matrix', path)
                if matrix_match:
                    if self.command == 'GET': return self.reply(200, store.report_matrix(matrix_match[1]))
                    if self.command == 'POST': return self.reply(201, store.edit_matrix(matrix_match[1], data, now()))
                if self.command == "GET":
                    if path == '/api/numeric/layout/status':
                        return self.reply(200, numeric.layout_status())
                    if path == '/api/numeric':
                        return self.reply(200, numeric.overview(parse_qs(parsed.query).get('annotationId', [''])[0]))
                    numeric_image = re.fullmatch(r'/api/numeric/extractions/([a-f0-9]{64})/image', path)
                    if numeric_image:
                        return self.binary(200, numeric.image(numeric_image[1]), 'image/png')
                    numeric_extraction = re.fullmatch(r'/api/numeric/extractions/([a-f0-9]{64})', path)
                    if numeric_extraction:
                        return self.reply(200, store._read('numeric-extractions', numeric_extraction[1]))
                    numeric_layout = re.fullmatch(r'/api/numeric/layouts/([a-f0-9]{64})', path)
                    if numeric_layout:
                        return self.reply(200, store._read('numeric-layouts', numeric_layout[1]))
                    numeric_report = re.fullmatch(r'/api/numeric/(assessments|references)/([a-f0-9]{64})/report', path)
                    if numeric_report:
                        return self.reply(200, numeric.report(numeric_report[2], numeric_report[1] == 'references'))
                    numeric_reference = re.fullmatch(r'/api/numeric/references/([a-f0-9]{64})', path)
                    if numeric_reference:
                        return self.reply(200, numeric.reference(numeric_reference[1]))
                    figure_reference = re.fullmatch(r'/api/research/figure-reference/([a-f0-9]{64})/([a-f0-9]{64})', path)
                    if figure_reference:
                        from .figure_references import FigureReference
                        reference = FigureReference.parse(*figure_reference.groups())
                        return self.reply(200, reference.resolve(store, parse_qs(parsed.query).get('paperId', [None])[0]))
                    tex_compilation = re.fullmatch(r'/api/tex-compilations/([a-f0-9]{64})', path)
                    if tex_compilation:
                        return self.reply(200, tex.status(tex_compilation[1]))
                    tex_file = re.fullmatch(r'/api/tex-previews/([a-f0-9]{64})/file', path)
                    if tex_file:
                        return self.binary(200, tex.file(tex_file[1]), 'application/pdf')
                    tex_page = re.fullmatch(r'/api/tex-previews/([a-f0-9]{64})/pages/([1-9]\d{0,3})', path)
                    if tex_page:
                        return self.binary(200, pdf_files.render_page(tex.file(tex_page[1]), int(tex_page[2])), 'image/png')
                    tex_paper = re.fullmatch(r'/api/papers/([a-f0-9]{64})/tex', path)
                    if tex_paper:
                        return self.reply(200, tex.overview(tex_paper[1]))
                    source_image_match = re.fullmatch(r'/api/research/source-image/([a-f0-9]{64})/([a-f0-9]{64})', path)
                    if source_image_match:
                        return self.binary(200, source_image(store, *source_image_match.groups()), 'image/png')
                    if path == '/api/research/drafts':
                        return self.reply(200, dict(drafts=store.imports.drafts()))
                    bundle_match = re.fullmatch(r'/api/research/bundles/([a-f0-9]{64})', path)
                    if bundle_match:
                        return self.reply(200, store.imports.bundle(bundle_match[1]).to_dict())
                    lines_match = re.fullmatch(r'/api/papers/([a-f0-9]{64})/lines', path)
                    if lines_match:
                        paper = store.paper(lines_match[1])
                        source = SourceText(paper.content)
                        query = parse_qs(parsed.query)
                        first = int(query.get('startLine', ['1'])[0])
                        last = int(query.get('endLine', [str(min(first + 19, len(source.lines)))])[0])
                        start, content = source.range(first, last)
                        return self.reply(200, dict(paperId=paper.id, contentDigest=paper.content_digest,
                            startLine=first, endLine=last, totalLines=len(source.lines),
                            nextLine=last + 1 if last < len(source.lines) else None,
                            start=start, end=start + len(content), content=content))
                    thumbnail_match = re.fullmatch(r'/api/paper-thumbnails/([^/]+)\.png', path)
                    if thumbnail_match:
                        return self.binary(200, thumbnails.read(thumbnail_match[1]), 'image/png')
                    if path == '/api/studies':
                        paper_id = parse_qs(parsed.query).get('paperId', [None])[0]
                        studies = store.library()['studies']
                        return self.reply(200, dict(studies=[s for s in studies if paper_id is None or paper_id in s['paperIds']]))
                    study_match = re.fullmatch(r'/api/studies/([a-f0-9]{64})', path)
                    if study_match:
                        return self.reply(200, store.study_view(study_match[1]))
                    if path == '/api/matrix':
                        return self.reply(200, dict(cells=store.reading_matrix()))
                    if path == '/api/paper-documents':
                        return self.reply(200, documents.overview(parse_qs(parsed.query).get('paperId', [''])[0]))
                    scientific = re.fullmatch(r'/api/paper-documents/([a-f0-9]{64})(/original)?', path)
                    if scientific:
                        document, original = documents.read(scientific[1])
                        if scientific[2]:
                            return self.binary(200, original, 'text/plain; charset=utf-8')
                        return self.reply(200, document.to_dict())
                    html_images = re.fullmatch(r'/api/paper-documents/([a-f0-9]{64})/images(?:/([a-f0-9]{64}))?', path)
                    if html_images:
                        from .html_images import acquire_images, read_image
                        if html_images[2]:
                            data, mime = read_image(store, html_images[1], html_images[2])
                            return self.binary(200, data, mime)
                        return self.reply(200, acquire_images(documents, html_images[1], now()))
                    if path == '/api/pdf':
                        document = store.paper_pdf(parse_qs(parsed.query).get('paperId', [''])[0])
                        return self.reply(200, dict(document=document.to_dict() if document else None,
                                                    originalUrl=store.pdf_downloads.original_url(document) if document else None,
                                                    annotations=[item.to_dict() for item in store.annotations(document.id)] if document else []))
                    document_match = re.fullmatch(r'/api/pdf/([a-f0-9]{64})', path)
                    if document_match:
                        document = store.pdf(document_match[1])
                        return self.reply(200, dict(document=document.to_dict(), originalUrl=store.pdf_downloads.original_url(document), annotations=[item.to_dict() for item in store.annotations(document.id)]))
                    pdf_match = re.fullmatch(r'/api/pdf/([a-f0-9]{64})/file', path)
                    if pdf_match:
                        return self.binary(200, store.pdf_bytes(store.pdf(pdf_match[1])), 'application/pdf')
                    pdf_page = re.fullmatch(r'/api/pdf/([a-f0-9]{64})/pages/([1-9]\d{0,3})', path)
                    if pdf_page:
                        return self.binary(200, pdf_files.render_page(store.pdf_bytes(store.pdf(pdf_page[1])), int(pdf_page[2])), 'image/png')
                    pdf_text = re.fullmatch(r'/api/pdf/([a-f0-9]{64})/pages/([1-9]\d{0,3})/text', path)
                    if pdf_text:
                        return self.reply(200, pdf_files.text_geometry(store.pdf_bytes(store.pdf(pdf_text[1])), int(pdf_text[2])))
                    image_match = re.fullmatch(r'/api/annotations/([a-f0-9]{64})/image', path)
                    if image_match:
                        return self.binary(200, store.annotation_image(image_match[1]), 'image/png')
                    if path == "/api/library":
                        return self.reply(200, store.library())
                    if path == "/api/example":
                        return self.reply(200, {
                            "title": "Synthetic reading · a reproducible citation example",
                            "sourceId": "synthetic-evidence-example-v1",
                            "url": "https://example.invalid/synthetic-paper",
                            "authors": ["Pero synthetic fixture"],
                            "contentKind": "full-text",
                            "content": "# Synthetic citation example\n\n## Method\nThis is a synthetic paper fixture, not published research.\n\nA source snapshot preserves the exact text used for a report.\n\n## Results\nNo experiment was performed. Any report about this example must retain that limitation.\n",
                        })
                    discovery_match = re.fullmatch(r'/api/discoveries/([a-f0-9]{64})', path)
                    if discovery_match:
                        return self.reply(200, store.discovery(discovery_match[1]).to_dict())
                    match = re.fullmatch(r"/api/(papers|intents|reports)/([a-f0-9]{64})(/export)?", path)
                    if match:
                        kind, identity, exporting = match.groups()
                        if exporting:
                            if kind != "reports":
                                raise Invalid("Only reports can be exported", 404)
                            return self.reply(200, store.export(identity, parse_qs(parsed.query).get("format", ["markdown"])[0]))
                        record = {"papers": store.paper, "intents": store.intent, "reports": store.report}[kind](identity)
                        return self.reply(200, ArxivPaper.reading_view(record) if kind == 'papers' else record.to_dict())
                if self.command == "POST":
                    if path == '/internal/research-pdf-lines':
                        from .project_pdf_lines import project_pdf_lines
                        return self.reply(200, project_pdf_lines(store, data))
                    if path == '/api/numeric/extract':
                        return self.reply(201, numeric.extract(data, now()))
                    if path == '/api/numeric/layout':
                        return self.reply(201, numeric.layout(data, now()))
                    if path == '/api/numeric/propose':
                        return self.reply(201, numeric.propose(data, now()))
                    if path == '/api/numeric/assess':
                        return self.reply(201, numeric.assess(data, now()))
                    if path == '/api/numeric/freeze':
                        return self.reply(201, numeric.freeze(data, now()))
                    if path == '/api/numeric/read':
                        if data.get('operation') == 'report':
                            return self.reply(200, numeric.report(data.get('assessmentId')))
                        if data.get('operation') == 'list':
                            return self.reply(200, numeric.overview(data.get('annotationId')))
                        raise Invalid('Choose list or report for numeric reading')
                    tex_paper = re.fullmatch(r'/api/papers/([a-f0-9]{64})/tex', path)
                    if tex_paper:
                        return self.reply(202, tex.start(tex_paper[1], data, now()))
                    if path == '/api/reproduction/host':
                        if not compute_secret or not hmac.compare_digest(compute_secret, self.headers.get('X-Pero-Compute-Token', '')):
                            raise Invalid('Private Host computation authority required', 403)
                        return self.reply(200, store.pcgym.host_command(data))
                    if path == '/api/paper-document':
                        return self.reply(200, documents.command(data, now()))
                    if path == '/api/fisher/step':
                        if data.get('action') == 'export':
                            raise Invalid('Use the Fisher evidence archive route')
                        return self.reply(200, fisher.command(data, now()))
                    if path == '/api/fisher/notebook-evidence':
                        from .fisher_records import notebook_evidence
                        return self.reply(200, notebook_evidence(store, data))
                    if path == '/api/fisher/evidence-archive':
                        reproduction_fields(data, ('itemId', 'attemptId'))
                        return self.binary(200, fisher.command(dict(action='export', **data), now()), 'application/zip')
                    if path == '/api/reproduction/step':
                        if data.get('action') == 'start':
                            reproduction_fields(data, ('action', 'specId', 'requestId', 'confirmation'))
                            raise Invalid('Execution requires a private per-run Host decision', 403)
                        return self.reply(200, store.pcgym.command(data))
                    if path == '/api/reproduction/evidence-archive':
                        reproduction_fields(data, ('itemId', 'attemptId'))
                        return self.binary(200, store.pcgym.evidence_archive(data['itemId'], data['attemptId']), 'application/zip')
                    if path == '/api/research/inspect':
                        return self.reply(200, store.imports.inspect(data, now()).to_dict())
                    if path == '/api/research/commit':
                        return self.reply(201, store.imports.commit(data, now()).to_dict())
                    if path == '/api/research/analysis':
                        return self.reply(200, store.imports.analysis(data))
                    if path == '/api/research/source':
                        return self.reply(200, store.source_downloads.request(data))
                    if path == '/api/research/record':
                        from .research_commands import execute
                        return self.reply(200, execute(store, 'record', data, now=now()))
                    if path == '/api/research/record-handoff':
                        from .research_record_commands import record_handoff
                        return self.binary(200, record_handoff(store, data), 'application/zip')
                    if path == '/api/research/source-report':
                        from .research_commands import execute
                        return self.reply(200, execute(store, 'source-report', data))
                    if path == '/api/research/source-read':
                        return self.reply(200, source_read(store, data))
                    if path == '/api/research/pdf':
                        return self.reply(200, store.pdf_downloads.request(data))
                    if path == '/api/research/handoff':
                        return self.reply(200, store.imports.handoff(data))
                    if path in ('/api/research/prepare', '/api/research/followup'):
                        request = (ResearchRequest.follow_up(data, store.intent(data.get('parentIntentId')))
                                   if path.endswith('/followup') else ResearchRequest.parse(data))
                        if request.full_text:
                            for identity in request.paper_ids:
                                LibraryFiles(store).reading_pdf(store.paper(identity))
                            return self.reply(201, dict(mode='study', **store.create_study(request, now()).to_dict()))
                        return self.reply(201, dict(mode='answer', **store.prepare(request, now()).to_dict()))
                    if path == '/api/contexts/read':
                        record = store.stored_context(data.get('contextId'))
                        return self.reply(200, dict(observation=store.read_context(record, ContextRead.parse(data))))
                    if path == '/api/contexts':
                        return self.reply(201, store.save_context(ContextSelection.parse(data)).to_dict())
                    if path == '/api/studies':
                        return self.reply(201, store.create_study(ResearchRequest.parse(data), now()).to_dict())
                    if path == '/api/studies/step':
                        return self.reply(201, store.study_step(data, now()))
                    if path == '/api/studies/continue':
                        return self.reply(201, store.continue_study(data.get('id'), data.get('requestId'), now()))
                    if path == '/api/research/plan':
                        return self.reply(201, research_stage(store.research_plan(ResearchRequest.parse(data), now())))
                    if path == '/api/research/search':
                        return self.reply(201, research_stage(store.search_plan(data.get('id'), data.get('text'))))
                    if path == '/api/research/select':
                        return self.reply(201, research_stage(store.select_research(data.get('id'), data.get('text'))))
                    if path == '/api/matrix':
                        return self.reply(201, store.add_reading_cell(data.get('annotationId'), data.get('column'), now()).to_dict())
                    if path == '/api/pdf':
                        paper = store.paper(data.get('paperId'))
                        document = LibraryFiles(store).reading_pdf(paper)
                        return self.reply(200, dict(document=document.to_dict(), annotations=[item.to_dict() for item in store.annotations(document.id)]))
                    if path == '/api/pdf/locate':
                        document = store.pdf(data.get('documentId'))
                        return self.reply(200, pdf_files.locate_anchor(store.pdf_bytes(document), document, data))
                    if path == '/internal/research-shared-highlights':
                        if not shared_project or data.get('project') != shared_project:
                            raise Invalid('Shared Paper project binding differs from this owner', 403)
                        from .shared_highlights import shared_highlights
                        page = shared_highlights(store, pdf_files, data, now)
                        if page is None:
                            return self.reply(404, {'code': 'shared_pdf_missing'})
                        return self.reply(200, page)
                    if path == '/api/annotations':
                        document = store.pdf(data.get('documentId'))
                        annotation = PdfAnnotation.create(data, document, now())
                        image = pdf_files.crop(store.pdf_bytes(document), annotation) if annotation.kind == 'figure' else None
                        return self.reply(201, store.save_annotation(annotation, image).to_dict())
                    if path == '/api/discover':
                        query = DiscoveryQuery.parse(data)
                        result = literature.discover(query, store.paper(query.seed_id))
                        if isinstance(result, DiscoveryBatch):
                            return self.reply(201, dict(status='complete', **store.save_discovery(result).to_dict()))
                        return self.reply(200, result.to_dict())
                    if path == '/api/favorites':
                        return self.reply(201, store.save_favorite(data.get('batchId'), data.get('workId')).to_dict())
                    if path == '/api/discoveries/read':
                        batch = store.discovery(data.get('batchId'))
                        paper = batch.paper(data.get('workId')).reading(now())
                        return self.reply(201, store.save_paper(paper).to_dict())
                    if path == "/api/search":
                        return self.reply(200, literature.search(data))
                    if path == '/api/library/search':
                        return self.reply(200, store.search(SearchQuery.parse(data)).to_dict())
                    if path == '/api/library/locate':
                        return self.reply(200, locate_passage(store, pdf_files, data))
                    files_match = re.fullmatch(r'/api/papers/([a-f0-9]{64})/files', path)
                    if files_match:
                        return self.reply(200, LibraryFiles(store).command(store.paper(files_match[1]), data, now()))
                    reading_match = re.fullmatch(r'/api/papers/([a-f0-9]{64})/reading', path)
                    if reading_match:
                        return self.reply(200, reading_command(store, store.paper(reading_match[1]), data, now()))
                    if path == "/api/papers":
                        paper = PaperSnapshot.from_reading(literature.read(data), now())
                        return self.reply(201, store.save_paper(paper).to_dict())
                    if path == "/api/papers/import":
                        paper = PaperSnapshot.from_reading({**data, "source": "import"}, now())
                        return self.reply(201, store.save_paper(paper).to_dict())
                    if path == "/api/intents":
                        return self.reply(201, store.prepare(ResearchRequest.parse(data), now()).to_dict())
                    if path in ("/api/reports", "/api/reports/submit"):
                        saved = store.save_report(data.get("intentId"), data.get("text"), now(), data.get("sessionId"), "app-submitted" if path.endswith("/submit") else None)
                        return self.reply(201, saved.to_dict())
                    if path == "/api/evidence":
                        intent = store.intent(data.get("intentId"))
                        cited = tuple(paper.id for paper in intent.papers)
                        evidence = EvidenceReference.parse_many([{"paperId": data.get("paperId"), "quote": data.get("quote"), "passageId": data.get("passageId")}], cited, intent.papers, intent.passages)[0]
                        location = evidence.locate(intent.papers, intent.passages)
                        if 'pdf' in location:
                            locator = location['pdf']
                            document = store.pdf(locator['documentId'])
                            original = store.pdf_bytes(document)
                            starts = locator.pop('sourceCandidates')
                            candidates = pdf_files.locate_anchors(original, document, locator['fileDigest'],
                                locator['pages'][0], [(start, start + len(evidence.quote)) for start in starts[:64]])
                            if len(starts) == 1:
                                locator.update(anchor=candidates[0], rects=candidates[0]['rects'], verification='pdf-text-match')
                            else:
                                locator.pop('sourceStart')
                                locator.update(candidates=candidates, candidateCount=len(starts), verification='ambiguous')
                            return self.reply(200, location)
                        document = store.paper_pdf(evidence.paper_id)
                        pages = document.matching_pages(evidence.quote) if document else ()
                        if pages:
                            location['pdf'] = dict(documentId=document.id, pages=list(pages), verification='page-text-match')
                        return self.reply(200, location)
                raise Invalid("Route not found", 404)
            except DocumentError as error:
                self.reply(error.status, {'code': error.code, 'detail': error.detail})
            except PcgymInvalid as error:
                self.reply(400, {"code": error.code, "detail": error.detail})
            except Invalid as error:
                self.reply(error.status, {"code": "research_invalid", "detail": error.detail})
            except (ValueError, TypeError, KeyError, UnicodeError, RecursionError) as error:
                self.reply(400, {"code": "request_invalid", "detail": str(error) or "Invalid request"})
            except OSError:
                self.reply(500, {"code": "backend_io_error", "detail": "Cannot read or write the research data directory"})
            except sqlite3.Error:
                self.reply(503, {"code": "search_index_error", "detail": "Cannot read or update the local search index. Check the App data directory and retry."})

        do_GET = do_POST = dispatch

    return Handler
