//! Display projection of one saved HTML article. The page can be shown with the
//! ar5iv stylesheet. It does not keep scripts, event handlers, or remote fetches.
use super::model::is_identity;
use serde_json::Value;

/// Host script for the formatted page. It reports the plain selection. The article HTML does not include it.
pub(crate) const PAGE_SELECTION_SCRIPT: &str = r#"document.addEventListener('selectionchange',reportPaperSelection);document.addEventListener('mouseup',reportPaperSelection);document.addEventListener('keyup',reportPaperSelection);function reportPaperSelection(){var selection=getSelection();var text=selection?selection.toString().trim():'';var anchors=[];if(selection&&selection.rangeCount){for(var node of [selection.anchorNode,selection.focusNode]){var element=node&&node.nodeType===1?node:node&&node.parentElement;var anchor=element&&element.closest&&element.closest('[id]');if(anchor&&anchor.id&&anchors.indexOf(anchor.id)<0)anchors.push(anchor.id);}}if(window.ipc)window.ipc.postMessage(JSON.stringify({kind:'selection',text:text.slice(0,8000),anchors:anchors.slice(0,8)}));}"#;

pub(crate) struct PageSelection {
    pub text: String,
    pub anchors: Vec<String>,
}

pub(crate) enum PageSelectionUpdate {
    Keep(PageSelection),
    Clear,
    Ignore,
}

pub(crate) fn read_page_selection(bytes: &str) -> PageSelectionUpdate {
    let Ok(value) = serde_json::from_str::<Value>(bytes) else {
        return PageSelectionUpdate::Ignore;
    };
    if value.get("kind").and_then(Value::as_str) != Some("selection") {
        return PageSelectionUpdate::Ignore;
    }
    let text = value.get("text").and_then(Value::as_str).unwrap_or("").trim();
    if text.is_empty() {
        return PageSelectionUpdate::Clear;
    }
    if text.chars().any(|ch| ch.is_control() && ch != '\n' && ch != '\r' && ch != '\t') {
        return PageSelectionUpdate::Ignore;
    }
    let mut anchors = Vec::new();
    if let Some(items) = value.get("anchors").and_then(Value::as_array) {
        for item in items.iter().take(8) {
            let Some(anchor) = item.as_str().filter(|anchor| selection_anchor(anchor)) else { continue };
            if !anchors.iter().any(|saved: &String| saved == anchor) {
                anchors.push(anchor.to_string());
            }
        }
    }
    PageSelectionUpdate::Keep(PageSelection { text: text.chars().take(8000).collect(), anchors })
}

fn selection_anchor(value: &str) -> bool {
    !value.is_empty() && value.len() <= 200 && !value.chars().any(|ch| ch.is_whitespace() || ch.is_control())
}

const MAX_HTML: usize = 8 * 1024 * 1024;

pub(crate) struct PageImage<'a> {
    pub url: &'a str,
    pub mime: &'a str,
    pub bytes: &'a [u8],
}

pub(crate) fn html_original_path(document_id: &str) -> Option<String> {
    is_identity(document_id).then(|| format!("/api/paper-documents/{document_id}/original"))
}

