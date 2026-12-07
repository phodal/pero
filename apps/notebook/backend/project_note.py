"""The note draft and verbatim source of one Project Agent intake."""

from dataclasses import dataclass

from document import MAX_TEXT, MAX_TITLE, NotebookDocument, fields, string


@dataclass(frozen=True)
class NoteSection:
    heading: str
    paragraphs: tuple[str, ...]


@dataclass(frozen=True)
class ProjectNote:
    title: str
    sections: tuple[NoteSection, ...]
    source: str
    source_heading: str

    @classmethod
    def parse(cls, draft, source):
        fields(draft, {'title', 'sections', 'sourceHeading'})
        title = string(draft['title'], 'entry title', MAX_TITLE, required=True)
        source_heading = string(draft['sourceHeading'], 'source heading', MAX_TITLE, required=True)
        sections = draft['sections']
        if not isinstance(sections, list) or not 1 <= len(sections) <= 24:
            raise ValueError('A project note needs 1–24 sections')
        parsed = []
        for section in sections:
            fields(section, {'heading', 'paragraphs'})
            heading = string(section['heading'], 'section heading', MAX_TITLE, required=True)
            paragraphs = section['paragraphs']
            if not isinstance(paragraphs, list) or not 1 <= len(paragraphs) <= 32:
                raise ValueError('A project note section needs 1–32 paragraphs')
            parsed.append(NoteSection(heading, tuple(string(p, 'paragraph', required=True) for p in paragraphs)))
        return cls(title, tuple(parsed), string(source, 'original text', 128_000, required=True), source_heading)

    def document(self):
        blocks = []

        def append(kind, text, **attrs):
            blocks.append({'type': kind, 'attrs': {'blockId': f'project-note-{len(blocks) + 1}', **attrs},
                           'content': [{'type': 'text', 'text': text}]})

        for section in self.sections:
            append('heading', section.heading, level=2)
            for paragraph in section.paragraphs:
                append('paragraph', paragraph)
        append('heading', self.source_heading, level=2)
        for start in range(0, len(self.source), MAX_TEXT):
            append('codeBlock', self.source[start:start + MAX_TEXT])
        return NotebookDocument.parse({'schemaVersion': 1, 'title': self.title,
                                       'content': {'type': 'doc', 'content': blocks}})
