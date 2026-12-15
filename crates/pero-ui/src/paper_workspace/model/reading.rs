use super::*;

pub(crate) fn open_link(url: &str) -> bool {
    url.starts_with("https://") && url.len() <= 2000 && !url.chars().any(char::is_whitespace)
}

/// The official page shown by the web reader's Source control.
/// The first recorded address wins, in the same order as that control, and only an https URL is returned.
pub(crate) fn original_page(html: &str, arxiv: &str, full_text: &str, metadata: &str, local_pdf: bool, pdf_original: &str, pdf_source: &str, page_url: &str) -> String {
    let saved = if local_pdf { [pdf_original, pdf_source].into_iter().find(|url| !url.is_empty()).unwrap_or("") } else { page_url };
    [html, arxiv, full_text, metadata, saved].into_iter().find(|url| !url.is_empty()).filter(|url| open_link(url)).unwrap_or("").to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadingView {
    Text,
    Pdf,
    Tex,
    Source,
}

impl ReadingView {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Text => "paper.reader.text",
            Self::Pdf => "paper.pdf.title",
            Self::Tex => "paper.texfile.tex",
            Self::Source => "paper.reader.source",
        }
    }
}

/// The reader shows saved text for a text citation. A chosen view stays.
/// Otherwise a compiled preview, then a saved PDF, then the saved text.
pub(crate) fn shown_reading(chosen: Option<ReadingView>, tex_preview: bool, pdf_pages: bool, text_citation: bool) -> ReadingView {
    if text_citation {
        return ReadingView::Text;
    }
    if let Some(view) = chosen {
        return view;
    }
    if tex_preview {
        return ReadingView::Tex;
    }
    if pdf_pages { ReadingView::Pdf } else { ReadingView::Text }
}

/// Page and zoom stay above the page while a PDF or TeX preview has pages.
pub(crate) fn pins_reader_tools(view: ReadingView, page_count: usize) -> bool {
    matches!(view, ReadingView::Pdf | ReadingView::Tex) && page_count > 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReaderControl {
    Page,
    Zoom,
    Notes,
    PageAction,
}

/// Page, zoom, and annotations stay on the reading bar. Capture and the other page actions stay in the menu.
pub(crate) fn reader_control_on_bar(control: ReaderControl) -> bool {
    matches!(control, ReaderControl::Page | ReaderControl::Zoom | ReaderControl::Notes)
}

/// Saved PDF notes sit beside the page. Text, TeX, and a closed list do not.
pub(crate) fn notes_beside_page(open: bool, view: ReadingView) -> bool {
    open && view == ReadingView::Pdf
}

pub(crate) fn pdf_view_ready(pdf_url: bool, cached: bool, pages: bool) -> bool {
    pdf_url || cached || pages
}

pub(crate) fn pdf_jump_page(typed: &str, count: u32) -> Option<u32> {
    let typed = typed.trim();
    if typed.is_empty() || typed.len() > 6 || !typed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let page = typed.parse().ok()?;
    (count > 0 && page >= 1 && page <= count).then_some(page)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PaperLink {
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) struct CompareDraft {
    pub message: String,
    pub revision: u64,
    pub selection: Option<Value>,
    pub object_id: String,
}

impl CompareDraft {
    pub(crate) fn library(message: String, revision: u64, selection: Option<Value>) -> Self {
        Self { message, revision, selection, object_id: "paper-agent".to_string() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextHeading {
    pub title: String,
    pub level: u8,
    pub start: usize,
}

pub(crate) fn saved_text_outline(content: &str, title: &str) -> (String, Vec<TextHeading>) {
    let display = without_duplicate_title(content, title).to_string();
    let mut headings = Vec::new();
    let mut offset = 0;
    for line in display.split_inclusive('\n') {
        if let Some((level, heading)) = heading_line(line.trim_end_matches(['\r', '\n'])) {
            headings.push(TextHeading { title: heading.to_string(), level, start: offset });
        }
        offset += line.len();
    }
    if headings.len() <= 1 {
        headings.clear();
    }
    (display, headings)
}

pub(crate) fn outline_section(content: &str, headings: &[TextHeading], index: usize) -> Option<String> {
    let start = headings.get(index)?.start;
    let end = headings.get(index + 1).map(|heading| heading.start).unwrap_or(content.len());
    content.get(start..end).map(|section| section.trim().to_string())
}

fn without_duplicate_title<'a>(content: &'a str, title: &str) -> &'a str {
    let Some(line) = content.lines().next() else {
        return content;
    };
    let Some((1, heading)) = heading_line(line) else {
        return content;
    };
    if heading != title.trim() {
        return content;
    }
    let mut skip = line.len();
    if content.as_bytes().get(skip) == Some(&b'\r') {
        skip += 1;
    }
    if content.as_bytes().get(skip) == Some(&b'\n') {
        skip += 1;
    }
    content.get(skip..).unwrap_or(content)
}

fn heading_line(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=3).contains(&hashes) {
        return None;
    }
    let title = line[hashes..].strip_prefix(' ')?.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return None;
    }
    Some((hashes as u8, title))
}
