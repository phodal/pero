//! Agent Finder — macOS Finder for agents and the documents their tools wrote.
//!
//! Gallery owns `AgentFinderState` and calls `new`, `tick` (every 50 ms), and
//! `agent_finder_view`. `auto` runs the 1.6 s demo step. A click or key takes
//! that step over. `tick` still advances, so the folder stamp keeps pulsing.
//! `path` is the folder stack, `selection` the item key, `view_list` icons or list.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_finder_draw as art;
use super::gallery::Gallery;
use super::lanes::Look;
use art::Glyph;

pub(crate) const TITLE: &str = "Launch v2.4";
pub(crate) const SUB: &str = "Started today, 08:52 · running for 1 h 48 min";

struct Ag {
    id: &'static str,
    name: &'static str,
    status: u8,
    model: &'static str,
    logo: u8,
    task: &'static str,
    tokens: u32,
    cost: f32,
    updated: &'static str,
    parent: Option<&'static str>,
}

pub(crate) struct Fl {
    pub(crate) owner: &'static str,
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) tool: &'static str,
    pub(crate) logo: u8,
    pub(crate) detail: &'static str,
    pub(crate) size: &'static str,
    pub(crate) duration: &'static str,
    pub(crate) updated: &'static str,
    pub(crate) failed: bool,
    pub(crate) request: &'static str,
    pub(crate) response: &'static str,
}

const AGENTS: &[Ag] = &[
    Ag { id: "planner", name: "Planner", status: 0, model: "Claude Opus 5.5", logo: 0, task: "Ship v2.4 – the invoice rounding fix, its changelog and the help article.", tokens: 0, cost: 0., updated: "Now", parent: None },
    Ag { id: "researcher", name: "Researcher", status: 2, model: "Claude Sonnet 5.5", logo: 0, task: "Find why invoice totals sometimes differ by a cent.", tokens: 18240, cost: 0.21, updated: "Today, 09:12", parent: Some("planner") },
    Ag { id: "spec", name: "Spec Writer", status: 2, model: "Claude Sonnet 5.5", logo: 0, task: "Write the spec for rounding once per invoice.", tokens: 9120, cost: 0.11, updated: "Today, 09:24", parent: Some("planner") },
    Ag { id: "coder", name: "Coder", status: 0, model: "GPT-5.5 Codex", logo: 1, task: "Round once per invoice instead of per line, with tests.", tokens: 0, cost: 0., updated: "Now", parent: None },
    Ag { id: "tests", name: "Test Runner", status: 0, model: "GPT-5.5 mini", logo: 1, task: "Run the billing suite on every change.", tokens: 0, cost: 0.08, updated: "Now", parent: Some("coder") },
    Ag { id: "linter", name: "Linter", status: 2, model: "GPT-5.5 mini", logo: 1, task: "Keep the diff clean.", tokens: 2410, cost: 0.01, updated: "Today, 10:02", parent: Some("coder") },
    Ag { id: "migrator", name: "Migrator", status: 1, model: "GPT-5.5", logo: 1, task: "Backfill rounded totals for 4,812 open invoices – waiting for your OK.", tokens: 6720, cost: 0.09, updated: "4 min ago", parent: Some("coder") },
    Ag { id: "schema", name: "Schema Diff", status: 2, model: "GPT-5.5 mini", logo: 1, task: "Compare the invoices table before and after.", tokens: 1880, cost: 0.01, updated: "Today, 10:11", parent: Some("migrator") },
    Ag { id: "writer", name: "Writer", status: 1, model: "Gemini 3 Pro", logo: 2, task: "The changelog entry and the help article – waiting for the two screenshots the Screenshot Bot couldn't take.", tokens: 22650, cost: 0.34, updated: "Today, 10:47", parent: None },
    Ag { id: "translator", name: "Translator", status: 2, model: "Gemini 3 Flash", logo: 2, task: "German, French and Japanese.", tokens: 15200, cost: 0.06, updated: "Today, 10:52", parent: Some("writer") },
    Ag { id: "screens", name: "Screenshot Bot", status: 3, model: "Gemini 3 Flash", logo: 2, task: "Capture the new invoice view – the staging login expired.", tokens: 3110, cost: 0.02, updated: "Today, 10:47", parent: Some("writer") },
    Ag { id: "reviewer", name: "Reviewer", status: 1, model: "Claude Opus 5.5", logo: 0, task: "Review PR #482 once the tests pass.", tokens: 0, cost: 0., updated: "Queued", parent: None },
    Ag { id: "release", name: "Release", status: 4, model: "Claude Sonnet 5.5", logo: 0, task: "Deploy to staging, then production after sign-off.", tokens: 0, cost: 0., updated: "Not started", parent: None },
    Ag { id: "deploy", name: "Deploy Bot", status: 4, model: "Claude Sonnet 5.5", logo: 0, task: "Vercel – staging and production.", tokens: 0, cost: 0., updated: "Not started", parent: Some("release") },
    Ag { id: "support", name: "Support Agent", status: 4, model: "Gemini 3 Flash", logo: 2, task: "Answer billing questions after the release.", tokens: 0, cost: 0., updated: "Not started", parent: None },
];