/// A complete document: trusted reader CSS, then the sanitized article.
pub(crate) fn sanitized_page(html: &str, source_url: &str, images: &[PageImage<'_>]) -> Result<String, String> {
    let body = sanitized_body(html, source_url, images)?;
    let mut page = String::with_capacity(body.len() + 70_000);
    page.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'; script-src 'none'\"><style>");
    page.push_str("@layer reader;");
    page.push_str(include_str!("../../../../packages/paper-reader/vendor/ar5iv.min.css"));
    page.push_str(include_str!("../../../../packages/paper-reader/reader.css"));
    page.push_str("html,body{height:100%!important;overflow:auto!important}</style></head><body>");
    page.push_str(&body);
    page.push_str("</body></html>");
    if page.to_ascii_lowercase().contains("<script") {
        return Err("Invalid document".to_string());
    }
    Ok(page)
}

pub(crate) fn sanitized_body(html: &str, source_url: &str, images: &[PageImage<'_>]) -> Result<String, String> {
    if html.len() > MAX_HTML || html.contains('\0') {
        return Err("Invalid document".to_string());
    }
    let article = extract_article(html);
    let body = sanitize_fragment(article, source_url, images);
    if body.trim().is_empty() {
        Err("Invalid document".to_string())
    } else {
        Ok(body)
    }
}

fn extract_article(html: &str) -> &str {
    let mut first = None;
    let mut classed = None;
    let mut index = 0;
    while let Some(start) = find_ascii(html, index, b'<') {
        let Some(tag) = scan_tag(html, start) else { break };
        if !tag.end && tag.name == "article" {
            let chosen = classed.is_none() && tag.attrs.iter().any(|(name, value)| name == "class" && value.split_whitespace().any(|token| token == "ltx_document"));
            if chosen && classed.is_none() {
                classed = Some(start);
                break;
            }
            if first.is_none() {
                first = Some(start);
            }
        }
        index = tag.next;
    }
    let Some(start) = classed.or(first) else {
        return body_inner(html);
    };
    let Some(tag) = scan_tag(html, start) else {
        return body_inner(html);
    };
    if tag.self_close {
        return &html[start..tag.next];
    }
    let mut depth = 1;
    let mut index = tag.next;
    while depth > 0 {
        let Some(at) = find_ascii(html, index, b'<') else {
            return &html[start..];
        };
        let Some(next) = scan_tag(html, at) else {
            return &html[start..];
        };
        if next.name == "article" && !next.self_close {
            if next.end {
                depth -= 1;
            } else {
                depth += 1;
            }
        }
        if depth == 0 {
            return &html[start..next.next];
        }
        index = next.next;
    }
    &html[start..]
}

fn body_inner(html: &str) -> &str {
    let Some(start) = find_tag(html, "body") else {
        return html;
    };
    let Some(tag) = scan_tag(html, start) else {
        return html;
    };
    let end = find_end(html, tag.next, "body").unwrap_or(html.len());
    &html[tag.next..end]
}

fn find_tag(html: &str, name: &str) -> Option<usize> {
    let mut index = 0;
    while let Some(start) = find_ascii(html, index, b'<') {
        let tag = scan_tag(html, start)?;
        if !tag.end && tag.name == name {
            return Some(start);
        }
        index = tag.next;
    }
    None
}

fn find_end(html: &str, from: usize, name: &str) -> Option<usize> {
    let mut index = from;
    while let Some(start) = find_ascii(html, index, b'<') {
        let tag = scan_tag(html, start)?;
        if tag.end && tag.name == name {
            return Some(start);
        }
        index = tag.next;
    }
    None
}

struct Tag {
    name: String,
    end: bool,
    self_close: bool,
    attrs: Vec<(String, String)>,
    next: usize,
}

fn scan_tag(html: &str, start: usize) -> Option<Tag> {
    let bytes = html.as_bytes();
    if start >= bytes.len() || bytes[start] != b'<' {
        return None;
    }
    let mut index = start + 1;
    if html[index..].starts_with("!--") {
        let end = html[index + 3..].find("-->").map(|at| index + 3 + at + 3).unwrap_or(html.len());
        return Some(Tag { name: String::new(), end: true, self_close: true, attrs: Vec::new(), next: end });
    }
    if html[index..].starts_with("![CDATA[") {
        let end = html[index + 8..].find("]]>").map(|at| index + 8 + at + 3).unwrap_or(html.len());
        return Some(Tag { name: String::new(), end: true, self_close: true, attrs: Vec::new(), next: end });
    }
    if bytes.get(index) == Some(&b'!') || bytes.get(index) == Some(&b'?') {
        let end = html[index..].find('>').map(|at| index + at + 1).unwrap_or(html.len());
        return Some(Tag { name: String::new(), end: true, self_close: true, attrs: Vec::new(), next: end });
    }
    let end = bytes.get(index) == Some(&b'/');
    if end {
        index += 1;
    }
    let name_start = index;
    while index < bytes.len() && is_name(bytes[index]) {
        index += 1;
    }
    if index == name_start {
        let end = html[start + 1..].find('>').map(|at| start + 1 + at + 1).unwrap_or(html.len());
        return Some(Tag { name: String::new(), end: true, self_close: true, attrs: Vec::new(), next: end });
    }
    let name = html[name_start..index].to_ascii_lowercase();
    let mut attrs = Vec::new();
    let mut self_close = false;
    loop {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        if bytes[index] == b'>' {
            index += 1;
            break;
        }
        if bytes[index] == b'/' {
            self_close = true;
            index += 1;
            continue;
        }
        let attr_start = index;
        while index < bytes.len() && is_attr(bytes[index]) {
            index += 1;
        }
        if index == attr_start {
            index += 1;
            continue;
        }
        let attr = html[attr_start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let mut value = String::new();
        if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index < bytes.len() && (bytes[index] == b'"' || bytes[index] == b'\'') {
                let quote = bytes[index];
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                value = decode_entities(&html[value_start..index]);
                if index < bytes.len() {
                    index += 1;
                }
            } else {
                let value_start = index;
                while index < bytes.len() && !bytes[index].is_ascii_whitespace() && bytes[index] != b'>' {
                    index += 1;
                }
                value = decode_entities(&html[value_start..index]);
            }
        }
        if !attrs.iter().any(|(saved, _)| saved == &attr) {
            attrs.push((attr, value));
        }
    }
    Some(Tag { name, end, self_close, attrs, next: index })
}

fn sanitize_fragment(html: &str, source_url: &str, images: &[PageImage<'_>]) -> String {
    let mut out = String::new();
    let mut stack: Vec<String> = Vec::new();
    let mut index = 0;
    while index < html.len() {
        let Some(start) = find_ascii(html, index, b'<') else {
            push_text(&mut out, &html[index..]);
            break;
        };
        push_text(&mut out, &html[index..start]);
        let Some(tag) = scan_tag(html, start) else {
            break;
        };
        if tag.name.is_empty() {
            index = tag.next;
            continue;
        }
        if tag.end {
            if let Some(at) = stack.iter().rposition(|name| name == &tag.name) {
                while stack.len() > at {
                    if let Some(name) = stack.pop() {
                        out.push_str("</");
                        out.push_str(&name);
                        out.push('>');
                    }
                }
            }
            index = tag.next;
            continue;
        }
        if drops_content(&tag.name) {
            index = if is_void(&tag.name) || tag.self_close { tag.next } else { skip_content(html, tag.next, &tag.name) };
            continue;
        }
        if !allowed(&tag.name) {
            index = tag.next;
            continue;
        }
        if tag.name == "img" {
            out.push_str(&image_tag(&tag.attrs, source_url, images));
            index = tag.next;
            continue;
        }
        out.push_str(&open_tag(&tag, source_url, stack.iter().any(|name| name == "svg")));
        if !tag.self_close && !is_void(&tag.name) {
            stack.push(tag.name);
        }
        index = tag.next;
    }
    while let Some(name) = stack.pop() {
        out.push_str("</");
        out.push_str(&name);
        out.push('>');
    }
    out
}

fn open_tag(tag: &Tag, source_url: &str, in_svg: bool) -> String {
    let mut out = String::from("<");
    out.push_str(&tag.name);
    for (name, value) in &tag.attrs {
        if name == "href" || name == "xlink:href" || name == "src" {
            continue;
        }
        if let Some(value) = safe_attr(name, value) {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&escape_attr(&value));
            out.push('"');
        }
    }
    if tag.name == "a" {
        if let Some(href) = tag.attrs.iter().find(|(name, _)| name == "href").and_then(|(_, value)| resolve_link(value, source_url)) {
            out.push_str(" href=\"");
            out.push_str(&escape_attr(&href));
            out.push('"');
        }
    } else if in_svg || tag.name == "svg" {
        if let Some(href) = tag.attrs.iter().find(|(name, _)| name == "href" || name == "xlink:href").map(|(_, value)| value.trim()).filter(|value| safe_hash(value)) {
            out.push_str(" href=\"");
            out.push_str(&escape_attr(href));
            out.push('"');
        }
    }
    if tag.self_close || is_void(&tag.name) {
        out.push_str(" />");
    } else {
        out.push('>');
    }
    out
}

fn image_tag(attrs: &[(String, String)], source_url: &str, images: &[PageImage<'_>]) -> String {
    let alt = attrs.iter().find(|(name, _)| name == "alt").map(|(_, value)| value.trim()).unwrap_or("");
    let src = attrs.iter().find(|(name, _)| name == "src").map(|(_, value)| value.as_str()).unwrap_or("");
    if let Some(url) = resolve_http(src, source_url) {
        if let Some(image) = images.iter().find(|image| image.url == url && image_mime(image.mime) && image.bytes.len() <= 2 * 1024 * 1024) {
            return format!("<img src=\"{}\" alt=\"{}\" />", escape_attr(&data_uri(image.mime, image.bytes)), escape_attr(alt));
        }
    }
    let label = if alt.is_empty() || alt == "Refer to caption" { "Image not downloaded".to_string() } else { format!("Image not downloaded: {alt}") };
    format!("<span class=\"reader-missing-image\">{}</span>", escape_text(&label))
}

fn safe_attr(name: &str, value: &str) -> Option<String> {
    if name.starts_with("on") || matches!(name, "style" | "src" | "srcset" | "background" | "action" | "formaction" | "poster" | "href" | "xlink:href") {
        return None;
    }
    if !matches!(name, "id" | "class" | "title" | "role" | "alt" | "colspan" | "rowspan" | "headers" | "scope" | "display" | "alttext" | "encoding" | "xmlns" | "width" | "height" | "align" | "mathvariant" | "displaystyle" | "scriptlevel" | "stretchy" | "linethickness" | "columnspan" | "rowspacing" | "columnspacing" | "columnalign" | "rowalign" | "dir") {
        return None;
    }
    let value = value.trim();
    if value.len() > 500 || value.chars().any(|ch| ch.is_control() || ch == '"' || ch == '<' || ch == '>') {
        return None;
    }
    Some(value.to_string())
}

fn resolve_link(value: &str, base: &str) -> Option<String> {
    let value = value.trim();
    if safe_hash(value) {
        return Some(value.to_string());
    }
    resolve_http(value, base)
}

fn safe_hash(value: &str) -> bool {
    let Some(id) = value.strip_prefix('#') else { return false };
    !id.is_empty() && id.len() <= 200 && id.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | ':'))
}

fn resolve_http(value: &str, base: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 2000 || value.chars().any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\') {
        return None;
    }
    if value.starts_with('#') {
        return None;
    }
    if let Some(rest) = value.strip_prefix("//") {
        let scheme = if base.starts_with("http://") { "http" } else if base.starts_with("https://") { "https" } else { return None };
        return absolute(&format!("{scheme}://{rest}"));
    }
    if value.starts_with("https://") || value.starts_with("http://") {
        return absolute(value);
    }
    if value.contains(':') {
        return None;
    }
    join_relative(base, value).and_then(|url| absolute(&url))
}

