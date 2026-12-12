//! Model-facing accessibility annotation. One indented control per line.
//! The computer helper returns this text; a client forwards it.
use pero_contracts::computer_runtime::{ComputerCaptureStatus, ComputerOcrStatus};
use pero_contracts::computer_use::*;

pub const DEFAULT_BUDGET: usize = 8_000;
const TEXT_LIMIT: usize = 80;

/// A page of one element's direct children, starting at `child_offset`.
pub struct Focus<'a> {
    pub element_id: &'a str,
    pub child_offset: u32,
}

pub struct ObservationAnnotation<'a> {
    pub delta_base: Option<&'a str>,
    pub capture: Option<ComputerCaptureStatus>,
    pub ocr: Option<ComputerOcrStatus>,
    pub focus: Option<Focus<'a>>,
    pub budget: usize,
}

struct Node<'a> {
    element: &'a ComputerElement,
    children: Vec<Node<'a>>,
}

struct Rendered {
    lines: Vec<String>,
    bytes: usize,
    size: usize,
    notes: Vec<String>,
}

/// The annotation for one observation, including `snapshot_id` on the last line.
pub fn annotate_observation(observation: &ComputerObservation, extra: ObservationAnnotation<'_>) -> String {
    let headline = headline(observation, &extra);
    let footer = format!("snapshot_id={}", observation.id.as_str());
    let room = extra.budget.saturating_sub(bytes(&headline) + bytes(&footer) + 2);
    let forest = forest(&observation.elements);
    let rendered = if let Some(focus) = extra.focus {
        match find(&forest, focus.element_id) {
            Some(node) if u32::try_from(node.children.len()).unwrap_or(u32::MAX) <= focus.child_offset => {
                Rendered {
                    lines: vec![format!(
                        "{} is past the last child of [{}]",
                        focus.child_offset, focus.element_id
                    )],
                    bytes: 0,
                    size: 0,
                    notes: Vec::new(),
                }
            }
            Some(node) => render_node(node, room, focus.child_offset),
            None => Rendered {
                lines: vec![format!("[{}] is absent from this snapshot", focus.element_id)],
                bytes: 0,
                size: 0,
                notes: Vec::new(),
            },
        }
    } else {
        render_forest(&forest, room)
    };
    let mut lines = if rendered.lines.is_empty() {
        vec!["(no accessible elements)".to_owned()]
    } else {
        rendered.lines
    };
    let mut notes = rendered.notes;
    loop {
        let text = assemble(&headline, &lines, &notes, &footer);
        if text.len() <= extra.budget || (lines.is_empty() && notes.is_empty()) {
            return if text.len() <= extra.budget { text } else { format!("{headline}\n{footer}") };
        }
        if notes.pop().is_none() {
            lines.pop();
        }
    }
}

fn assemble(headline: &str, lines: &[String], notes: &[String], footer: &str) -> String {
    let mut out = Vec::with_capacity(2 + lines.len() + notes.len());
    out.push(headline.to_owned());
    out.extend(lines.iter().cloned());
    out.extend(notes.iter().cloned());
    out.push(footer.to_owned());
    out.join("\n")
}

fn headline(observation: &ComputerObservation, extra: &ObservationAnnotation<'_>) -> String {
    let mut parts = vec![match extra.delta_base {
        Some(base) => format!("changes from {base}"),
        None => "accessibility tree".to_owned(),
    }];
    if observation.truncated {
        parts.push("truncated".to_owned());
    }
    if let Some(capture) = extra.capture {
        parts.push(format!("capture={}", capture_name(capture)));
    }
    if let Some(ocr) = extra.ocr {
        parts.push(format!("OCR={}", ocr_name(ocr)));
    }
    if let Some(shot) = &observation.screenshot {
        parts.push(format!(
            "screenshot_id={} coordinate_token={} canvas={}x{}",
            shot.id.as_str(),
            shot.id.as_str(),
            shot.width,
            shot.height
        ));
    }
    parts.join(" ")
}

fn forest(elements: &[ComputerElement]) -> Vec<Node<'_>> {
    let mut roots = Vec::new();
    let mut stack: Vec<Node<'_>> = Vec::new();
    for element in elements {
        let node = Node { element, children: Vec::new() };
        while stack.last().is_some_and(|parent| parent.element.depth >= element.depth) {
            let finished = stack.pop().unwrap();
            if let Some(parent) = stack.last_mut() {
                parent.children.push(finished);
            } else {
                roots.push(finished);
            }
        }
        stack.push(node);
    }
    while let Some(finished) = stack.pop() {
        if let Some(parent) = stack.last_mut() {
            parent.children.push(finished);
        } else {
            roots.push(finished);
        }
    }
    roots
}