pub(crate) const FILES: &[Fl] = &[
    Fl { owner: "planner", id: "plan", name: "Release plan.pdf", tool: "notion.create_page", logo: 3, detail: "Five steps from the fix to production, with who signs off.", size: "212 KB", duration: "2.1 s", updated: "Today, 08:58", failed: false, request: "{\n  \"parent\": \"Launch v2.4\",\n  \"title\": \"Release plan\"\n}", response: "Created page “Release plan”\n1. Fix rounding – Coder\n2. Changelog & help – Writer\n3. Review PR #482 – Reviewer\n4. Backfill 4,812 invoices – Migrator\n5. Staging, then production – Release" },
    Fl { owner: "planner", id: "issue", name: "BIL-482.json", tool: "linear.get_issue", logo: 6, detail: "Invoice totals off by 1¢ when a line has three decimals.", size: "6 KB", duration: "0.4 s", updated: "Today, 08:52", failed: false, request: "{ \"id\": \"BIL-482\" }", response: "{\n  \"title\": \"Invoice total off by 1¢\",\n  \"priority\": \"High\",\n  \"reports\": 3,\n  \"label\": \"billing\"\n}" },
    Fl { owner: "researcher", id: "search", name: "search_code.json", tool: "github.search_code", logo: 4, detail: "“round(” in billing/ – 14 matches in 6 files.", size: "18 KB", duration: "1.2 s", updated: "Today, 09:04", failed: false, request: "{\n  \"q\": \"round( path:billing/\",\n  \"repo\": \"acme/app\"\n}", response: "{\n  \"total_count\": 14,\n  \"items\": [\n    \"billing/totals.ts:42\",\n    \"billing/totals.ts:88\",\n    \"billing/tax.ts:17\",\n    \"…11 more\"\n  ]\n}" },
    Fl { owner: "researcher", id: "thread", name: "#billing thread.pdf", tool: "slack.read_thread", logo: 5, detail: "Three customers reporting a cent off since the 2.3 release.", size: "96 KB", duration: "0.8 s", updated: "Today, 09:06", failed: false, request: "{ \"channel\": \"#billing\", \"ts\": \"1764058210.4\" }", response: "3 customers: “Invoice says $48.01, the PDF says $48.00.”\nFirst report: Nov 18, the day 2.3 shipped." },
    Fl { owner: "researcher", id: "spec", name: "Billing rules.pdf", tool: "notion.fetch_page", logo: 3, detail: "How taxes and discounts round today.", size: "1.4 MB", duration: "1.6 s", updated: "Today, 09:09", failed: false, request: "{ \"page\": \"Billing rules\" }", response: "Taxes are added per line, then rounded.\nDiscounts are applied before tax." },
    Fl { owner: "spec", id: "spec", name: "Rounding spec.md", tool: "notion.create_page", logo: 3, detail: "Round once per invoice, half to even, after tax.", size: "8 KB", duration: "1.1 s", updated: "Today, 09:24", failed: false, request: "{\n  \"parent\": \"Specs\",\n  \"title\": \"Rounding spec\"\n}", response: "Round once per invoice, after tax,\nhalf to even. Lines keep full precision." },
    Fl { owner: "coder", id: "pr", name: "PR 482.diff", tool: "github.create_pull_request", logo: 4, detail: "billing/totals.ts and 4 tests – +128 −41.", size: "24 KB", duration: "2.8 s", updated: "Today, 10:06", failed: false, request: "{\n  \"head\": \"fix/invoice-rounding\",\n  \"base\": \"main\",\n  \"title\": \"Round once per invoice\"\n}", response: "{\n  \"number\": 482,\n  \"files\": 5,\n  \"additions\": 128,\n  \"deletions\": 41\n}" },
    Fl { owner: "tests", id: "run", name: "billing-suite.log", tool: "shell.run", logo: 7, detail: "npm test billing – 312 passed, running the last 24.", size: "64 KB", duration: "38 s", updated: "Now", failed: false, request: "$ npm test -- billing", response: "PASS billing/totals.test.ts (88)\nPASS billing/tax.test.ts (64)\nPASS billing/invoice.test.ts (160)\nRUNS billing/backfill.test.ts …" },
    Fl { owner: "linter", id: "lint", name: "lint-report.json", tool: "github.check_run", logo: 4, detail: "No problems in the changed files.", size: "3 KB", duration: "4.2 s", updated: "Today, 10:02", failed: false, request: "{ \"check\": \"lint\", \"ref\": \"fix/invoice-rounding\" }", response: "{ \"conclusion\": \"success\", \"problems\": 0 }" },
    Fl { owner: "migrator", id: "plan", name: "Backfill plan.pdf", tool: "linear.create_issue", logo: 6, detail: "BIL-490 – 4,812 open invoices, in batches of 500.", size: "148 KB", duration: "0.9 s", updated: "4 min ago", failed: false, request: "{\n  \"team\": \"BIL\",\n  \"title\": \"Backfill rounded totals\"\n}", response: "Created BIL-490\n4,812 open invoices, 10 batches of 500.\nNeeds your OK before it writes." },
    Fl { owner: "schema", id: "diff", name: "invoices.diff", tool: "github.compare", logo: 4, detail: "One new column, rounded_total, nullable.", size: "2 KB", duration: "0.6 s", updated: "Today, 10:11", failed: false, request: "{ \"base\": \"main\", \"head\": \"fix/invoice-rounding\", \"path\": \"db/schema\" }", response: "+ rounded_total numeric(12, 2) NULL" },
    Fl { owner: "writer", id: "article", name: "Help article.md", tool: "notion.update_page", logo: 3, detail: "“Why your invoice total changed” – 420 words.", size: "12 KB", duration: "1.3 s", updated: "Today, 10:40", failed: false, request: "{ \"page\": \"Why your invoice total changed\" }", response: "Updated – 420 words, 2 screenshots missing." },
    Fl { owner: "translator", id: "de", name: "Hilfeartikel.md", tool: "notion.create_page", logo: 3, detail: "German.", size: "13 KB", duration: "1.2 s", updated: "Today, 10:49", failed: false, request: "{ \"title\": \"Warum sich Ihre Rechnungssumme geändert hat\" }", response: "Created – 452 words." },
    Fl { owner: "translator", id: "ja", name: "ヘルプ記事.md", tool: "notion.create_page", logo: 3, detail: "Japanese.", size: "15 KB", duration: "1.4 s", updated: "Today, 10:52", failed: false, request: "{ \"title\": \"請求書の合計が変わった理由\" }", response: "Created – 1,210 characters." },
    Fl { owner: "screens", id: "shot", name: "staging-login.log", tool: "browser.open", logo: 8, detail: "staging.example.com/login – the session expired, 401.", size: "4 KB", duration: "12 s", updated: "Today, 10:47", failed: true, request: "GET https://staging.example.com/invoices/INV-2041", response: "401 Unauthorized\nThe session expired at 10:41.\nScreenshot not taken – sign in again and retry." },
];