fn absolute(url: &str) -> Option<String> {
    if (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 2000 && !url.chars().any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\') {
        Some(url.to_string())
    } else {
        None
    }
}

fn join_relative(base: &str, rel: &str) -> Option<String> {
    let base = base.split(['?', '#']).next()?;
    if !(base.starts_with("https://") || base.starts_with("http://")) {
        return None;
    }
    let scheme_end = base.find("://")? + 3;
    let (origin, directory) = if let Some(path_at) = base[scheme_end..].find('/') {
        let origin = &base[..scheme_end + path_at];
        let path = &base[scheme_end + path_at..];
        let directory: Vec<&str> = if base.ends_with('/') { path.split('/').filter(|part| !part.is_empty()).collect() } else { path.rsplit_once('/').map(|(dir, _)| dir.split('/').filter(|part| !part.is_empty()).collect()).unwrap_or_default() };
        (origin, directory)
    } else {
        (base, Vec::new())
    };
    let mut parts = if rel.starts_with('/') { Vec::new() } else { directory };
    for part in rel.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            parts.pop();
            continue;
        }
        parts.push(part);
    }
    Some(format!("{origin}/{}", parts.join("/")))
}

fn image_mime(mime: &str) -> bool {
    matches!(mime, "image/png" | "image/jpeg" | "image/webp" | "image/gif")
}

