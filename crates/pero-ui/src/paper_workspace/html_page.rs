//! Display projection of one saved HTML article. The page can be shown with the
//! ar5iv stylesheet. It does not keep scripts, event handlers, or remote fetches.
use super::model::is_identity;
use serde_json::Value;

/// Host script for the formatted page. It reports the plain selection. The article HTML does not include it.
pub(crate) const PAGE_SELECTION_SCRIPT: &str = r#"document.addEventListener('selectionchange',reportPaperSelection);document.addEventListener('mouseup',reportPaperSelection);document.addEventListener('keyup',reportPaperSelection);function reportPaperSelection(){var selection=getSelection();var text=selection?selection.toString().trim():'';var anchors=[];if(selection&&selection.rangeCount){for(var node of [selection.anchorNode,selection.focusNode]){var element=node&&node.nodeType===1?node:node&&node.parentElement;var anchor=element&&element.closest&&element.closest('[id]');if(anchor&&anchor.id&&anchors.indexOf(anchor.id)<0)anchors.push(anchor.id);}}if(window.ipc)window.ipc.postMessage(JSON.stringify({kind:'selection',text:text.slice(0,8000),anchors:anchors.slice(0,8)}));}var paperScrollTimer=0;document.addEventListener('scroll',function(){clearTimeout(paperScrollTimer);paperScrollTimer=setTimeout(function(){var top=document.scrollingElement?document.scrollingElement.scrollTop:0;if(window.ipc)window.ipc.postMessage(JSON.stringify({kind:'scroll',top:Math.max(0,Math.round(top))}));},200);},true);"#;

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

struct OpenElement {
    name: String,
    id: Option<String>,
}