struct Live {
    id: String,
    name: String,
    status: u8,
    model: &'static str,
    logo: u8,
    task: &'static str,
    tokens: u32,
    cost: f32,
    updated: String,
    progress: f32,
    parent: Option<String>,
}

pub(crate) struct Node {
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) agent: bool,
    pub(crate) status: u8,
    pub(crate) logo: u8,
    pub(crate) model: String,
    pub(crate) task: String,
    pub(crate) tokens: u32,
    pub(crate) cost: f32,
    pub(crate) updated: String,
    pub(crate) bar: Option<f32>,
    pub(crate) sub: usize,
    pub(crate) docs: usize,
    pub(crate) ext: String,
    pub(crate) kind: String,
    pub(crate) size: String,
    pub(crate) duration: String,
    pub(crate) failed: bool,
    pub(crate) owner: String,
    pub(crate) owner_name: String,
    pub(crate) stamp: String,
}

pub(crate) struct Cmd {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) danger: bool,
    pub(crate) mark: Glyph,
    pub(crate) keys: &'static str,
}

#[derive(Clone)]
pub(crate) struct Menu {
    pub(crate) key: String,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) at: usize,
}

pub(crate) struct Drag {
    pub(crate) key: String,
    base_x: f32,
    base_y: f32,
    x: f32,
    y: f32,
    px: f32,
    py: f32,
    pub(crate) moved: bool,
}

pub(crate) struct AgentFinderState {
    pub(crate) auto: bool,
    pub(crate) path: Vec<String>,
    pub(crate) selection: Option<String>,
    pub(crate) view_list: bool,
    pub(crate) tick: u32,
    pub(crate) step: u8,
    pub(crate) hist: Vec<Vec<String>>,
    pub(crate) at: usize,
    pub(crate) query: String,
    pub(crate) search_on: bool,
    pub(crate) open: Vec<String>,
    pub(crate) look: Option<String>,
    pub(crate) menu: Option<Menu>,
    removed: Vec<String>,
    overrides: Vec<(String, u8)>,
    copies: Vec<(String, u8)>,
    retried: Vec<String>,
    spots: Vec<(String, Vec<(String, f32, f32)>)>,
    pub(crate) drag: Option<Drag>,
    pub(crate) epoch: u32,
    pub(crate) wave: u32,
}

pub(crate) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub(crate) fn commas(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub(crate) fn money(v: f32) -> String {
    if v > 0. && v < 1. {
        format!("${v:.3}")
    } else {
        format!("${v:.2}")
    }
}

pub(crate) fn status_name(status: u8) -> &'static str {
    match status {
        0 => "Running",
        1 => "Waiting",
        2 => "Done",
        3 => "Failed",
        _ => "Idle",
    }
}

fn kind_of(name: &str) -> (String, String) {
    let ext = name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .chars()
        .take(5)
        .collect::<String>()
        .to_ascii_uppercase();
    let kind = match ext.as_str() {
        "PDF" => "PDF document".to_string(),
        "JSON" => "JSON file".to_string(),
        "LOG" => "Log file".to_string(),
        "MD" => "Markdown document".to_string(),
        "CSV" => "CSV file".to_string(),
        "TXT" => "Plain text".to_string(),
        "HTML" => "HTML document".to_string(),
        "PNG" => "PNG image".to_string(),
        "DIFF" => "Diff".to_string(),
        "YAML" => "YAML file".to_string(),
        "" => "Document".to_string(),
        _ => format!("{ext} file"),
    };
    (ext, kind)
}

pub(crate) fn pace_value(id: &str, step: u8) -> Option<f32> {
    let e = step as f32;
    let p = (0.60 + e * 0.02).min(0.96);
    match id {
        "planner" => Some((0.38 + e * 0.03).min(0.92)),
        "coder" => Some(p * 0.85),
        "tests" => Some(p),
        _ => None,
    }
}

