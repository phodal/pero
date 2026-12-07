//! Reviewed webpage sources and their immutable identity in a Project.
use serde::{Deserialize, Serialize};

pub const MAX_PROJECT_SOURCE_BYTES: usize = 16_384;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WebCaptureScope {
    Page,
    Selection,
    Bookmark,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    Github,
    Paper,
    Web,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaterialRelation {
    Cites,
    LinksTo,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelatedMaterial {
    pub id: ProjectSourceId,
    pub sha256: String,
    pub kind: MaterialKind,
    pub relation: MaterialRelation,
    pub title: String,
    pub link: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MaterialProvenance {
    pub kind: MaterialKind,
    pub revision: Option<String>,
    pub related: Vec<RelatedMaterial>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub struct ProjectSourceId(String);

impl ProjectSourceId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ProjectSourceId {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() == 36
            && value.bytes().enumerate().all(|(index, byte)| {
                if matches!(index, 8 | 13 | 18 | 23) {
                    byte == b'-'
                } else {
                    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
                }
            })
        {
            Ok(Self(value))
        } else {
            Err("Invalid source capture ID")
        }
    }
}

impl From<ProjectSourceId> for String {
    fn from(id: ProjectSourceId) -> Self {
        id.0
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WebSourceInput {
    pub id: ProjectSourceId,
    pub url: String,
    pub title: String,
    pub content: String,
    pub reason: String,
    pub question: String,
    pub scope: WebCaptureScope,
    pub truncated: bool,
    pub captured_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialProvenance>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(try_from = "WebSourceInput", into = "WebSourceInput")]
pub struct ReviewedWebSource(WebSourceInput);

impl TryFrom<WebSourceInput> for ReviewedWebSource {
    type Error = &'static str;

    fn try_from(input: WebSourceInput) -> Result<Self, Self::Error> {
        let source = Self(input);
        let data = source.capture();
        let url = url::Url::parse(&data.url).map_err(|_| "Invalid source URL")?;
        if data.url.len() > 4096
            || data.url.chars().any(char::is_whitespace)
            || data.url.chars().any(char::is_control)
            || !matches!(url.scheme(), "http" | "https")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("Use an HTTP(S) source URL without credentials");
        }
        if data.title.trim().is_empty()
            || data.title.len() > 160
            || data.title.chars().any(char::is_control)
        {
            return Err("Enter a source title of at most 160 UTF-8 bytes");
        }
        if data.scope == WebCaptureScope::Bookmark {
            if !data.content.is_empty() || data.truncated {
                return Err("A bookmark contains a link without captured text");
            }
        } else if data.content.trim().is_empty() {
            return Err("Enter readable source text from a browser capture");
        }
        if data.captured_at == 0
            || [&data.content, &data.reason, &data.question]
                .into_iter()
                .any(|text| {
                    text.chars()
                        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                })
        {
            return Err("Enter readable source text from a browser capture");
        }
        if data.reason.len() > 2048
            || data.question.len() > 2048
            || source.markdown().len() > MAX_PROJECT_SOURCE_BYTES
        {
            return Err("The reviewed source exceeds its UTF-8 byte limit");
        }
        Ok(source)
    }
}

impl From<ReviewedWebSource> for WebSourceInput {
    fn from(source: ReviewedWebSource) -> Self {
        source.0
    }
}

impl ReviewedWebSource {
    pub fn capture(&self) -> &WebSourceInput {
        &self.0
    }

    pub fn markdown(&self) -> String {
        let data = self.capture();
        let scope = match data.scope {
            WebCaptureScope::Page => "page",
            WebCaptureScope::Selection => "selection",
            WebCaptureScope::Bookmark => "bookmark",
        };
        let truncated = if data.truncated {
            "\nCapture was truncated."
        } else {
            ""
        };
        let origin = if data.material.is_some() { "Project Agent" } else { "Chrome" };
        let mut text = format!(
            "# {}\n\n{}\n\n{origin} {scope} · {} (Unix ms){truncated}",
            data.title, data.url, data.captured_at
        );
        if !data.content.is_empty() {
            text.push_str("\n\n");
            text.push_str(&data.content);
        }
        if let Some(material) = &data.material {
            text.push_str("\n\n");
            text.push_str(&serde_json::to_string(material).expect("Typed material provenance"));
        }
        if !data.reason.is_empty() {
            text.push_str("\n\n## Why collect it?\n");
            text.push_str(&data.reason);
        }
        if !data.question.is_empty() {
            text.push_str("\n\n## Question\n");
            text.push_str(&data.question);
        }
        text
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectWebSource {
    pub project_id: String,
    pub source: ReviewedWebSource,
    pub sha256: String,
    pub saved_at: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectWebSourceSummary {
    pub id: ProjectSourceId,
    pub title: String,
    pub url: String,
    pub scope: WebCaptureScope,
    pub truncated: bool,
    pub sha256: String,
    pub saved_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material_kind: Option<MaterialKind>,
}

impl ProjectWebSource {
    pub fn analysis_passages(&self) -> impl Iterator<Item = (usize, std::ops::Range<usize>)> + '_ {
        let lines = self.source.capture().content.lines().count();
        (1..=lines).step_by(4).filter_map(move |start| {
            self.line_range(start, (start + 7).min(lines)).ok()
                .or_else(|| self.line_range(start, (start + 3).min(lines)).ok())
                .map(|range| (start, range))
        })
    }

    /// Resolve a one-based inclusive line selection into the original UTF-8 bytes.
    fn line_range(&self, start: usize, end: usize) -> Result<std::ops::Range<usize>, &'static str> {
        if start == 0 || end < start || end - start >= 8 {
            return Err("Choose one to eight consecutive saved material lines");
        }
        let text = &self.source.capture().content;
        let mut lines = text.split_inclusive('\n');
        let offset: usize = lines.by_ref().take(start - 1).map(str::len).sum();
        let count = end - start + 1;
        let selected = text.get(offset..).ok_or("Material line range is unavailable")?;
        let length = lines.by_ref().take(count - 1).map(str::len).sum::<usize>()
            + lines.next().ok_or("Material line range is unavailable")?.trim_end_matches(['\n', '\r']).len();
        if length > 2000 || selected[..length].trim().is_empty() {
            return Err("Material quotation is empty or too long");
        }
        Ok(offset..offset + length)
    }

    pub fn summary(&self) -> ProjectWebSourceSummary {
        let source = self.source.capture();
        ProjectWebSourceSummary {
            id: source.id.clone(),
            title: source.title.clone(),
            url: source.url.clone(),
            scope: source.scope,
            truncated: source.truncated,
            sha256: self.sha256.clone(),
            saved_at: self.saved_at,
            material_kind: source.material.as_ref().map(|material| material.kind.clone()),
        }
    }
}

/// The Cloud account and service selected when the user reviewed a destination.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SharedWebSourceTarget {
    pub project_id: String,
    pub origin: String,
    pub account_id: String,
}

impl SharedWebSourceTarget {
    pub fn project_route(&self) -> Option<String> {
        let id = &self.project_id;
        (!id.is_empty()
            && id.len() <= 128
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)))
        .then(|| format!("/api/client/v1/projects/{id}"))
    }

    pub fn route(&self) -> Option<String> {
        self.project_route().map(|path| format!("{path}/web-sources"))
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum SharedWebSourceRequest {
    Projects {},
    List { target: SharedWebSourceTarget },
    Read { target: SharedWebSourceTarget, id: ProjectSourceId },
    Save { target: SharedWebSourceTarget, source: ReviewedWebSource },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_line_selections_pin_original_utf8_ranges() {
        let input = WebSourceInput {
            id: "00000000-0000-0000-0000-000000000001".to_owned().try_into().unwrap(),
            url: "https://example.org/paper".into(),
            title: "Methods".into(),
            content: "来源\r\nDFN 模型\n\nOne hour".into(),
            reason: String::new(), question: String::new(), scope: WebCaptureScope::Page,
            truncated: false, captured_at: 1, material: None,
        };
        let source = ProjectWebSource {
            project_id: "project".into(), source: input.try_into().unwrap(),
            sha256: "digest".into(), saved_at: 1,
        };
        let text = &source.source.capture().content;
        for (start, end, expected) in [
            (1, 2, Some("来源\r\nDFN 模型")),
            (2, 4, Some("DFN 模型\n\nOne hour")),
            (3, 3, None), (0, 1, None), (4, 2, None), (4, 5, None),
        ] {
            assert_eq!(source.line_range(start, end).ok().map(|range| &text[range]), expected);
        }
    }
}
