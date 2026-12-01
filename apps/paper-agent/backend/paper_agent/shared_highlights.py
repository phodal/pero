"""A shared reader selects an exact text window in the Paper owner's PDF."""
from .model import Invalid
from .pdf import PdfAnnotation


def shared_highlights(store, files, request, now):
    revision = request.get('revision')
    document = store.pdf_with_digest(revision)
    if document is None:
        return None
    page = document.page(request.get('page'))
    action = request.get('action')
    if action == 'create':
        anchor = files.locate_anchor(store.pdf_bytes(document), document,
                                     dict(fileDigest=revision, page=page.number,
                                          start=request.get('start'), end=request.get('end')))
        quote = page.text[request['start']:request['end']]
        annotation = PdfAnnotation.create(dict(kind='highlight', fileDigest=revision, page=page.number,
                                               rects=anchor['rects'], quote=quote,
                                               note=request.get('note', '')), document, now())
        store.save_annotation(annotation)
    elif action != 'read':
        raise Invalid('Choose a shared highlight operation')
    return dict(documentId=document.id, revision=document.file_digest, page=page.number,
                pages=len(document.pages), text=page.text, annotations=[
                    a.to_dict() for a in store.annotations(document.id)
                    if a.kind == 'highlight'])