fn pace_numbers(id: &str, step: u8, tokens: u32, cost: f32) -> (f32, u32, f32) {
    let e = step as f32;
    match id {
        "planner" => (
            (0.38 + e * 0.03).min(0.92),
            48210 + step as u32 * 312,
            1.42 + e * 0.01,
        ),
        "coder" => {
            let p = (0.60 + e * 0.02).min(0.96);
            (p * 0.85, 126400 + step as u32 * 1240, 2.86 + e * 0.03)
        }
        "tests" => {
            let p = (0.60 + e * 0.02).min(0.96);
            (p, 12880 + step as u32 * 220, 0.08)
        }
        _ => (f32::NAN, tokens, cost),
    }
}

fn materialize(state: &AgentFinderState, agent: &Ag) -> Live {
    let over = state
        .overrides
        .iter()
        .find(|s| s.0 == agent.id)
        .map(|s| s.1);
    let (progress, tokens, cost) = pace_numbers(agent.id, state.step, agent.tokens, agent.cost);
    Live {
        id: agent.id.to_string(),
        name: agent.name.to_string(),
        status: over.unwrap_or(agent.status),
        model: agent.model,
        logo: agent.logo,
        task: agent.task,
        tokens,
        cost,
        updated: match over {
            Some(4) => "Paused".to_string(),
            Some(0) => "Now".to_string(),
            _ => agent.updated.to_string(),
        },
        progress,
        parent: agent.parent.map(str::to_string),
    }
}

fn brood(state: &AgentFinderState, parent: Option<&str>) -> Vec<Live> {
    let mut out = Vec::new();
    for agent in AGENTS {
        let same = match (agent.parent, parent) {
            (None, None) => true,
            (Some(p), Some(q)) => p == q,
            _ => false,
        };
        if !same || state.removed.iter().any(|id| id == agent.id) {
            continue;
        }
        let live = materialize(state, agent);
        let copies = state
            .copies
            .iter()
            .find(|c| c.0 == agent.id)
            .map(|c| c.1)
            .unwrap_or(0);
        let origin = live.name.clone();
        let parent = live.parent.clone();
        out.push(live);
        for n in 0..copies {
            out.push(Live {
                id: format!("{}-copy-{}", agent.id, n + 1),
                name: if n == 0 {
                    format!("{origin} copy")
                } else {
                    format!("{origin} copy {}", n + 1)
                },
                status: 4,
                model: agent.model,
                logo: agent.logo,
                task: agent.task,
                tokens: 0,
                cost: 0.,
                updated: "Not started".to_string(),
                progress: f32::NAN,
                parent: parent.clone(),
            });
        }
    }
    out
}

fn live_by_id(state: &AgentFinderState, id: &str) -> Option<Live> {
    let origin = id.split("-copy-").next().unwrap_or(id);
    let parent = AGENTS
        .iter()
        .find(|a| a.id == origin)
        .and_then(|a| a.parent);
    brood(state, parent).into_iter().find(|a| a.id == id)
}

pub(crate) fn file_state<'a>(state: &AgentFinderState, file: &'a Fl) -> (bool, &'a str, String) {
    let key = format!("{}/{}", file.owner, file.id);
    if state.retried.iter().any(|k| k == &key) {
        (false, "200 OK – screenshot saved", "Now".to_string())
    } else {
        (file.failed, file.response, file.updated.to_string())
    }
}

fn agent_node(state: &AgentFinderState, agent: &Live) -> Node {
    let sub = brood(state, Some(&agent.id)).len();
    let docs = FILES.iter().filter(|f| f.owner == agent.id).count();
    let bar = if agent.status == 0 {
        Some(if agent.progress.is_nan() {
            0.08
        } else {
            agent.progress
        })
    } else {
        None
    };
    Node {
        key: agent.id.clone(),
        name: agent.name.clone(),
        agent: true,
        status: agent.status,
        logo: agent.logo,
        model: agent.model.to_string(),
        task: agent.task.to_string(),
        tokens: agent.tokens,
        cost: agent.cost,
        updated: agent.updated.clone(),
        bar,
        sub,
        docs,
        ext: String::new(),
        kind: String::new(),
        size: String::new(),
        duration: String::new(),
        failed: false,
        owner: String::new(),
        owner_name: String::new(),
        stamp: agent.id.clone(),
    }
}

fn file_node(state: &AgentFinderState, file: &Fl) -> Node {
    let (failed, _, updated) = file_state(state, file);
    let (ext, kind) = kind_of(file.name);
    let owner_name = live_by_id(state, file.owner)
        .map(|a| a.name)
        .unwrap_or_else(|| file.owner.to_string());
    Node {
        key: format!("{}/{}", file.owner, file.id),
        name: file.name.to_string(),
        agent: false,
        status: if failed { 3 } else { 2 },
        logo: file.logo,
        model: file.tool.to_string(),
        task: file.detail.to_string(),
        tokens: 0,
        cost: 0.,
        updated,
        bar: None,
        sub: 0,
        docs: 0,
        ext,
        kind,
        size: file.size.to_string(),
        duration: file.duration.to_string(),
        failed,
        owner: file.owner.to_string(),
        owner_name,
        stamp: String::new(),
    }
}

