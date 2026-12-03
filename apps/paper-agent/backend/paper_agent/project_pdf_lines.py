"""Resolve a linked Paper snapshot and read one bounded PDF page range."""
from .model import Invalid
from .source_text import SourceText


def project_pdf_lines(store, value):
    paper = store.paper(value.get('paperId'))
    if paper.content_digest != value.get('paperRevision'):
        raise Invalid('Update the linked Paper revision in the Project first', 409)
    identity = value.get('documentId')
    document = store.pdf(identity) if identity else store.paper_pdf(paper.id)
    if document is None or document.paper_id != paper.id:
        raise Invalid('The selected PDF is unavailable for this Paper', 404)
    digest = value.get('fileDigest')
    if digest is not None and document.file_digest != digest:
        raise Invalid('The saved PDF does not match the selected revision', 409)
    page = document.page(value.get('page'))
    source = SourceText(page.text)
    if not page.text.strip():
        raise Invalid('This PDF page has no selectable text', 409)
    start = value.get('startLine')
    end = value.get('endLine')
    truncated_line = False
    if end is None:
        end, quote, truncated_line = source.preview(start)
    else:
        _, quote = source.range(start, end)
        if not quote.strip():
            raise Invalid('Choose source lines containing text')
    return dict(
        source=dict(kind='paper', paperId=paper.id, paperRevision=paper.content_digest,
                    documentId=document.id, fileDigest=document.file_digest, page=page.number,
                    startLine=start, endLine=end),
        title=paper.title, quote=quote,
        lines=[dict(line=number, text=line) for number, line in enumerate(SourceText(quote).lines, start)],
        nextLine=end + 1 if end < len(source.lines) else None,
        truncatedLine=truncated_line,
    )