fn sanitize_fragment(html: &str, source_url: &str, images: &[PageImage<'_>]) -> String {
    let mut out = String::new();
    let mut stack: Vec<OpenElement> = Vec::new();
    let mut heading_index = 0usize;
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
            if let Some(at) = stack.iter().rposition(|item| item.name == tag.name) {
                while stack.len() > at {
                    if let Some(item) = stack.pop() {
                        out.push_str("</");
                        out.push_str(&item.name);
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
        let mut extra_id = None;
        let mut element_id = element_id(&tag);
        if heading_level(&tag.name).is_some() {
            if element_id.is_none() {
                element_id = stack.iter().rev().find_map(|item| item.id.clone());
            }
            if element_id.is_none() {
                let id = format!("reader-heading-{heading_index}");
                extra_id = Some(id.clone());
                element_id = Some(id);
            }
            heading_index += 1;
        }
        out.push_str(&open_tag(&tag, source_url, stack.iter().any(|item| item.name == "svg"), extra_id.as_deref()));
        if !tag.self_close && !is_void(&tag.name) {
            stack.push(OpenElement { name: tag.name, id: element_id });
        }
        index = tag.next;
    }
    while let Some(item) = stack.pop() {
        out.push_str("</");
        out.push_str(&item.name);
        out.push('>');
    }
    out
}

fn open_tag(tag: &Tag, source_url: &str, in_svg: bool, extra_id: Option<&str>) -> String {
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
    if let Some(id) = extra_id {
        if element_id(tag).is_none() && heading_id(id) {
            out.push_str(" id=\"");
            out.push_str(&escape_attr(id));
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PageHeading {
    pub id: String,
    pub title: String,
    pub level: u8,
}

fn heading_level(name: &str) -> Option<u8> {
    match name {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

fn heading_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 200 && !value.chars().any(|ch| ch.is_whitespace() || ch.is_control() || matches!(ch, '"' | '\'' | '<' | '>' | '&'))
}

fn element_id(tag: &Tag) -> Option<String> {
    tag.attrs.iter().find(|(name, _)| name == "id").and_then(|(_, value)| safe_attr("id", value)).filter(|value| heading_id(value))
}

struct HeadingText {
    name: String,
    id: String,
    level: u8,
    skip: u32,
    text: String,
}

impl HeadingText {
    fn push(&mut self, value: &str) {
        if self.skip == 0 && !value.is_empty() {
            self.text.push_str(&decode_entities(value));
        }
    }

    fn finish(self) -> Option<PageHeading> {
        let title = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let title: String = title.chars().take(240).collect();
        (!title.is_empty()).then(|| PageHeading { id: self.id, title, level: self.level })
    }
}

/// Headings in document order. A heading uses its own id, otherwise the nearest
/// ancestor id. Titles omit annotation text.
pub(crate) fn page_outline(html: &str) -> Vec<PageHeading> {
    let html = body_inner(html);
    let mut headings = Vec::new();
    let mut open: Vec<OpenElement> = Vec::new();
    let mut collecting: Option<HeadingText> = None;
    let mut index = 0;
    while index < html.len() && headings.len() < 400 {
        let Some(start) = find_ascii(html, index, b'<') else {
            if let Some(text) = collecting.as_mut() {
                text.push(&html[index..]);
            }
            break;
        };
        if let Some(text) = collecting.as_mut() {
            text.push(&html[index..start]);
        }
        let Some(tag) = scan_tag(html, start) else { break };
        index = tag.next;
        if tag.name.is_empty() {
            continue;
        }
        if tag.end {
            if matches!(tag.name.as_str(), "annotation" | "annotation-xml") {
                if let Some(text) = collecting.as_mut() {
                    text.skip = text.skip.saturating_sub(1);
                }
            } else if collecting.as_ref().is_some_and(|text| text.name == tag.name) {
                if let Some(at) = open.iter().rposition(|item| item.name == tag.name) {
                    if let Some(heading) = collecting.take().and_then(HeadingText::finish) {
                        headings.push(heading);
                    }
                    open.truncate(at);
                    continue;
                }
            }
            if let Some(at) = open.iter().rposition(|item| item.name == tag.name) {
                open.truncate(at);
            }
            continue;
        }
        if matches!(tag.name.as_str(), "annotation" | "annotation-xml") {
            if let Some(text) = collecting.as_mut() {
                text.skip += 1;
            }
        } else if collecting.is_none() {
            if let Some(level) = heading_level(&tag.name) {
                if let Some(id) = element_id(&tag).or_else(|| open.iter().rev().find_map(|item| item.id.clone())) {
                    collecting = Some(HeadingText { name: tag.name.clone(), id, level, skip: 0, text: String::new() });
                }
            }
        }
        if !tag.self_close && !is_void(&tag.name) {
            open.push(OpenElement { name: tag.name.clone(), id: element_id(&tag) });
        }
    }
    headings
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PageNavigation {
    Allow,
    Ignore,
    Open(String),
    Reveal(String),
}

/// A same-article fragment scrolls inside the page. Any other https link opens outside it.
pub(crate) fn page_navigation(uri: &str, source_url: &str) -> PageNavigation {
    if let Some(id) = page_hash_target(uri, source_url) {
        return PageNavigation::Reveal(id);
    }
    if uri == "about:blank" || uri.starts_with("about:blank#") {
        return PageNavigation::Allow;
    }
    if super::model::open_link(uri) {
        return PageNavigation::Open(uri.to_string());
    }
    PageNavigation::Ignore
}

pub(crate) fn page_hash_target(uri: &str, source_url: &str) -> Option<String> {
    let uri = uri.trim();
    if let Some(fragment) = uri.strip_prefix("about:blank#") {
        return decoded_heading(fragment);
    }
    if let Some(fragment) = uri.strip_prefix('#') {
        return decoded_heading(fragment);
    }
    let (page, fragment) = uri.split_once('#')?;
    let id = decoded_heading(fragment)?;
    let page = http_identity(page)?;
    let source = http_identity(source_url)?;
    (page == source).then_some(id)
}

pub(crate) fn page_scroll_report(bytes: &str) -> Option<i32> {
    let value: Value = serde_json::from_str(bytes).ok()?;
    if value.get("kind").and_then(Value::as_str) != Some("scroll") { return None; }
    let top = value.get("top").and_then(Value::as_i64)?;
    i32::try_from(top).ok().filter(|offset| (0..=1_000_000).contains(offset))
}

pub(crate) fn page_scroll_script(offset: i32) -> Option<String> {
    (1..=1_000_000).contains(&offset).then(|| format!("document.addEventListener('DOMContentLoaded',function(){{var top={offset};var root=document.scrollingElement||document.documentElement;if(root)root.scrollTop=top;}});"))
}

pub(crate) fn page_startup_script(offset: i32) -> String {
    let mut script = PAGE_SELECTION_SCRIPT.to_string();
    if let Some(scroll) = page_scroll_script(offset) { script.push_str(&scroll); }
    script
}

pub(crate) fn page_theme_script(dark: bool) -> &'static str {
    if dark {
        "var root=document.documentElement;if(root){root.dataset.theme='dark';root.style.setProperty('--reader-size','16px');}"
    } else {
        "var root=document.documentElement;if(root){root.dataset.theme='light';root.style.setProperty('--reader-size','16px');}"
    }
}

fn decoded_heading(fragment: &str) -> Option<String> {
    let decoded = percent_decode(fragment)?;
    heading_id(&decoded).then_some(decoded)
}

fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).ok()
}

fn http_identity(url: &str) -> Option<String> {
    let url = url.trim().split(['?', '#']).next()?;
    let (scheme, rest) = split_scheme(url)?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority.rsplit('@').next()?;
    let host = host.strip_suffix(if scheme == "https" { ":443" } else { ":80" }).unwrap_or(host);
    if host.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{}/{}", host.to_ascii_lowercase(), path))
}

fn split_scheme(url: &str) -> Option<(&'static str, &str)> {
    let bytes = url.as_bytes();
    if bytes.len() >= 8 && bytes[..8].eq_ignore_ascii_case(b"https://") {
        return Some(("https", &url[8..]));
    }
    if bytes.len() >= 7 && bytes[..7].eq_ignore_ascii_case(b"http://") {
        return Some(("http", &url[7..]));
    }
    None
}

pub(crate) fn page_reveal_script(id: &str) -> Option<String> {
    if !heading_id(id) {
        return None;
    }
    let encoded = serde_json::to_string(id).ok()?;
    Some(format!(
        "(function(){{var id={encoded};var el=document.getElementById(id);if(!el)return;var prev=document.querySelector('.reader-target');if(prev)prev.classList.remove('reader-target');el.classList.add('reader-target');el.setAttribute('tabindex','-1');el.scrollIntoView({{block:'center'}});if(el.focus)el.focus({{preventScroll:true}});}})();"
    ))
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

    #[test]
    fn page_outline_names_each_heading() {
        let source = "https://arxiv.org/html/1234.56789v1";
        let section = sanitized_body(
            r##"<article class="ltx_document"><section id="S1"><h2>1 <em>Introduction</em></h2><h2 id="eq">Energy <annotation>ignore</annotation> &amp; term</h2></section><h3>Loose</h3></article>"##,
            source,
            &[],
        )
        .unwrap();
        assert!(section.contains("id=\"reader-heading-2\""));
        assert!(!section.contains("reader-heading-0"));
        assert_eq!(
            page_outline(&section),
            vec![
                PageHeading { id: "S1".to_string(), title: "1 Introduction".to_string(), level: 2 },
                PageHeading { id: "eq".to_string(), title: "Energy & term".to_string(), level: 2 },
                PageHeading { id: "reader-heading-2".to_string(), title: "Loose".to_string(), level: 3 },
            ]
        );
        let script = page_reveal_script("S1").unwrap();
        assert!(script.contains("\"S1\""));
        assert!(script.contains("scrollIntoView"));
        assert!(page_reveal_script("bad id").is_none());
        assert!(page_reveal_script("").is_none());
    }

    #[test]
    fn same_article_hash_stays_on_the_page() {
        let source = "https://arxiv.org/html/1234.56789v1?v=2";
        assert_eq!(page_navigation("about:blank#S1", source), PageNavigation::Reveal("S1".to_string()));
        assert_eq!(page_navigation("#eq", source), PageNavigation::Reveal("eq".to_string()));
        assert_eq!(page_navigation("https://arxiv.org/html/1234.56789v1#S1.p1", source), PageNavigation::Reveal("S1.p1".to_string()));
        assert_eq!(page_navigation("HTTPS://arxiv.org:443/html/1234.56789v1#S1", source), PageNavigation::Reveal("S1".to_string()));
        assert_eq!(page_navigation("about:blank#%53%31", source), PageNavigation::Reveal("S1".to_string()));
        assert_eq!(page_navigation("https://arxiv.org/html/other#S1", source), PageNavigation::Open("https://arxiv.org/html/other#S1".to_string()));
        assert_eq!(page_navigation("https://example.com/paper", source), PageNavigation::Open("https://example.com/paper".to_string()));
        assert_eq!(page_navigation("about:blank", source), PageNavigation::Allow);
        assert_eq!(page_navigation("about:blank#bad id", source), PageNavigation::Allow);
        assert_eq!(page_navigation("javascript:alert(1)", source), PageNavigation::Ignore);
        assert!(page_theme_script(true).contains("theme='dark'"));
        assert!(page_theme_script(false).contains("theme='light'"));
        assert!(page_theme_script(true).contains("--reader-size"));
        assert_eq!(page_scroll_report(r#"{"kind":"scroll","top":240}"#), Some(240));
        assert!(page_scroll_report(r#"{"kind":"scroll","top":-1}"#).is_none());
        assert!(page_scroll_report(r#"{"kind":"selection","text":"A"}"#).is_none());
        assert!(page_startup_script(240).contains("scrollTop=top"));
        assert!(page_startup_script(0).contains("kind:'scroll'"));
        assert!(page_scroll_script(0).is_none());
    }
}