pub(crate) fn lookup(state: &AgentFinderState, key: &str) -> Option<Node> {
    if let Some((owner, id)) = key.split_once('/') {
        return FILES
            .iter()
            .find(|f| f.owner == owner && f.id == id)
            .map(|f| file_node(state, f));
    }
    live_by_id(state, key).map(|a| agent_node(state, &a))
}

pub(crate) fn listing(state: &AgentFinderState, parent: Option<&str>) -> Vec<Node> {
    let mut nodes = Vec::new();
    for agent in brood(state, parent) {
        nodes.push(agent_node(state, &agent));
    }
    if let Some(owner) = parent {
        for file in FILES.iter().filter(|f| f.owner == owner) {
            nodes.push(file_node(state, file));
        }
    }
    let q = state.query.trim().to_lowercase();
    if q.is_empty() {
        return nodes;
    }
    nodes
        .into_iter()
        .filter(|n| {
            n.name.to_lowercase().contains(&q)
                || n.model.to_lowercase().contains(&q)
                || n.task.to_lowercase().contains(&q)
        })
        .collect()
}

pub(crate) fn rows(state: &AgentFinderState) -> Vec<(Node, usize)> {
    fn walk(
        state: &AgentFinderState,
        parent: Option<&str>,
        depth: usize,
        out: &mut Vec<(Node, usize)>,
    ) {
        for node in listing(state, parent) {
            let descend = node.agent
                && state.query.trim().is_empty()
                && node.sub + node.docs > 0
                && state.open.iter().any(|k| k == &node.key);
            let key = node.key.clone();
            out.push((node, depth));
            if descend {
                walk(state, Some(&key), depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(state, state.path.last().map(String::as_str), 0, &mut out);
    out
}

pub(crate) fn folder_line(sub: usize, docs: usize) -> String {
    let mut parts = Vec::new();
    if sub > 0 || docs == 0 {
        parts.push(plural(sub, "subagent", "subagents"));
    }
    if docs > 0 {
        parts.push(plural(docs, "document", "documents"));
    }
    parts.join(", ")
}

pub(crate) fn tally(state: &AgentFinderState, root: Option<&str>) -> (u32, u32, u32, u32, f32) {
    fn walk(
        state: &AgentFinderState,
        id: &str,
        agents: &mut u32,
        calls: &mut u32,
        failed: &mut u32,
        tokens: &mut u32,
        cost: &mut f32,
    ) {
        let Some(agent) = live_by_id(state, id) else {
            return;
        };
        *agents += 1;
        *tokens += agent.tokens;
        *cost += agent.cost;
        for file in FILES.iter().filter(|f| f.owner == id) {
            *calls += 1;
            let key = format!("{}/{}", file.owner, file.id);
            if file.failed && !state.retried.iter().any(|k| k == &key) {
                *failed += 1;
            }
        }
        for child in brood(state, Some(id)) {
            walk(state, &child.id, agents, calls, failed, tokens, cost);
        }
    }
    let (mut agents, mut calls, mut failed, mut tokens, mut cost) = (0, 0, 0, 0, 0.);
    if let Some(id) = root {
        walk(
            state,
            id,
            &mut agents,
            &mut calls,
            &mut failed,
            &mut tokens,
            &mut cost,
        );
    } else {
        for agent in brood(state, None) {
            walk(
                state,
                &agent.id,
                &mut agents,
                &mut calls,
                &mut failed,
                &mut tokens,
                &mut cost,
            );
        }
    }
    (agents, calls, failed, tokens, cost)
}

pub(crate) fn layout_at(state: &AgentFinderState, nodes: &[Node]) -> Vec<(f32, f32)> {
    let (cw, ch, pad_x, pad_y, row_h, width) = (104.0f32, 118.0, 16.0, 18.0, 124.0, 640.0);
    let cols = ((width - 2. * pad_x) / (cw + 4.)).floor().max(1.);
    let step = (width - 2. * pad_x) / cols;
    let grid = |i: usize| {
        let col = i as f32 % cols;
        let row = (i as f32 / cols).floor();
        (
            (pad_x + col * step + (step - cw) / 2.).round(),
            pad_y + row * row_h,
        )
    };
    let saved = state.spots.iter().find(|s| s.0 == state.path.join("/"));
    let mut out = vec![(0., 0.); nodes.len()];
    let mut taken = Vec::new();
    let mut used = vec![false; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        if let Some(list) = saved {
            if let Some(p) = list.1.iter().find(|p| p.0 == node.key) {
                let spot = (p.1.clamp(0., width - cw).round(), p.2.max(0.).round());
                out[i] = spot;
                taken.push(spot);
                used[i] = true;
            }
        }
    }
    let mut n = 0usize;
    for i in 0..nodes.len() {
        if used[i] {
            continue;
        }
        loop {
            let spot = grid(n);
            n += 1;
            let clear = taken
                .iter()
                .all(|p| (p.0 - spot.0).abs() > cw * 0.6 || (p.1 - spot.1).abs() > ch * 0.6);
            if clear || n > 500 {
                out[i] = spot;
                taken.push(spot);
                break;
            }
        }
    }
    if let Some(drag) = &state.drag {
        if let Some(i) = nodes.iter().position(|n| n.key == drag.key) {
            out[i] = (drag.x, drag.y);
        }
    }
    out
}

pub(crate) fn menu_of(state: &AgentFinderState, key: &str) -> Vec<Cmd> {
    let Some(node) = lookup(state, key) else {
        return Vec::new();
    };
    let mut cmds = Vec::new();
    let sep = || Cmd {
        id: "sep",
        label: "",
        danger: false,
        mark: Glyph::Close,
        keys: "",
    };
    if node.agent {
        cmds.push(Cmd {
            id: "open",
            label: "Open",
            danger: false,
            mark: Glyph::Forward,
            keys: "⌘O",
        });
        cmds.push(Cmd {
            id: "info",
            label: "Get Info",
            danger: false,
            mark: Glyph::Info,
            keys: "⌘I",
        });
        cmds.push(sep());
        if node.status == 0 {
            cmds.push(Cmd {
                id: "pause",
                label: "Pause agent",
                danger: false,
                mark: Glyph::Pause,
                keys: "",
            });
            cmds.push(Cmd {
                id: "restart",
                label: "Restart",
                danger: false,
                mark: Glyph::Again,
                keys: "",
            });
        } else if node.status == 2 {
            cmds.push(Cmd {
                id: "start",
                label: "Run again",
                danger: false,
                mark: Glyph::Again,
                keys: "",
            });
        } else if node.status == 3 {
            cmds.push(Cmd {
                id: "start",
                label: "Retry",
                danger: false,
                mark: Glyph::Again,
                keys: "",
            });
        } else {
            cmds.push(Cmd {
                id: "start",
                label: "Start agent",
                danger: false,
                mark: Glyph::Play,
                keys: "",
            });
        }
        cmds.push(Cmd {
            id: "duplicate",
            label: "Duplicate",
            danger: false,
            mark: Glyph::Duplicate,
            keys: "⌘D",
        });
        cmds.push(Cmd {
            id: "copy-id",
            label: "Copy agent ID",
            danger: false,
            mark: Glyph::Duplicate,
            keys: "",
        });
        cmds.push(sep());
        cmds.push(Cmd {
            id: "remove",
            label: "Stop and remove",
            danger: true,
            mark: Glyph::Trash,
            keys: "",
        });
    } else {
        cmds.push(Cmd {
            id: "quick-look",
            label: "Quick Look",
            danger: false,
            mark: Glyph::Eye,
            keys: "Space",
        });
        cmds.push(Cmd {
            id: "info",
            label: "Get Info",
            danger: false,
            mark: Glyph::Info,
            keys: "⌘I",
        });
        cmds.push(sep());
        if node.failed {
            cmds.push(Cmd {
                id: "retry",
                label: "Retry call",
                danger: false,
                mark: Glyph::Again,
                keys: "",
            });
        }
        cmds.push(Cmd {
            id: "copy-request",
            label: "Copy request",
            danger: false,
            mark: Glyph::Duplicate,
            keys: "",
        });
        cmds.push(Cmd {
            id: "copy-response",
            label: if node.failed {
                "Copy error"
            } else {
                "Copy response"
            },
            danger: false,
            mark: Glyph::Duplicate,
            keys: "",
        });
        cmds.push(sep());
        cmds.push(Cmd {
            id: "remove",
            label: "Delete",
            danger: true,
            mark: Glyph::Trash,
            keys: "",
        });
    }
    cmds
}

impl AgentFinderState {
    pub(super) fn new() -> Self {
        Self {
            auto: true,
            path: Vec::new(),
            selection: None,
            view_list: false,
            tick: 0,
            step: 0,
            hist: vec![Vec::new()],
            at: 0,
            query: String::new(),
            search_on: false,
            open: Vec::new(),
            look: None,
            menu: None,
            removed: Vec::new(),
            overrides: Vec::new(),
            copies: Vec::new(),
            retried: Vec::new(),
            spots: Vec::new(),
            drag: None,
            epoch: 0,
            wave: 0,
        }
    }

    pub(super) fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.auto && self.tick % 32 == 0 {
            self.step = (self.step + 1) % 18;
        }
    }

    pub(crate) fn take(&mut self) {
        self.auto = false;
    }

    fn arrive(&mut self, prev: Vec<String>, path: Vec<String>, clear_query: bool) {
        self.selection = if prev.len() > path.len() {
            prev.get(path.len()).cloned()
        } else {
            None
        };
        self.path = path;
        self.open.clear();
        self.look = None;
        self.menu = None;
        self.drag = None;
        if clear_query {
            self.query.clear();
        }
        self.epoch = self.epoch.wrapping_add(1);
    }

    pub(crate) fn navigate(&mut self, path: Vec<String>, clear_query: bool) {
        if self.path == path {
            return;
        }
        let prev = self.path.clone();
        self.hist.truncate(self.at + 1);
        self.hist.push(path);
        self.at = self.hist.len() - 1;
        let next = self.hist[self.at].clone();
        self.arrive(prev, next, clear_query);
    }

    pub(crate) fn history(&mut self, at: usize) {
        if at == self.at || at >= self.hist.len() {
            return;
        }
        let prev = self.path.clone();
        self.at = at;
        let next = self.hist[at].clone();
        self.arrive(prev, next, false);
    }

    fn ancestry(&self, id: &str) -> Vec<String> {
        let mut chain = vec![id.to_string()];
        let mut cursor = id.to_string();
        for _ in 0..8 {
            let Some(parent) = live_by_id(self, &cursor).and_then(|a| a.parent) else {
                break;
            };
            chain.insert(0, parent.clone());
            cursor = parent;
        }
        chain
    }

    fn open_sel(&mut self) {
        let Some(key) = self.selection.clone() else {
            return;
        };
        self.menu = None;
        self.drag = None;
        if key.contains('/') {
            self.look = Some(key);
            self.wave = self.wave.wrapping_add(1);
            return;
        }
        if live_by_id(self, &key).is_some() {
            let path = self.ancestry(&key);
            self.navigate(path, true);
        }
    }

    fn ascend(&mut self) {
        if self.path.is_empty() {
            return;
        }
        let mut next = self.path.clone();
        next.pop();
        self.navigate(next, true);
    }

    pub(crate) fn pick(
        &mut self,
        key: &str,
        clicks: usize,
        right: bool,
        spot: (f32, f32),
        at: (f32, f32),
        pointer: (f32, f32),
        icons: bool,
    ) {
        self.take();
        self.search_on = false;
        self.selection = Some(key.to_string());
        if right {
            self.drag = None;
            let n = menu_of(self, key).len().max(1) as f32;
            let h = n * 30. + 12.;
            let x = at.0.min(640.);
            let y = if at.1 + h > 430. {
                (at.1 - h).max(8.)
            } else {
                at.1
            };
            self.menu = Some(Menu {
                key: key.to_string(),
                x,
                y,
                at: 0,
            });
            self.wave = self.wave.wrapping_add(1);
            return;
        }
        self.menu = None;
        if clicks >= 2 {
            self.drag = None;
            self.open_sel();
            return;
        }
        if icons {
            self.drag = Some(Drag {
                key: key.to_string(),
                base_x: spot.0,
                base_y: spot.1,
                x: spot.0,
                y: spot.1,
                px: pointer.0,
                py: pointer.1,
                moved: false,
            });
        } else {
            self.drag = None;
        }
    }

    pub(crate) fn drag_to(&mut self, x: f32, y: f32) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let (dx, dy) = (x - drag.px, y - drag.py);
        if dx.abs() > 4. || dy.abs() > 4. {
            drag.moved = true;
        }
        if drag.moved {
            drag.x = (drag.base_x + dx).clamp(0., 536.);
            drag.y = (drag.base_y + dy).max(0.);
        }
    }

    pub(crate) fn end_drag(&mut self) {
        let Some(drag) = self.drag.take() else { return };
        if !drag.moved {
            return;
        }
        let nodes = listing(self, self.path.last().map(String::as_str));
        let mut spots = layout_at(self, &nodes);
        if let Some(i) = nodes.iter().position(|n| n.key == drag.key) {
            spots[i] = (drag.x.clamp(0., 536.).round(), drag.y.max(0.).round());
        }
        let folder = self.path.join("/");
        let saved = nodes
            .into_iter()
            .zip(spots)
            .map(|(n, p)| (n.key, p.0, p.1))
            .collect();
        if let Some(slot) = self.spots.iter_mut().find(|s| s.0 == folder) {
            slot.1 = saved;
        } else {
            self.spots.push((folder, saved));
        }
    }

    fn set_status(&mut self, status: u8) {
        let Some(key) = self.selection.clone() else {
            return;
        };
        self.menu = None;
        if !AGENTS.iter().any(|a| a.id == key) {
            return;
        }
        if let Some(slot) = self.overrides.iter_mut().find(|s| s.0 == key) {
            slot.1 = status;
        } else {
            self.overrides.push((key, status));
        }
    }

    fn duplicate(&mut self) {
        let Some(key) = self.selection.clone() else {
            return;
        };
        self.menu = None;
        if !AGENTS.iter().any(|a| a.id == key) || self.removed.iter().any(|id| id == &key) {
            return;
        }
        if let Some(slot) = self.copies.iter_mut().find(|c| c.0 == key) {
            slot.1 = slot.1.saturating_add(1);
        } else {
            self.copies.push((key, 1));
        }
    }

    fn remove_sel(&mut self) {
        let Some(key) = self.selection.clone() else {
            return;
        };
        self.menu = None;
        if key.contains('/') || !AGENTS.iter().any(|a| a.id == key) {
            return;
        }
        self.removed.push(key);
        self.selection = None;
    }

    fn retry(&mut self) {
        let Some(key) = self.selection.clone() else {
            return;
        };
        self.menu = None;
        if key.contains('/') && !self.retried.iter().any(|k| k == &key) {
            self.retried.push(key);
        }
    }

    pub(crate) fn run(&mut self, id: &str) {
        self.menu = None;
        match id {
            "open" => self.open_sel(),
            "quick-look" => {
                if self.selection.as_ref().is_some_and(|k| k.contains('/')) {
                    self.look = self.selection.clone();
                    self.wave = self.wave.wrapping_add(1);
                }
            }
            "pause" => self.set_status(4),
            "start" | "restart" => self.set_status(0),
            "duplicate" => self.duplicate(),
            "remove" => self.remove_sel(),
            "retry" => self.retry(),
            _ => {}
        }
    }

    pub(crate) fn toggle(&mut self, key: &str) {
        if let Some(i) = self.open.iter().position(|k| k == key) {
            self.open.remove(i);
        } else {
            self.open.push(key.to_string());
        }
    }

    pub(crate) fn set_list(&mut self, list: bool) {
        if self.view_list == list {
            return;
        }
        self.take();
        self.view_list = list;
        self.epoch = self.epoch.wrapping_add(1);
    }

    fn menu_step(&mut self, down: bool) {
        let Some(key) = self.menu.as_ref().map(|m| m.key.clone()) else {
            return;
        };
        let n = menu_of(self, &key)
            .into_iter()
            .filter(|c| c.id != "sep")
            .count();
        let Some(menu) = self.menu.as_mut() else {
            return;
        };
        if n == 0 {
            return;
        }
        menu.at = if down {
            (menu.at + 1) % n
        } else {
            (menu.at + n - 1) % n
        };
    }

    fn menu_go(&mut self) {
        let Some(menu) = self.menu.clone() else {
            return;
        };
        let items: Vec<_> = menu_of(self, &menu.key)
            .into_iter()
            .filter(|c| c.id != "sep")
            .collect();
        let Some(cmd) = items.get(menu.at) else {
            return;
        };
        let id = cmd.id;
        self.selection = Some(menu.key);
        self.run(id);
    }

    fn nudge(&mut self, key: &str) {
        if self.view_list {
            let flat = rows(self);
            if flat.is_empty() {
                return;
            }
            let idx = self
                .selection
                .as_ref()
                .and_then(|s| flat.iter().position(|r| &r.0.key == s));
            match key {
                "home" => self.selection = Some(flat[0].0.key.clone()),
                "end" => self.selection = Some(flat.last().unwrap().0.key.clone()),
                "down" => {
                    let i = idx.map(|i| (i + 1).min(flat.len() - 1)).unwrap_or(0);
                    self.selection = Some(flat[i].0.key.clone());
                }
                "up" => {
                    let i = idx.map(|i| i.saturating_sub(1)).unwrap_or(0);
                    self.selection = Some(flat[i].0.key.clone());
                }
                "right" => {
                    if let Some(i) = idx {
                        if flat[i].0.agent
                            && flat[i].0.sub + flat[i].0.docs > 0
                            && self.query.trim().is_empty()
                        {
                            let id = flat[i].0.key.clone();
                            self.toggle(&id);
                        }
                    }
                }
                "left" => {
                    if let Some(i) = idx {
                        let id = flat[i].0.key.clone();
                        if self.open.iter().any(|k| k == &id) {
                            self.toggle(&id);
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        let nodes = listing(self, self.path.last().map(String::as_str));
        if nodes.is_empty() {
            return;
        }
        let spots = layout_at(self, &nodes);
        if key == "home" || key == "end" {
            let mut order: Vec<usize> = (0..nodes.len()).collect();
            order.sort_by(|&a, &b| {
                spots[a]
                    .1
                    .total_cmp(&spots[b].1)
                    .then(spots[a].0.total_cmp(&spots[b].0))
            });
            let i = if key == "home" {
                order[0]
            } else {
                *order.last().unwrap()
            };
            self.selection = Some(nodes[i].key.clone());
            return;
        }
        let Some(i) = self
            .selection
            .as_ref()
            .and_then(|s| nodes.iter().position(|n| &n.key == s))
        else {
            self.selection = Some(nodes[0].key.clone());
            return;
        };
        let (x, y) = spots[i];
        let mut best: Option<(usize, f32)> = None;
        for (j, _) in nodes.iter().enumerate() {
            if j == i {
                continue;
            }
            let (dx, dy) = (spots[j].0 - x, spots[j].1 - y);
            let (primary, secondary) = match key {
                "right" => (dx, dy),
                "left" => (-dx, dy),
                "down" => (dy, dx),
                "up" => (-dy, dx),
                _ => return,
            };
            if primary < 8. {
                continue;
            }
            let score = primary + secondary.abs() * 2.;
            if best.map(|(_, b)| score < b).unwrap_or(true) {
                best = Some((j, score));
            }
        }
        if let Some((j, _)) = best {
            self.selection = Some(nodes[j].key.clone());
        }
    }

    pub(crate) fn on_key(&mut self, key: &str, cmd: bool) {
        self.take();
        if self.menu.is_some() {
            match key {
                "escape" => self.menu = None,
                "down" => self.menu_step(true),
                "up" => self.menu_step(false),
                "enter" | "space" => self.menu_go(),
                _ => {}
            }
            return;
        }
        if self.look.is_some() && (key == "escape" || key == "space") {
            self.look = None;
            return;
        }
        if cmd && key == "o" {
            self.open_sel();
            return;
        }
        if cmd && key == "d" {
            self.duplicate();
            return;
        }
        if cmd && key == "i" {
            return;
        }
        match key {
            "escape" => self.selection = None,
            "enter" => self.open_sel(),
            "space" => {
                if self.selection.as_ref().is_some_and(|k| k.contains('/')) {
                    self.look = self.selection.clone();
                    self.wave = self.wave.wrapping_add(1);
                }
            }
            "backspace" => self.ascend(),
            "up" | "down" | "left" | "right" | "home" | "end" => self.nudge(key),
            _ => {}
        }
    }
}

pub(super) fn agent_finder_view(
    state: &AgentFinderState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    art::finder_view(state, look, cx)
}