fn find<'a>(nodes: &'a [Node<'a>], id: &str) -> Option<&'a Node<'a>> {
    for node in nodes {
        if node.element.id.as_str() == id {
            return Some(node);
        }
        if let Some(found) = find(&node.children, id) {
            return Some(found);
        }
    }
    None
}

fn descendant_count(node: &Node<'_>) -> usize {
    node.children.iter().map(|child| 1 + descendant_count(child)).sum()
}

fn render_forest(nodes: &[Node<'_>], budget: usize) -> Rendered {
    let mut rendered = Vec::new();
    let mut used = 0usize;
    let mut index = 0usize;
    for node in nodes {
        let Some(child) = render_limited(node, budget.saturating_sub(used), 0) else {
            break;
        };
        used += child.bytes;
        rendered.push(child);
        index += 1;
    }
    let mut lines: Vec<String> = rendered.iter().flat_map(|child| child.lines.clone()).collect();
    let mut notes: Vec<String> = rendered.iter().flat_map(|child| child.notes.clone()).collect();
    if index < nodes.len() {
        let mut omitted: usize = nodes[index..].iter().map(|node| 1 + descendant_count(node)).sum();
        while !rendered.is_empty() {
            let marker = format!("(+{omitted} descendants omitted)");
            if used + bytes(&marker) + 1 <= budget {
                lines.push(marker);
                return Rendered { lines, bytes: used, size: 0, notes };
            }
            let last = rendered.pop().unwrap();
            used -= last.bytes;
            omitted += last.size;
            lines.truncate(rendered.iter().map(|child| child.lines.len()).sum());
            notes = rendered.iter().flat_map(|child| child.notes.clone()).collect();
        }
        let marker = format!("(+{omitted} descendants omitted)");
        if bytes(&marker) + 1 <= budget {
            lines.push(marker);
        }
    }
    Rendered { lines, bytes: used, size: 0, notes }
}

fn render_limited(node: &Node<'_>, budget: usize, start: u32) -> Option<Rendered> {
    let rendered = render_node(node, budget, start);
    (rendered.bytes <= budget && !rendered.lines.is_empty()).then_some(rendered)
}

fn render_node(node: &Node<'_>, budget: usize, start: u32) -> Rendered {
    let base = line(node.element);
    let base_bytes = bytes(&base) + 1;
    if base_bytes > budget {
        return hidden(node);
    }
    let start = usize::try_from(start).unwrap_or(usize::MAX).min(node.children.len());
    let (mut children, mut used, mut index) = take_children(node, start, budget.saturating_sub(base_bytes));
    used += base_bytes;
    let mut notes: Vec<String> = children.iter().flat_map(|child| child.notes.clone()).collect();
    let mut text = base;
    if index < node.children.len() {
        let reserve = continuation_reserve(node.element.id.as_str());
        // A child that filled the budget is rendered again into the space left
        // after the continuation, so its own line stays and the next page moves on.
        if used + reserve > budget {
            let room = budget.saturating_sub(reserve);
            if room <= base_bytes {
                return hidden(node);
            }
            (children, used, index) = take_children(node, start, room - base_bytes);
            used += base_bytes;
        }
        if index >= node.children.len() {
            notes = children.iter().flat_map(|child| child.notes.clone()).collect();
        } else {
            let omitted: usize = node.children[index..].iter().map(|child| 1 + descendant_count(child)).sum();
            let suffix = format!(" (+{omitted} descendants omitted)");
            let note = if index == start {
                let child_id = node.children[start].element.id.as_str();
                format!("[{child_id}] did not fit; pass element_id {child_id} and snapshot_id to expand it.")
            } else {
                format!(
                    "[{id}] from child_offset {index} on did not fit; pass element_id {id}, snapshot_id and child_offset {index}.",
                    id = node.element.id.as_str()
                )
            };
            if used + bytes(&suffix) + bytes(&note) + 1 > budget {
                return hidden(node);
            }
            text.push_str(&suffix);
            used += bytes(&suffix) + bytes(&note) + 1;
            notes = children.iter().flat_map(|child| child.notes.clone()).collect();
            notes.insert(0, note);
        }
    }
    let mut lines = vec![text];
    lines.extend(children.iter().flat_map(|child| child.lines.clone()));
    Rendered { lines, bytes: used, size: 1 + descendant_count(node), notes }
}

fn hidden(node: &Node<'_>) -> Rendered {
    Rendered { lines: Vec::new(), bytes: 0, size: 1 + descendant_count(node), notes: Vec::new() }
}

fn take_children(node: &Node<'_>, start: usize, budget: usize) -> (Vec<Rendered>, usize, usize) {
    let mut children = Vec::new();
    let mut used = 0usize;
    let mut index = start;
    while index < node.children.len() {
        let Some(child) = render_limited(&node.children[index], budget.saturating_sub(used), 0) else {
            break;
        };
        used += child.bytes;
        children.push(child);
        index += 1;
    }
    (children, used, index)
}

fn continuation_reserve(id: &str) -> usize {
    let n = 1_000_000usize;
    bytes(&format!(" (+{n} descendants omitted)"))
        + bytes(&format!(
            "[{id}] from child_offset {n} on did not fit; pass element_id {id}, snapshot_id and child_offset {n}."
        ))
        + 1
}

fn line(element: &ComputerElement) -> String {
    let indent = " ".repeat(usize::from(element.depth.min(64)));
    let mut parts = vec![format!("{indent}[{}] {}", element.id.as_str(), element.role)];
    let state = element.state.as_ref();
    let secure = state.is_some_and(|state| state.secure);
    if !secure && !element.label.is_empty() {
        parts.push(format!("name={}", quoted(&element.label)));
    }
    if !secure && element.value.as_ref().is_some_and(|value| value != &element.label && !value.is_empty()) {
        parts.push(format!("value={}", quoted(element.value.as_deref().unwrap_or(""))));
    }
    let flags = [
        state.and_then(|state| state.selected).unwrap_or(false).then_some("selected"),
        state.is_some_and(|state| !state.enabled).then_some("disabled"),
        state.is_some_and(|state| state.focused).then_some("focused"),
        state.and_then(|state| state.expanded).is_some_and(|expanded| expanded).then_some("expanded"),
        state.and_then(|state| state.expanded).is_some_and(|expanded| !expanded).then_some("collapsed"),
        secure.then_some("secure"),
        state.is_some_and(|state| state.value_settable).then_some("settable"),
    ];
    let flags: Vec<_> = flags.into_iter().flatten().collect();
    if !flags.is_empty() {
        parts.push(flags.join(" "));
    }
    let actions: Vec<_> = element
        .semantic_actions
        .iter()
        .copied()
        .filter(|action| *action != ComputerSemanticAction::Press || !implies_press(&element.role))
        .map(ComputerSemanticAction::label)
        .collect();
    if !actions.is_empty() {
        parts.push(format!("actions={}", actions.join(",")));
    }
    parts.join(" ")
}

fn implies_press(role: &str) -> bool {
    let name: String = role.chars().filter(|c| !c.is_whitespace() && *c != '_' && *c != '-').flat_map(|c| c.to_lowercase()).collect();
    matches!(
        name.as_str(),
        "button" | "link" | "menuitem" | "checkbox" | "radiobutton" | "radio" | "tab"
            | "axbutton" | "axlink" | "axmenuitem" | "axcheckbox" | "axradiobutton" | "axtab"
    ) || (name.starts_with("ax") && name.ends_with("button"))
}

fn quoted(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars: Vec<char> = flat.chars().collect();
    if chars.len() > TEXT_LIMIT {
        chars.truncate(TEXT_LIMIT - 1);
        chars.push('…');
    }
    let mut out = String::from("\"");
    for c in chars {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn bytes(text: &str) -> usize {
    text.len()
}

fn capture_name(status: ComputerCaptureStatus) -> &'static str {
    match status {
        ComputerCaptureStatus::Captured => "captured",
        ComputerCaptureStatus::NotRequested => "not_requested",
        ComputerCaptureStatus::Subtree => "subtree",
        ComputerCaptureStatus::ScreenRecordingRequired => "screen_recording_required",
        ComputerCaptureStatus::IncompleteScan => "incomplete_scan",
        ComputerCaptureStatus::SecureContent => "secure_content",
        ComputerCaptureStatus::Unavailable => "unavailable",
    }
}

fn ocr_name(status: ComputerOcrStatus) -> &'static str {
    match status {
        ComputerOcrStatus::NotRequested => "not_requested",
        ComputerOcrStatus::NoImage => "no_image",
        ComputerOcrStatus::Unsupported => "unsupported",
        ComputerOcrStatus::Busy => "busy",
        ComputerOcrStatus::Pending => "pending",
        ComputerOcrStatus::Ready => "ready",
        ComputerOcrStatus::NoText => "no_text",
        ComputerOcrStatus::Failed => "failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ControlId;

    fn element(id: &str, role: &str, depth: u16) -> ComputerElement {
        ComputerElement {
            id: id.to_owned().try_into().unwrap(),
            role: role.to_owned(),
            label: String::new(),
            value: None,
            depth,
            actions: Vec::new(),
            state: None,
            semantic_actions: Vec::new(),
        }
    }

    fn observation(elements: Vec<ComputerElement>) -> ComputerObservation {
        ComputerObservation {
            id: "observation-1".to_owned().try_into().unwrap(),
            target: ComputerTargetRef {
                runtime_id: "runtime-1".to_owned().try_into().unwrap(),
                target_id: "window-1".to_owned().try_into().unwrap(),
            },
            elements,
            screenshot: None,
            truncated: false,
        }
    }

    fn render(elements: Vec<ComputerElement>, budget: usize, focus: Option<Focus<'_>>) -> String {
        annotate_observation(
            &observation(elements),
            ObservationAnnotation {
                delta_base: None,
                capture: None,
                ocr: None,
                focus,
                budget,
            },
        )
    }

    #[test]
    fn annotation_uses_integer_ids_and_hyphenated_actions() {
        let mut field = element("19", "AXTextField", 1);
        field.label = "ArchGuard".into();
        field.value = Some("ArchGuard".into());
        field.semantic_actions = vec![ComputerSemanticAction::ShowMenu, ComputerSemanticAction::Confirm];
        field.state = Some(ComputerElementState {
            enabled: true,
            secure: false,
            focused: true,
            value_settable: true,
            selected: Some(true),
            expanded: None,
        });
        let mut button = element("4", "AXButton", 1);
        button.label = "New Note".into();
        button.semantic_actions = vec![ComputerSemanticAction::Press, ComputerSemanticAction::ShowMenu];
        button.state = Some(ComputerElementState {
            enabled: false,
            secure: false,
            focused: false,
            value_settable: false,
            selected: None,
            expanded: None,
        });
        let mut window = element("window", "AXWindow", 0);
        window.label = "Notes".into();
        window.semantic_actions = vec![ComputerSemanticAction::Press];
        let lines: Vec<_> = render(vec![window, field, button], DEFAULT_BUDGET, None).lines().map(str::to_owned).collect();
        assert_eq!(lines[1], "[window] AXWindow name=\"Notes\" actions=press");
        assert_eq!(
            lines[2],
            " [19] AXTextField name=\"ArchGuard\" selected focused settable actions=show-menu,confirm"
        );
        assert_eq!(lines[3], " [4] AXButton name=\"New Note\" disabled actions=show-menu");
        assert_eq!(lines.last().map(String::as_str), Some("snapshot_id=observation-1"));
        assert_eq!(ControlId(19).reference().as_str(), "19");
    }

    #[test]
    fn a_cut_child_page_names_the_next_child_offset() {
        let mut nodes = vec![element("outline", "AXOutline", 0)];
        nodes[0].label = "Folders".into();
        for index in 0..6 {
            let mut row = element(&index.to_string(), "AXRow", 1);
            row.label = format!("folder {index} {}", "x".repeat(40));
            nodes.push(row);
        }
        let text = render(nodes, 420, None);
        assert!(text.contains("[outline] AXOutline name=\"Folders\""));
        assert!(text.contains("from child_offset"));
        assert!(text.contains("snapshot_id and child_offset"));
        assert!(text.ends_with("snapshot_id=observation-1"));
        assert!(text.len() <= 420, "{}", text.len());
    }

    #[test]
    fn a_large_child_stays_visible_when_a_sibling_remains() {
        let mut window = element("window", "AXWindow", 0);
        window.label = "Notes".into();
        let mut group = element("group", "AXGroup", 1);
        group.label = "Folders".into();
        let mut nodes = vec![window, group];
        for index in 0..180 {
            let mut row = element(&format!("r{index}"), "AXRow", 2);
            row.label = "x".repeat(80);
            nodes.push(row);
        }
        let mut sibling = element("sibling", "AXGroup", 1);
        sibling.label = "Other".into();
        nodes.push(sibling);
        let text = render(nodes, 900, None);
        assert!(text.contains("[group]"), "{text}");
        assert!(text.contains("[sibling]") || text.contains("child_offset 1"), "{text}");
        assert!(!text.contains("from child_offset 0"), "{text}");
        assert!(text.len() <= 900, "{}", text.len());
    }

    #[test]
    fn child_offset_pages_one_element_and_rejects_a_start_past_the_end() {
        let nodes = vec![element("outline", "AXOutline", 0), element("0", "AXRow", 1), element("1", "AXRow", 1)];
        let page = render(nodes.clone(), DEFAULT_BUDGET, Some(Focus { element_id: "outline", child_offset: 1 }));
        assert!(!page.contains("[0]"));
        assert!(page.contains("[1]"));
        assert!(page.contains("snapshot_id=observation-1"));
        let past = render(nodes, DEFAULT_BUDGET, Some(Focus { element_id: "outline", child_offset: 4 }));
        assert!(past.starts_with("accessibility tree\n4 is past the last child of [outline]\n"));
    }
}