fn data_uri(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64_encode(bytes))
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut index = 0;
    while index + 3 <= bytes.len() {
        let word = ((bytes[index] as u32) << 16) | ((bytes[index + 1] as u32) << 8) | bytes[index + 2] as u32;
        out.push(TABLE[((word >> 18) & 63) as usize] as char);
        out.push(TABLE[((word >> 12) & 63) as usize] as char);
        out.push(TABLE[((word >> 6) & 63) as usize] as char);
        out.push(TABLE[(word & 63) as usize] as char);
        index += 3;
    }
    let rest = bytes.len() - index;
    if rest == 1 {
        let word = (bytes[index] as u32) << 16;
        out.push(TABLE[((word >> 18) & 63) as usize] as char);
        out.push(TABLE[((word >> 12) & 63) as usize] as char);
        out.push_str("==");
    } else if rest == 2 {
        let word = ((bytes[index] as u32) << 16) | ((bytes[index + 1] as u32) << 8);
        out.push(TABLE[((word >> 18) & 63) as usize] as char);
        out.push(TABLE[((word >> 12) & 63) as usize] as char);
        out.push(TABLE[((word >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

fn skip_content(html: &str, from: usize, name: &str) -> usize {
    if name == "script" || name == "style" {
        let marker = format!("</{name}");
        let Some(at) = html[from..].to_ascii_lowercase().find(&marker) else {
            return html.len();
        };
        let start = from + at;
        return scan_tag(html, start).map(|tag| tag.next).unwrap_or(html.len());
    }
    let mut depth = 1;
    let mut index = from;
    while depth > 0 {
        let Some(start) = find_ascii(html, index, b'<') else {
            return html.len();
        };
        let Some(tag) = scan_tag(html, start) else {
            return html.len();
        };
        if tag.name == name && !tag.self_close {
            if tag.end {
                depth -= 1;
            } else {
                depth += 1;
            }
        }
        index = tag.next;
    }
    index
}

fn drops_content(name: &str) -> bool {
    matches!(name, "script" | "style" | "iframe" | "object" | "embed" | "link" | "base" | "meta" | "noscript" | "template" | "frame" | "frameset" | "applet" | "foreignobject")
}

fn allowed(name: &str) -> bool {
    matches!(
        name,
        "a" | "abbr" | "annotation" | "article" | "b" | "blockquote" | "br" | "caption" | "cite" | "code" | "col" | "colgroup" | "dd" | "del" | "dfn" | "div" | "dl" | "dt" | "em" | "figcaption" | "figure" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "hr" | "i" | "img" | "li" | "math" | "menclose" | "mfrac" | "mi" | "mn" | "mo" | "mrow" | "ms" | "mspace" | "msqrt" | "mstyle" | "msub" | "msubsup" | "msup" | "mtable" | "mtd" | "mtext" | "mtr" | "munder" | "mover" | "munderover" | "ol" | "p" | "pre" | "q" | "s" | "section" | "semantics" | "span" | "strong" | "sub" | "sup" | "svg" | "g" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "text" | "tspan" | "image" | "table" | "tbody" | "td" | "tfoot" | "th" | "thead" | "tr" | "u" | "ul" | "var" | "wbr"
    )
}

fn is_void(name: &str) -> bool {
    matches!(name, "area" | "br" | "col" | "hr" | "img" | "input" | "link" | "meta" | "source" | "wbr" | "mspace")
}

fn push_text(out: &mut String, text: &str) {
    out.push_str(&escape_text(&decode_entities(text)));
}

fn decode_entities(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = String::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'&' {
            if let Some((ch, next)) = entity_at(value, index) {
                if ch != '\0' {
                    out.push(ch);
                }
                index = next;
                continue;
            }
        }
        let ch = value[index..].chars().next().unwrap_or('\u{FFFD}');
        out.push(ch);
        index += ch.len_utf8();
    }
    out
}

fn entity_at(value: &str, start: usize) -> Option<(char, usize)> {
    let rest = value.get(start..)?;
    let end = rest.find(';')?;
    if end == 0 || end > 16 {
        return None;
    }
    let body = &rest[1..end];
    let next = start + end + 1;
    let ch = if let Some(hex) = body.strip_prefix("#x").or_else(|| body.strip_prefix("#X")) {
        char::from_u32(u32::from_str_radix(hex, 16).ok()?)?
    } else if let Some(number) = body.strip_prefix('#') {
        char::from_u32(number.parse().ok()?)?
    } else {
        match body {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            "nbsp" => '\u{00a0}',
            _ => return None,
        }
    };
    Some((ch, next))
}

fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn escape_attr(text: &str) -> String {
    escape_text(text).replace('"', "&quot;")
}

fn find_ascii(html: &str, from: usize, byte: u8) -> Option<usize> {
    html.as_bytes()[from..].iter().position(|item| *item == byte).map(|at| from + at)
}

fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

fn is_attr(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b':' | b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_page_keeps_structure_and_drops_active_content() {
        let source = "https://arxiv.org/html/1234.56789v1";
        let kept = sanitized_body(
            r##"<article class="ltx_document"><section id="S1"><h2>1 <em>Introduction</em></h2><ul><li><span>•</span><p>A <strong>contribution</strong>.</p><ol><li>Nested</li></ol></li></ul><math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mi>x</mi><mn>2</mn></mfrac></math><table><tr><th colspan="2">Measure</th></tr><tr><td>1</td><td>kg</td></tr></table><a href="#S1">Section 1</a></section></article>"##,
            source,
            &[],
        )
        .unwrap();
        assert!(kept.contains("<h2>"));
        assert!(kept.contains("<em>Introduction</em>"));
        assert!(kept.contains("<strong>contribution</strong>"));
        assert!(kept.contains("<math"));
        assert!(kept.contains("<mfrac>"));
        assert!(kept.contains("colspan=\"2\""));
        assert!(kept.contains("href=\"#S1\""));
        assert!(kept.contains("class=\"ltx_document\""));

        let inert = sanitized_body(
            r##"<article><h1>Paper</h1><script>alert(1)</script><form><input></form><p onclick="bad()" style="background:url(https://example.com/tracker)">Text</p><img src="image.png" srcset="other.png 2x" alt="Plot not downloaded"><a href="javascript:alert(1)">bad link</a><svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.com/x"/></svg></article>"##,
            source,
            &[],
        )
        .unwrap();
        let lower = inert.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("alert(1)"));
        assert!(!lower.contains("<form"));
        assert!(!lower.contains("<input"));
        assert!(!lower.contains("onclick"));
        assert!(!lower.contains("style="));
        assert!(!lower.contains("srcset"));
        assert!(!lower.contains("src="));
        assert!(!lower.contains("javascript"));
        assert!(!lower.contains("example.com"));
        assert!(inert.contains("Image not downloaded: Plot not downloaded"));
        assert!(inert.contains(">Text<") || inert.contains(">Text</"));

        let png = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
        let shown = sanitized_body(
            "<article><figure><img src=\"plot.png\"><figcaption>Measured result</figcaption></figure></article>",
            source,
            &[PageImage { url: "https://arxiv.org/html/plot.png", mime: "image/png", bytes: &png }],
        )
        .unwrap();
        assert!(shown.contains("src=\"data:image/png;base64,"));
        assert!(shown.contains("<figcaption>Measured result</figcaption>"));
        assert!(!shown.contains("plot.png"));

        let page = sanitized_page("<article class=\"ltx_document\"><p>Only the article.</p></article><script>alert(1)</script>", source, &[]).unwrap();
        assert!(page.contains("script-src 'none'"));
        assert!(page.contains("Only the article."));
        assert!(!page.to_ascii_lowercase().contains("<script"));
        assert!(page.contains("overflow:auto!important"));
        assert!(sanitized_body(&format!("<article>{}</article>", "x".repeat(MAX_HTML)), source, &[]).is_err());
        let id = "ab".repeat(32);
        assert_eq!(html_original_path(&id).as_deref(), Some(format!("/api/paper-documents/{id}/original").as_str()));
    }

    #[test]
    fn page_selection_keeps_the_passage_and_its_anchors() {
        let PageSelectionUpdate::Keep(selection) = read_page_selection(r#"{"kind":"selection","text":"  A contribution  ","anchors":["S1","S1","bad id","S1.p1"]}"#) else { panic!("selection"); };
        assert_eq!(selection.text, "A contribution");
        assert_eq!(selection.anchors, vec!["S1".to_string(), "S1.p1".to_string()]);
        assert!(matches!(read_page_selection(r#"{"kind":"selection","text":"   "}"#), PageSelectionUpdate::Clear));
        assert!(matches!(read_page_selection(r#"{"kind":"other","text":"A"}"#), PageSelectionUpdate::Ignore));
        assert!(matches!(read_page_selection("not json"), PageSelectionUpdate::Ignore));
        assert!(matches!(read_page_selection(r#"{"kind":"selection","text":"line\u0000break"}"#), PageSelectionUpdate::Ignore));
        assert!(!PAGE_SELECTION_SCRIPT.contains("<script"));
    }
}
