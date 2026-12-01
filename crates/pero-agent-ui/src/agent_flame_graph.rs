macro_rules! keep { ($($it:item)*) => { $($it)* }; }
#[rustfmt::skip]
keep! {
use std::sync::OnceLock;
use std::time::Duration;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::agent_flame_graph_mark::{glyph, Glyph};
use super::gallery::Gallery;
use super::lanes::Look;
const TICK_MS: f32 = 50.;
const SPEED: f32 = 1.25;
const CLOCK_START: f32 = 92_000.;
const CLOCK_END: f32 = 134_000.;
const CLOCK_RESET: f32 = 141_500.;
const RETRY_MS: f32 = 4_000.;
const ROW: f32 = 22.;
const BLOCK_H: f32 = 20.;
const VIEW_H: f32 = 220.;
const CARD_W: f32 = 800.;
const PLOT: f32 = 776.;
const OPT_W: f32 = 62.78;
const TIME_STEPS: [f32; 27] = [
    1., 2., 5., 10., 20., 50., 100., 200., 500., 1e3, 2e3, 5e3, 1e4, 15e3, 3e4, 6e4, 12e4, 3e5,
    6e5, 9e5, 18e5, 36e5, 72e5, 108e5, 216e5, 432e5, 864e5,
];
const PIXEL_DELAY: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];
#[derive(Clone, Copy, PartialEq, Eq)] enum Metric { Time, Tokens, Cost }
#[derive(Clone, Copy, PartialEq, Eq)] enum Kind { Agent, Llm, Tool }
#[derive(Clone, Copy, PartialEq, Eq)] enum Brand { Claude, OpenAi, Gemini, GitHub, Notion, Slack, Linear, Shell, None }
struct Rec { id: &'static str, name: &'static str, kind: Kind, brand: Brand, parent: i16, start: f32, end: f32, tokens: f32, cost: f32, model: &'static str, detail: &'static str, error: &'static str }
const RAW: &str = "\
orchestrator|Orchestrator|a|c|-1|0|134000|0|0|claude-opus-4.5||\no-plan|claude-opus-4.5|m|c|0|300|4200|6200|0.615||Split “Ship v2.4” into a plan for four agents|
o-1|linear.list_issues|t|i|1|1400|2600|0|0||milestone: v2.4 · 23 issues|\nplanner|Planner|a|c|0|4500|21000|0|0|claude-sonnet-4.5||
p-1|claude-sonnet-4.5|m|c|3|4800|11200|14800|0.21||Read the v2.4 milestone and draft the release plan|\np-1a|notion.fetch_page|t|n|4|7000|8600|0|0||Release checklist|
p-1b|linear.list_issues|t|i|4|8900|10300|0|0||label: breaking|\np-4|claude-sonnet-4.5|m|c|3|11600|20600|11600|0.17||Order the work and hand it out|
p-4a|linear.update_issue|t|i|7|17600|19200|0|0||23 issues → v2.4 board|\nresearcher|Researcher|a|o|0|21500|52000|0|0|gpt-5||
r-1|github.search_code|t|h|9|22000|25500|0|0||useStream( · 41 results|\nr-2|gpt-5|m|o|9|25800|33000|18400|0.29||Which call sites break with the new stream API?|
r-2a|github.get_file|t|h|11|29500|30600|0|0||src/stream.ts|\nr-2b|github.get_file|t|h|11|30900|32200|0|0||src/client.ts|
scout|Docs Scout|a|g|9|33300|45000|0|0|gemini-2.5-pro||\nr-3a|notion.search|t|n|14|33600|35400|0|0||“streaming” in Engineering docs|
r-3b|gemini-2.5-pro|m|g|14|35700|41800|40100|0.58||Summarise 14 docs pages for breaking changes|\nr-3c|notion.fetch_page|t|n|16|37200|38600|0|0||Streaming guide|
r-3d|notion.fetch_page|t|n|16|38900|40300|0|0||Migrating to v2|\nlinks|Link Checker|a|o|14|42000|44800|0|0|gpt-5-mini||
r-3e|gpt-5-mini|m|o|19|42200|44600|1800|0.005||Check every link in the changed docs|\nr-3f|github.get_file|t|h|20|43000|44200|0|0||docs/links.json|
r-4|github.get_file|t|h|9|45300|47200|0|0||packages/sdk/CHANGELOG.md|\nr-5|gpt-5-mini|m|o|9|47500|51600|6100|0.02||Write the findings for the Coder|
coder|Coder|a|c|0|52500|123500|0|0|claude-sonnet-4.5||\nc-1|claude-sonnet-4.5|m|c|24|53000|64000|30900|0.58||Write the patch for 9 files|
c-1a|github.get_file|t|h|25|55000|56400|0|0||src/stream.ts|\nc-1b|github.search_code|t|h|25|57000|59000|0|0||onChunk( · 12 results|
c-1c|github.update_file|t|h|25|61000|63000|0|0||9 files|\nc-2|github.create_branch|t|h|24|64200|65400|0|0||release/v2.4|
c-3|shell.run|t|e|24|65600|72000|0|0||pnpm install|\ntests|Test Runner|a|c|24|72500|112000|0|0|claude-haiku-4.5||
t-1|shell.run|t|e|31|73000|80000|0|0||pnpm test|3 tests failed in stream.test.ts – timeout after 5000ms\nfixer|Fixer|a|c|31|80300|106000|0|0|claude-sonnet-4.5||
repro|Repro|a|c|33|80500|95000|0|0|claude-haiku-4.5||\nx-1|claude-haiku-4.5|m|c|34|80700|84500|2600|0.01||Make the timeout happen on purpose|
x-1a|shell.run|t|e|35|81400|84200|0|0||pnpm test stream --repeat 20|\nbisect|Bisect|a|c|34|84800|94800|0|0|claude-haiku-4.5||
x-2|claude-haiku-4.5|m|c|37|85000|88000|2100|0.01||Find the commit that broke it|\nx-2a|shell.run|t|e|38|85900|87700|0|0||git bisect start v2.3 HEAD|
shard-1|Shard 1|a|c|37|88300|91400|0|0|claude-haiku-4.5||\nx-3|claude-haiku-4.5|m|c|40|88400|91200|1400|0.005||Run the first half of the commits|
x-3a|shell.run|t|e|41|89000|91000|0|0||git bisect run pnpm test|\nshard-2|Shard 2|a|c|37|91600|94600|0|0|claude-haiku-4.5||
x-4|claude-haiku-4.5|m|c|43|91700|94400|1400|0.005||Run the second half of the commits|\nx-4a|shell.run|t|e|44|92300|94200|0|0||git bisect run pnpm test|
f-1|claude-sonnet-4.5|m|c|33|95300|102000|8200|0.11||Patch the stream timeout|\nf-1a|github.get_file|t|h|46|96400|97600|0|0||src/stream.ts|
f-1b|github.update_file|t|h|46|100000|101600|0|0||src/stream.ts|\nf-2|shell.run|t|e|33|102300|105800|0|0||pnpm test stream|
t-3|shell.run|t|e|31|106300|111800|0|0||pnpm test|\nlinter|Linter|a|c|24|112200|117600|0|0|claude-haiku-4.5||
l-1|shell.run|t|e|51|112400|115000|0|0||pnpm lint --fix|\nl-2|claude-haiku-4.5|m|c|51|115200|117400|4100|0.015||Explain the two rules it couldn’t fix|
c-6|claude-sonnet-4.5|m|c|24|117800|121800|19700|0.47||Review the diff and write the PR body|\nc-6a|github.get_file|t|h|54|118400|119600|0|0||the full diff|
c-7|github.create_pr|t|h|24|122000|123300|0|0||#1482 Ship v2.4|\nwriter|Writer|a|g|0|124000|134000|0|0|gemini-2.5-flash||
w-1|gemini-2.5-flash|m|g|57|124300|128000|9800|0.02||Write the changelog|\nw-1a|notion.fetch_page|t|n|58|125200|126400|0|0||Changelog template|
notes|Release Notes|a|g|57|128200|131400|0|0|gemini-2.5-flash||\nw-2|gemini-2.5-flash|m|g|60|128400|131200|3200|0.005||Turn the changelog into release notes|
w-2a|notion.update_page|t|n|61|129800|131000|0|0||Release notes · v2.4|\nw-3|slack.post_message|t|s|57|131600|133600|0|0||#releases · “v2.4 is out”|
";
fn tree() -> &'static [Rec] {
    static TREE: OnceLock<Vec<Rec>> = OnceLock::new();
    TREE.get_or_init(|| RAW.lines().filter(|line| !line.is_empty()).enumerate().map(|(i, line)| {
        let p: Vec<&str> = line.split('|').collect();
        let parent: i16 = p[4].parse().unwrap_or(-1);
        debug_assert!(parent < i as i16);
        let kind = match p[2] { "a" => Kind::Agent, "m" => Kind::Llm, _ => Kind::Tool };
        let brand = match p[3] {
            "c" => Brand::Claude, "o" => Brand::OpenAi, "g" => Brand::Gemini, "h" => Brand::GitHub,
            "n" => Brand::Notion, "s" => Brand::Slack, "i" => Brand::Linear, "e" => Brand::Shell, _ => Brand::None,
        };
        Rec {
            id: p[0], name: p[1], kind, brand, parent, start: p[5].parse().unwrap_or(0.), end: p[6].parse().unwrap_or(0.),
            tokens: p[7].parse().unwrap_or(0.), cost: p[8].parse().unwrap_or(0.),
            model: p.get(9).copied().unwrap_or(""), detail: p.get(10).copied().unwrap_or(""), error: p.get(11).copied().unwrap_or(""),
        }
    }).collect())
}
fn hue(c: u32) -> Hsla { rgba(c).into() }
fn nums() -> FontFeatures { FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])) }
fn shadow_ring(color: u32, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread))
}
fn shadow_drop(y: f32, blur: f32, spread: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), hue(color)).blur_radius(px(blur)).spread_radius(px(spread))
}
fn inset_ring(color: Hsla, width: f32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(width)).inset()]
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut t = x;
    for _ in 0..5 {
        let u = 1. - t;
        let dx = 0.96 * u * u - 1.92 * u * t + 3. * t * t;
        if dx.abs() >= 1e-3 { t = (t - (0.96 * u * u * t + t * t * t - x) / dx).clamp(0., 1.); }
    }
    let u = 1. - t;
    2.16 * u * u * t + 3. * u * t * t + t * t * t
}
fn trim0(text: &str) -> &str { text.strip_suffix(".0").unwrap_or(text) }
fn fmt_tokens(n: f32) -> String {
    if n < 1_000. { format!("{}", n.round() as i64) }
    else if n < 999_950. { format!("{}K", trim0(&format!("{:.1}", n / 1e3))) }
    else if n < 1e9 { format!("{}M", trim0(&format!("{:.1}", n / 1e6))) }
    else { format!("{}B", trim0(&format!("{:.1}", n / 1e9))) }
}
fn fmt_cost(n: f32) -> String {
    if n <= 0. { "$0".into() }
    else if n < 0.001 { "<$0.001".into() }
    else if n < 0.01 { format!("${n:.3}") }
    else if n < 1_000. { format!("${n:.2}") }
    else { format!("${}", n.round() as i64) }
}
fn fmt_dur(ms: f32) -> String {
    if ms < 1_000. { return format!("{}ms", ms.max(0.).round() as i64); }
    if ms < 10_000. { return format!("{:.1}s", ms / 1_000.); }
    let t = (ms / 1_000.).round() as i64;
    if t < 60 { return format!("{t}s"); }
    let minutes = t / 60;
    if minutes < 60 { return format!("{minutes}m {:02}s", t % 60); }
    let hours = minutes / 60;
    if hours < 24 { format!("{hours}h {:02}m", minutes % 60) } else { format!("{}d {}h", hours / 24, hours % 24) }
}
fn fmt_axis(ms: f32) -> String {
    if ms == 0. { return "0".into(); }
    if ms < 1_000. { return format!("{}ms", ms.round() as i64); }
    if ms < 60_000. { return format!("{}s", trim0(&format!("{:.1}", ms / 1_000.))); }
    let t = (ms / 1_000.).round() as i64;
    if t < 3_600 {
        return if t % 60 == 0 { format!("{}m", t / 60) } else { format!("{}m {}s", t / 60, t % 60) };
    }
    let minutes = (t as f32 / 60.).round() as i64;
    if minutes % 60 == 0 { format!("{}h", minutes / 60) } else { format!("{}h {}m", minutes / 60, minutes % 60) }
}
fn fmt_pct(p: f32) -> String {
    if p <= 0. { "0%".into() } else if p < 0.01 { "<1%".into() } else { format!("{}%", ((p * 100.).round() as i64).min(100)) }
}
fn tool_name(brand: Brand) -> &'static str {
    match brand {
        Brand::GitHub => "GitHub", Brand::Notion => "Notion", Brand::Slack => "Slack",
        Brand::Linear => "Linear", Brand::Shell => "Shell", _ => "",
    }
}
fn kind_name(kind: Kind) -> &'static str {
    match kind { Kind::Agent => "Agent", Kind::Llm => "LLM call", Kind::Tool => "Tool call" }
}
fn brand_glyph(brand: Brand) -> Option<Glyph> {
    Some(match brand {
        Brand::Claude => Glyph::Claude, Brand::OpenAi => Glyph::OpenAi, Brand::Gemini => Glyph::Gemini,
        Brand::GitHub => Glyph::GitHub, Brand::Notion => Glyph::Notion, Brand::Slack => Glyph::Slack,
        Brand::Linear => Glyph::Linear, Brand::Shell => Glyph::Shell, Brand::None => return None,
    })
}
fn js_u32(n: f64) -> u32 { n.rem_euclid(4_294_967_296.) as u32 }
fn mark_bits(id: &str) -> [bool; 9] {
    let mut hash = 0u32;
    for byte in id.bytes() { hash = js_u32(hash as f64 * 31. + byte as f64); }
    for step in 0..64 {
        let n = (hash >> (step % 26)) & 63;
        let mut cells = [false; 9];
        let mut on = 0u32;
        for col in 0..3 {
            let left = ((n >> (col * 2)) & 1) == 1;
            let mid = ((n >> (col * 2 + 1)) & 1) == 1;
            cells[col * 3] = left;
            cells[col * 3 + 1] = mid;
            cells[col * 3 + 2] = left;
            on += u32::from(left) * 2 + u32::from(mid);
        }
        if on >= 5 { return cells; }
        hash = js_u32(hash as f64 * 1_103_515_245. + 12_345.);
    }
    [true, false, true, false, true, false, true, false, true]
}
fn nice(value: f32) -> f32 {
    if !(value > 0.) { return 1.; }
    let magnitude = 10f32.powf(value.log10().floor());
    for step in [1., 1.2, 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.] {
        if step * magnitude >= value * 0.999_999 { return step * magnitude; }
    }
    10. * magnitude
}
fn tick_step(target: f32, metric: Metric) -> f32 {
    if metric == Metric::Time {
        if let Some(step) = TIME_STEPS.into_iter().find(|step| *step >= target) { return step; }
    }
    let magnitude = 10f32.powf(target.max(1e-9).log10().floor());
    for step in [1., 2., 5., 10.] {
        if step * magnitude >= target { return step * magnitude; }
    }
    10. * magnitude
}
struct Span { rec: usize, depth: u8, parent: Option<usize>, s: f32, e: f32, tok: f32, usd: f32, running: bool, failed: bool, live: bool }
fn build(now: f32, retry: Option<&str>, retry_p: f32) -> (Vec<Span>, Vec<Vec<usize>>) {
    let nodes = tree();
    let mut at: Vec<Option<usize>> = vec![None; nodes.len()];
    let mut spans: Vec<Span> = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        if node.start > now { continue; }
        let parent = if node.parent < 0 { None } else { at[node.parent as usize] };
        if node.parent >= 0 && parent.is_none() { continue; }
        let (mut tok, mut usd, mut failed, mut running, mut open) = (node.tokens, node.cost, !node.error.is_empty(), false, false);
        let mut shown_end = node.end;
        if retry == Some(node.id) {
            failed = false;
            if retry_p < 1. {
                running = true;
                shown_end = node.start + retry_p.max(0.02) * (node.end - node.start);
            }
        } else if node.end > now {
            let ratio = if node.end > node.start { ((now - node.start) / (node.end - node.start)).clamp(0., 1.) } else { 1. };
            running = true;
            open = true;
            failed = false;
            tok = (tok * ratio).round();
            usd *= ratio;
            shown_end = now;
        }
        let end = if running && open { now.max(node.start) } else { shown_end.max(node.start) };
        let depth: u8 = parent.map(|p| spans[p].depth + 1).unwrap_or(0);
        at[index] = Some(spans.len());
        spans.push(Span { rec: index, depth, parent, s: node.start, e: end, tok, usd, running, failed, live: running });
    }
    let mut kids = vec![Vec::new(); spans.len()];
    for (index, span) in spans.iter().enumerate() {
        if let Some(parent) = span.parent { kids[parent].push(index); }
    }
    for index in (0..spans.len()).rev() {
        if let Some(parent) = spans[index].parent {
            let child = &spans[index];
            let (end, tok, usd, live) = (child.e, child.tok, child.usd, child.live);
            spans[parent].e = spans[parent].e.max(end);
            spans[parent].tok += tok;
            spans[parent].usd += usd;
            spans[parent].live |= live;
        }
    }
    (spans, kids)
}
fn metric_boxes(spans: &[Span], kids: &[Vec<usize>], metric: Metric) -> Vec<(f32, f32)> {
    let mut out = vec![(0., 0.); spans.len()];
    if metric == Metric::Time {
        for (index, span) in spans.iter().enumerate() { out[index] = (span.s, (span.e - span.s).max(0.)); }
        return out;
    }
    fn walk(index: usize, x: f32, spans: &[Span], kids: &[Vec<usize>], metric: Metric, out: &mut [(f32, f32)]) {
        let width = match metric { Metric::Tokens => spans[index].tok, Metric::Cost => spans[index].usd, Metric::Time => 0. };
        out[index] = (x, width.max(0.));
        let mut cursor = x;
        for &child in &kids[index] {
            walk(child, cursor, spans, kids, metric, out);
            cursor += out[child].1;
        }
    }
    if !spans.is_empty() { walk(0, 0., spans, kids, metric, &mut out); }
    out
}
fn zoom_index(spans: &[Span], zoom: Option<&str>) -> usize {
    let nodes = tree();
    zoom.and_then(|id| spans.iter().position(|span| nodes[span.rec].id == id)).unwrap_or(0)
}
struct Geom { x: f32, y: f32, w: f32, shown: bool, ctx: bool }
fn linked(spans: &[Span], index: usize, root: usize, up: bool) -> bool {
    let mut cursor = if up { spans[root].parent } else { Some(index) };
    let goal = if up { index } else { root };
    while let Some(at) = cursor {
        if at == goal { return true; }
        cursor = spans[at].parent;
    }
    false
}
fn geometries(spans: &[Span], boxes: &[(f32, f32)], zoom: usize) -> (Vec<Geom>, f32, f32, u8) {
    let (x, width) = boxes.get(zoom).copied().unwrap_or((0., 1.));
    let (origin, axis) = if width <= 0. { (x, 1.) }
        else if spans.get(zoom).is_some_and(|span| span.live) { (x, nice(width * 1.06)) }
        else { (x, width) };
    let ge = spans.get(zoom).map(|span| span.depth).unwrap_or(0).saturating_sub(2);
    let mut geoms = Vec::with_capacity(spans.len());
    for (index, span) in spans.iter().enumerate() {
        let (mx, mw) = boxes[index];
        let x0 = (mx - origin) / axis * PLOT;
        let x1 = (mx + mw - origin) / axis * PLOT;
        let off = mw <= 0. || x1 <= 0.5 || x0 >= PLOT - 0.5;
        let (left, wide) = if off { (x0, 0.) } else {
            let a = x0.max(0.);
            let b = x1.min(PLOT);
            let span_w = (b - a).max(0.);
            (a, if span_w >= 3. { span_w - 1. } else { span_w })
        };
        let y = (span.depth as f32 - ge as f32) * ROW + 1.;
        let inside = linked(spans, index, zoom, false) || linked(spans, index, zoom, true);
        geoms.push(Geom { x: left, y, w: wide, shown: !off && wide >= 1. && y >= 0. && inside, ctx: linked(spans, index, zoom, true) });
    }
    (geoms, origin, axis, ge)
}
fn playhead(origin: f32, axis: f32, now: f32, live: bool) -> Option<f32> {
    if !live || axis <= 0. { return None; }
    let x = (now - origin) / axis * PLOT;
    (0. ..=PLOT).contains(&x).then_some(x)
}
fn cover(mut parts: Vec<(f32, f32)>) -> f32 {
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut total, mut end) = (0., f32::NEG_INFINITY);
    for (start, stop) in parts {
        if stop <= end { continue; }
        total += stop - start.max(end);
        end = stop;
    }
    total
}
fn exclusive(spans: &[Span], kids: &[Vec<usize>], index: usize) -> f32 {
    let span = &spans[index];
    let parts = kids[index].iter().map(|child| (spans[*child].s.max(span.s), spans[*child].e.min(span.e))).filter(|(a, b)| b > a).collect();
    (span.e - span.s - cover(parts)).max(0.)
}
fn hits(node: &Rec, query: &str) -> bool {
    if node.name.to_lowercase().contains(query) { return true; }
    if node.kind == Kind::Agent { return false; }
    let tool = tool_name(node.brand);
    (!node.model.is_empty() && node.model.to_lowercase().contains(query))
        || (!tool.is_empty() && tool.to_lowercase().contains(query))
        || (!node.detail.is_empty() && node.detail.to_lowercase().contains(query))
}
fn match_summary(spans: &[Span], matched: &[bool], metric: Metric) -> (usize, f32, bool) {
    let count = matched.iter().filter(|hit| **hit).count();
    let mut tops = Vec::new();
    for (index, hit) in matched.iter().enumerate() {
        if !*hit { continue; }
        let mut parent = spans[index].parent;
        let mut nested = false;
        while let Some(at) = parent {
            if matched[at] { nested = true; break; }
            parent = spans[at].parent;
        }
        if !nested { tops.push(index); }
    }
    let total = match metric {
        Metric::Time => spans[0].e - spans[0].s, Metric::Tokens => spans[0].tok, Metric::Cost => spans[0].usd,
    };
    let part = if metric == Metric::Time {
        cover(tops.iter().map(|index| (spans[*index].s, spans[*index].e)).collect())
    } else {
        tops.iter().map(|index| if metric == Metric::Tokens { spans[*index].tok } else { spans[*index].usd }).sum()
    };
    (count, if total > 0. { part / total } else { 0. }, total > 0.)
}
struct Skin {
    round: bool, card: Hsla, strong: Hsla, ink: Hsla, text: Hsla, muted: Hsla, faint: Hsla, line: Hsla,
    grid: Hsla, zero: Hsla, hover: Hsla, fill: Hsla, track: Hsla, field: Hsla, now: Hsla, mark: Hsla,
    card_r: f32, tip_r: f32, ctrl_r: f32, badge_r: f32, crumb_r: f32,
    title: FontWeight, crumb: FontWeight, retry_w: FontWeight,
    shadow: Vec<BoxShadow>, pop: Vec<BoxShadow>, thumb: Vec<BoxShadow>,
    agent: [Hsla; 4], llm: [Hsla; 4], tool: [Hsla; 4], err: [Hsla; 4], brand_bg: Hsla, brand_fg: Hsla,
}
fn skin(look: Look) -> Skin {
    let round = look == Look::Default;
    let line = if round { 0xecececff } else { 0x0000000f };
    Skin {
        round, card: hue(0xffffffff),
        strong: if round { hue(0x171717ff) } else { hue(0x000000e0) },
        ink: if round { hue(0x171717ff) } else { hue(0x000000e0) },
        text: if round { hue(0x6b6b6bff) } else { hue(0x0000009c) },
        muted: if round { hue(0x8a8a8aff) } else { hue(0x00000073) },
        faint: hue(0x00000045), line: hue(line),
        grid: hue(0x0000000d), zero: hue(0x0000001a), hover: hue(0x0000000a),
        fill: if round { hue(0xf3f3f3ff) } else { hue(0x0000000b) },
        track: if round { hue(0xf1f1f1ff) } else { hue(0x0000000d) },
        field: hue(0x0000002e), now: hue(0x0060e280), mark: hue(0x0060e2c7),
        card_r: if round { 16. } else { 14. }, tip_r: if round { 16. } else { 12. },
        ctrl_r: if round { 999. } else { 8. }, badge_r: if round { 999. } else { 4. },
        crumb_r: if round { 999. } else { 6. },
        title: if round { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM },
        crumb: if round { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM },
        retry_w: if round { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM },
        shadow: if round {
            vec![shadow_ring(line, 1.), shadow_drop(1., 2., 0., 0x0000000a)]
        } else {
            vec![shadow_ring(0x0000000f, 0.5), shadow_drop(1., 1., -1., 0x0000001a), shadow_drop(1., 2., 0., 0x0000000d)]
        },
        pop: if round {
            vec![shadow_ring(line, 1.), shadow_drop(16., 32., -12., 0x00000033)]
        } else {
            vec![shadow_ring(0x00000014, 0.5), shadow_drop(12., 28., -10., 0x0000002e), shadow_drop(1., 2., 0., 0x0000000d)]
        },
        thumb: if round {
            vec![shadow_ring(line, 1.), shadow_drop(1., 2., 0., 0x0000000f)]
        } else {
            vec![shadow_ring(0x0000000f, 0.5), shadow_drop(1., 2., 0., 0x0000001a)]
        },
        agent: [hue(0x0000000b), hue(0x0000001a), hue(0x00000038), hue(0x000000c7)],
        llm: [hue(0x5b5bd61a), hue(0x5b5bd64d), hue(0x5b5bd699), hue(0x4a4ac2ff)],
        tool: [hue(0x007bac16), hue(0x007bac47), hue(0x007bac8f), hue(0x006a94ff)],
        err: [hue(0xf52b0018), hue(0xd7240057), hue(0xd7240099), hue(0xd72400da)],
        brand_bg: hue(0x008ff519), brand_fg: hue(0x006dcbf2),
    }
}
fn tone(kind: Kind, failed: bool, sk: &Skin) -> [Hsla; 4] {
    if failed { sk.err } else { match kind { Kind::Agent => sk.agent, Kind::Llm => sk.llm, Kind::Tool => sk.tool } }
}
pub(super) struct AgentFlameGraphState {
    pub(super) auto: bool,
    metric: Metric, zoom: Option<&'static str>, from_metric: Metric, from_zoom: Option<&'static str>,
    glide_at: f32, glide_gen: u32, query: String, search_on: bool,
    tip: Option<&'static str>, tip_until: f32, focus: Option<&'static str>, hot: Option<&'static str>,
    clock: f32, ms: f32, retry: Option<&'static str>, retry_p: f32,
}
impl AgentFlameGraphState {
    pub(super) fn new() -> Self {
        Self {
            auto: true, metric: Metric::Time, zoom: None, from_metric: Metric::Time, from_zoom: None,
            glide_at: -10_000., glide_gen: 0, query: String::new(), search_on: false, tip: None, tip_until: 0.,
            focus: None, hot: None, clock: CLOCK_START, ms: 0., retry: None, retry_p: 0.,
        }
    }
    pub(super) fn tick(&mut self) {
        self.ms += TICK_MS;
        if self.retry.is_some() && self.retry_p < 1. { self.retry_p = (self.retry_p + TICK_MS / RETRY_MS).min(1.); }
        if self.tip.is_some() && self.ms > self.tip_until && self.focus != self.tip { self.tip = None; }
        if !self.auto { return; }
        self.clock += TICK_MS * SPEED;
        if self.clock > CLOCK_RESET {
            self.clock = CLOCK_START;
            self.retry = None;
            self.retry_p = 0.;
        }
    }
    fn now(&self) -> f32 { self.clock.min(CLOCK_END) }
    fn gliding(&self) -> bool { self.glide_gen > 0 && self.ms - self.glide_at < 520. }
    fn aim(&mut self, zoom: Option<&'static str>, metric: Metric) {
        self.auto = false;
        if self.zoom == zoom && self.metric == metric { return; }
        self.from_zoom = self.zoom;
        self.from_metric = self.metric;
        self.glide_at = self.ms;
        self.glide_gen = self.glide_gen.wrapping_add(1);
        self.zoom = zoom;
        self.metric = metric;
    }
}
fn zoom_of(index: usize) -> Option<&'static str> {
    let node = &tree()[index];
    if node.parent < 0 { None } else { Some(node.id) }
}
fn subtitle(node: &Rec) -> String {
    let extra = if node.kind == Kind::Tool {
        let label = tool_name(node.brand);
        if label.is_empty() { None } else { Some(label) }
    } else if node.kind == Kind::Agent && !node.model.is_empty() && node.model != node.name {
        Some(node.model)
    } else { None };
    match extra {
        Some(extra) => format!("{} · {extra}", kind_name(node.kind)),
        None => kind_name(node.kind).to_string(),
    }
}
fn metric_value(span: &Span, metric: Metric) -> String {
    match metric { Metric::Time => fmt_dur(span.e - span.s), Metric::Tokens => fmt_tokens(span.tok), Metric::Cost => fmt_cost(span.usd) }
}
pub(super) fn agent_flame_graph_view(state: &AgentFlameGraphState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    let sk = skin(look);
    let now = state.now();
    let (spans, kids) = build(now, state.retry, state.retry_p);
    if spans.is_empty() { return div().into_any_element(); }
    let boxes = metric_boxes(&spans, &kids, state.metric);
    let zoom = zoom_index(&spans, state.zoom);
    let (geom, origin, axis, ge) = geometries(&spans, &boxes, zoom);
    let from = if state.gliding() {
        Some(geometries(&spans, &metric_boxes(&spans, &kids, state.from_metric), zoom_index(&spans, state.from_zoom)).0)
    } else { None };
    let nodes = tree();
    let query = state.query.trim().to_lowercase();
    let mut matched = vec![false; spans.len()];
    if !query.is_empty() {
        for (index, span) in spans.iter().enumerate() { matched[index] = hits(&nodes[span.rec], &query); }
    }
    let (count, share, share_on) = match_summary(&spans, &matched, state.metric);
    let play = playhead(origin, axis, now, state.metric == Metric::Time && spans[zoom].live && boxes[zoom].1 > 0.);
    let layer_h = (spans.iter().map(|span| span.depth).max().unwrap_or(0).saturating_sub(ge) as f32 + 1.) * ROW;
    let head = format!("{} · {} tokens · {}", fmt_dur(spans[0].e - spans[0].s), fmt_tokens(spans[0].tok), fmt_cost(spans[0].usd));
    div().id("agent-flame-graph").w(px(CARD_W)).rounded(px(sk.card_r)).bg(sk.card)
        .shadow(sk.shadow.clone()).font_family("Inter").text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::NORMAL).text_color(sk.text)
        .child(header(state, &sk, &head, spans[0].live, cx))
        .child(div().mt(px(14.)).h(px(0.5)).bg(sk.line))
        .child(tools_row(state, &spans, zoom, boxes[zoom].1 > 0., count, share, share_on, &query, &sk, cx))
        .child(chart(state, &spans, &kids, &geom, from.as_deref(), &matched, play, axis, layer_h, boxes[zoom].1 <= 0., &sk, cx))
        .into_any_element()
}
fn header(state: &AgentFlameGraphState, sk: &Skin, total: &str, live: bool, cx: &mut Context<Gallery>) -> impl IntoElement {
    let total_el = div().min_w_0().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted)
        .whitespace_nowrap().overflow_hidden().text_ellipsis().font_features(nums()).child(total.to_string());
    let total_el = if live {
        total_el.with_animation("afg-shine", Animation::new(Duration::from_millis(1400)).repeat(), |el, t| {
            el.opacity(0.55 + 0.45 * (t * std::f32::consts::PI).sin())
        }).into_any_element()
    } else {
        total_el.into_any_element()
    };
    div().px(px(16.)).pt(px(14.)).flex().items_center().gap(px(16.)).child(
        div().flex_1().min_w_0().child(
            div().flex().items_center().gap(px(8.))
                .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(20.)).font_weight(sk.title).text_color(sk.strong).child("Ship v2.4"))
                .children(live.then(|| badge(sk))),
        ).child(total_el),
    ).child(metric_switch(state, sk, cx))
}
fn badge(sk: &Skin) -> impl IntoElement {
    div().h(px(18.)).px(px(if sk.round { 8. } else { 6. })).rounded(px(sk.badge_r)).bg(sk.brand_bg)
        .flex().items_center().gap(px(5.)).text_size(px(12.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(sk.brand_fg)
        .child(div().size(px(6.)).rounded_full().bg(sk.brand_fg).with_animation(
            "afg-pulse", Animation::new(Duration::from_millis(1400)).repeat(),
            |el, t| el.opacity(1. - 0.65 * (t * std::f32::consts::PI).sin()),
        ))
        .child("Live")
}
fn metric_switch(state: &AgentFlameGraphState, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let metric = state.metric;
    let index = match metric { Metric::Time => 0., Metric::Tokens => 1., Metric::Cost => 2. };
    let from_i = match state.from_metric { Metric::Time => 0., Metric::Tokens => 1., Metric::Cost => 2. };
    let glide = state.glide_gen;
    let opt = OPT_W;
    let ink = sk.ink;
    let mut row = div().relative().flex().flex_shrink_0().p(px(2.)).h(px(28.)).rounded(px(sk.ctrl_r)).bg(sk.track).child(
        div().absolute().top(px(2.)).h(px(24.)).w(px(opt)).rounded(px(if sk.round { 999. } else { 6. }))
            .bg(sk.card).shadow(sk.thumb.clone())
            .with_animation(format!("afg-thumb-{glide}"), Animation::new(Duration::from_millis(320)).with_easing(ease), move |el, t| {
                el.left(px(2. + (from_i + (index - from_i) * t) * opt))
            }),
    );
    for (label, value) in [("Time", Metric::Time), ("Tokens", Metric::Tokens), ("Cost", Metric::Cost)] {
        let on = metric == value;
        row = row.child(
            div().id(format!("afg-metric-{label}")).relative().w(px(opt)).h(px(24.)).flex().items_center().justify_center()
                .text_size(px(12.)).line_height(px(24.)).font_weight(FontWeight::MEDIUM).whitespace_nowrap()
                .text_color(if on { sk.ink } else { sk.text }).cursor_pointer().hover(move |el| el.text_color(ink))
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.agent_flame_graph.aim(g.agent_flame_graph.zoom, value);
                    cx.notify();
                }))
                .child(label),
        );
    }
    row
}
fn tools_row(state: &AgentFlameGraphState, spans: &[Span], zoom: usize, wide: bool, count: usize, share: f32, share_on: bool, query: &str, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let count_text = if query.is_empty() { String::new() }
        else if count == 0 { "No matches".into() }
        else {
            let word = if count == 1 { "match" } else { "matches" };
            let of = match state.metric { Metric::Time => "time", Metric::Tokens => "tokens", Metric::Cost => "cost" };
            if share_on { format!("{count} {word} · {} of {of}", fmt_pct(share)) } else { format!("{count} {word}") }
        };
    let count_el = (!count_text.is_empty()).then(|| {
        div().text_size(px(12.)).line_height(px(16.)).font_features(nums()).text_color(sk.muted).whitespace_nowrap().child(count_text)
    });
    div().px(px(16.)).h(px(44.)).flex().items_center().gap(px(16.))
        .child(crumbs(state, spans, zoom, wide, sk, cx))
        .child(div().flex().items_center().gap(px(10.)).children(count_el).child(search_box(state, sk, cx)))
}
fn crumbs(state: &AgentFlameGraphState, spans: &[Span], zoom: usize, wide: bool, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let nodes = tree();
    let mut chain = Vec::new();
    let mut cursor = Some(zoom);
    while let Some(index) = cursor { chain.push(index); cursor = spans[index].parent; }
    chain.reverse();
    let mut slots: Vec<Option<usize>> = Vec::new();
    if chain.len() > 5 {
        slots.push(Some(chain[0]));
        slots.push(None);
        slots.extend(chain.iter().skip(chain.len() - 3).copied().map(Some));
    } else {
        slots.extend(chain.iter().copied().map(Some));
    }
    let mut row = div().flex_1().min_w_0().flex().items_center().overflow_hidden();
    for (slot_i, slot) in slots.into_iter().enumerate() {
        if let Some(index) = slot {
            let id = nodes[spans[index].rec].id;
            let rec_i = spans[index].rec;
            let current = (state.zoom.is_none() && index == 0) || state.zoom == Some(id);
            let name: &'static str = if index == 0 { "Run" } else { nodes[rec_i].name };
            let base = if slot_i == 0 { if sk.round { -8. } else { -6. } } else { 0. };
            let glide = state.glide_gen;
            row = row.child(
                div().flex().items_center().min_w_0()
                    .with_animation(format!("afg-crumb-{id}-{glide}"), Animation::new(Duration::from_millis(260)).with_easing(ease), move |el, t| {
                        el.opacity(t).ml(px(base + (1. - t) * -4.))
                    })
                    .children((slot_i > 0).then(|| div().w(px(14.)).flex().items_center().justify_center().child(glyph(Glyph::Chevron, sk.faint, 12.))))
                    .child(crumb_button(id, rec_i, name, current, index == 0, &nodes[rec_i], sk, cx)),
            );
        } else {
            row = row.child(div().flex().items_center().text_color(sk.muted)
                .child(div().w(px(14.)).flex().items_center().justify_center().child(glyph(Glyph::Chevron, sk.faint, 12.)))
                .child(div().px(px(4.)).child("…")));
        }
    }
    if state.zoom.is_none() && wide {
        row = row.child(div().ml(px(8.)).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(12.)).line_height(px(16.)).text_color(sk.faint).child("Click a block to zoom in"));
    }
    row
}
fn crumb_button(id: &'static str, rec_i: usize, name: &'static str, current: bool, root: bool, node: &Rec, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut button = div().id(format!("afg-crumb-{id}")).h(px(24.)).px(px(if sk.round { 8. } else { 6. })).rounded(px(sk.crumb_r))
        .flex().items_center().gap(px(6.)).max_w(px(200.))
        .text_color(if current { sk.strong } else { sk.text })
        .font_weight(if current { sk.crumb } else { FontWeight::NORMAL });
    if !current {
        let (hover_bg, hover_ink) = (sk.hover, sk.ink);
        button = button.cursor_pointer().hover(move |el| el.bg(hover_bg).text_color(hover_ink)).on_click(cx.listener(move |g, _, _, cx| {
            g.agent_flame_graph.search_on = false;
            g.agent_flame_graph.aim(zoom_of(rec_i), g.agent_flame_graph.metric);
            cx.notify();
        }));
    }
    let slot = |child: AnyElement| div().size(px(14.)).flex().items_center().justify_center().child(child).into_any_element();
    let icon = if root {
        slot(glyph(Glyph::Play, sk.muted, 12.).into_any_element())
    } else if node.kind == Kind::Agent {
        slot(pixel_mark(node.id, false, sk.mark, 16. * 0.85).into_any_element())
    } else if let Some(kind) = brand_glyph(node.brand) {
        slot(glyph(kind, sk.muted, 12.).into_any_element())
    } else {
        slot(div().size(px(7.)).rounded(px(2.)).bg(tone(node.kind, false, sk)[2]).into_any_element())
    };
    button.child(icon).child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(name))
}
fn search_box(state: &AgentFlameGraphState, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let hot = state.search_on;
    let query = state.query.clone();
    let empty = query.is_empty();
    let mut field = div().id("afg-search").relative().flex().flex_shrink_0().items_center().gap(px(7.)).w(px(200.)).h(px(28.))
        .pl(px(if sk.round { 12. } else { 9. })).pr(px(if sk.round { 6. } else { 4. })).rounded(px(if sk.round { 999. } else { 6. }))
        .bg(if hot { sk.card } else { sk.fill }).text_color(sk.muted).focusable()
        .on_click(cx.listener(|g, _, _, cx| { g.agent_flame_graph.search_on = true; cx.notify(); }))
        .on_key_down(cx.listener(|g, ev: &KeyDownEvent, _, cx| {
            if !g.agent_flame_graph.search_on { return; }
            let key = ev.keystroke.key.as_str();
            let mods = &ev.keystroke.modifiers;
            if mods.control || mods.platform || mods.alt { return; }
            if key == "backspace" || key == "delete" {
                g.agent_flame_graph.query.pop();
                g.agent_flame_graph.auto = false;
            } else if key == "escape" {
                if g.agent_flame_graph.query.is_empty() { g.agent_flame_graph.search_on = false; }
                else { g.agent_flame_graph.query.clear(); g.agent_flame_graph.auto = false; }
            } else if let Some(ch) = ev.keystroke.key_char.as_deref() {
                if ch.chars().count() == 1 && !ch.chars().next().unwrap_or('\0').is_control() && g.agent_flame_graph.query.chars().count() < 48 {
                    g.agent_flame_graph.query.push_str(ch);
                    g.agent_flame_graph.auto = false;
                }
            }
            cx.notify();
        }))
        .child(glyph(Glyph::Search, sk.muted, 14.))
        .child({
            let mut text = div().flex_1().min_w_0().h(px(28.)).flex().items_center().overflow_hidden()
                .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(px(13.)).line_height(px(28.))
                    .text_color(if empty { sk.muted } else { sk.ink }).child(if empty { "Search".to_string() } else { query }));
            if hot {
                text = text.child(div().flex_shrink_0().w(px(1.)).h(px(14.)).bg(sk.ink).with_animation(
                    "afg-caret", Animation::new(Duration::from_millis(1000)).repeat(),
                    |el, t| el.opacity(if t < 0.5 { 1. } else { 0. }),
                ));
            }
            text
        });
    if hot {
        field = field.shadow(inset_ring(sk.field, 1.));
    }
    if !empty {
        let hover = sk.hover;
        field = field.child(
            div().id("afg-search-clear").size(px(20.)).rounded(px(if sk.round { 999. } else { 4. }))
                .flex().items_center().justify_center().cursor_pointer().hover(move |el| el.bg(hover))
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_flame_graph.query.clear();
                    g.agent_flame_graph.auto = false;
                    g.agent_flame_graph.search_on = true;
                    cx.notify();
                }))
                .child(glyph(Glyph::Close, sk.muted, 12.)),
        );
    }
    field
}
fn chart(state: &AgentFlameGraphState, spans: &[Span], kids: &[Vec<usize>], geom: &[Geom], from: Option<&[Geom]>, matched: &[bool], play: Option<f32>, axis: f32, layer_h: f32, empty: bool, sk: &Skin, cx: &mut Context<Gallery>) -> impl IntoElement {
    let step = tick_step(axis / (PLOT / 96.).floor().max(2.), state.metric).max(1e-6);
    let mut grid = div().absolute().top(px(0.)).left(px(12.)).w(px(PLOT)).h(px(24. + VIEW_H)).overflow_hidden();
    let mut cursor = 0.;
    let mut guard = 0;
    let metric_i = match state.metric { Metric::Time => 0, Metric::Tokens => 1, Metric::Cost => 2 };
    while cursor < axis - step * 0.3 && guard < 40 {
        let x = cursor / axis * PLOT;
        let label = match state.metric {
            Metric::Time => fmt_axis(cursor),
            Metric::Tokens => fmt_tokens(cursor),
            Metric::Cost => if cursor == 0. { "0".into() } else { fmt_cost(cursor) },
        };
        let zero = cursor == 0.;
        let show = x < PLOT - 56.;
        grid = grid.child(
            div().absolute().left(px(x)).top(px(0.)).bottom(px(0.)).w(px(0.5)).bg(if zero { sk.zero } else { sk.grid })
                .with_animation(format!("afg-tick-{metric_i}-{}", cursor as i64), Animation::new(Duration::from_millis(320)), |el, t| el.opacity(t))
                .children(show.then(|| div().absolute().top(px(2.)).left(px(5.)).text_size(px(12.)).line_height(px(16.)).font_features(nums()).text_color(sk.muted).whitespace_nowrap().child(label))),
        );
        cursor += step;
        guard += 1;
    }
    if let Some(x) = play {
        let (mark, card) = (sk.mark, sk.card);
        grid = grid.child(div().absolute().left(px(x - 0.5)).top(px(0.)).bottom(px(0.)).w(px(1.)).bg(sk.now).child(
            div().absolute().top(px(20.)).left(px(-2.)).size(px(5.)).rounded_full().bg(mark)
                .shadow(vec![BoxShadow::new(px(0.), px(0.), card).spread_radius(px(3.))]),
        ));
    }
    let mut layer = div().id("afg-layer").relative().w(px(PLOT)).h(px(layer_h.max(VIEW_H))).overflow_hidden();
    let filtering = !state.query.trim().is_empty();
    for index in 0..spans.len() {
        let source = from.and_then(|geoms| geoms.get(index));
        if geom[index].shown || source.is_some_and(|item| item.shown) {
            layer = layer.child(block_el(state, spans, index, &geom[index], source, matched[index], filtering, sk, cx));
        }
    }
    if empty {
        let copy = if spans.len() == 1 && spans[0].e <= spans[0].s && spans[0].tok <= 0. && spans[0].usd <= 0. {
            "Nothing has run yet"
        } else {
            match state.metric { Metric::Time => "No time recorded here", Metric::Tokens => "No tokens used here", Metric::Cost => "Nothing spent here" }
        };
        layer = layer.child(div().absolute().inset_0().flex().items_center().justify_center().text_color(sk.muted).child(copy));
    }
    div().relative().pt(px(24.)).px(px(12.)).pb(px(14.)).child(grid)
        .child(div().id("afg-view").relative().w(px(PLOT)).h(px(VIEW_H)).overflow_hidden().overflow_y_scroll().child(layer))
        .children(tip_el(state, spans, kids, geom, sk, cx))
}
fn block_el(state: &AgentFlameGraphState, spans: &[Span], index: usize, target: &Geom, source: Option<&Geom>, hit: bool, filtering: bool, sk: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let nodes = tree();
    let span = &spans[index];
    let node = &nodes[span.rec];
    let (id, rec_i, parent, failed) = (node.id, span.rec, node.parent, span.failed);
    let colors = tone(node.kind, failed, sk);
    let hot = state.hot == Some(id);
    let dim = filtering && !hit;
    let opacity = if target.ctx && hot { 0.8 } else if dim { 0.28 } else if target.ctx { 0.55 } else { 1. };
    let edge_w = if hot || (filtering && hit) { 1. } else { 0.5 };
    let edge_c = if hot || (filtering && hit) { colors[2] } else { colors[1] };
    let (x1, y1, w1) = (target.x, target.y, target.w.max(1.));
    let (x0, y0, w0, seen) = source.map(|geom| (geom.x, geom.y, geom.w.max(0.), geom.shown)).unwrap_or((x1, y1, w1, true));
    let gliding = state.gliding() && source.is_some();
    let (glide, depth, running) = (state.glide_gen, span.depth, span.running);
    let delay = 80. + depth as f32 * 70.;
    let total = delay + 560.;
    let mut el = div().id(format!("afg-b-{id}")).absolute().left(px(x1)).top(px(y1)).w(px(w1)).h(px(BLOCK_H))
        .rounded(px(4.)).bg(colors[0]).shadow(inset_ring(edge_c, edge_w)).overflow_hidden().opacity(opacity).cursor_pointer().focusable()
        .on_hover(cx.listener(move |g, hovered: &bool, _, cx| {
            if *hovered {
                g.agent_flame_graph.hot = Some(id);
                g.agent_flame_graph.tip = Some(id);
                g.agent_flame_graph.tip_until = f32::MAX;
            } else {
                if g.agent_flame_graph.hot == Some(id) { g.agent_flame_graph.hot = None; }
                if g.agent_flame_graph.tip == Some(id) {
                    g.agent_flame_graph.tip_until = g.agent_flame_graph.ms + if failed { 220. } else { 70. };
                }
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.agent_flame_graph.auto = false;
            g.agent_flame_graph.search_on = false;
            g.agent_flame_graph.focus = Some(id);
            g.agent_flame_graph.tip = Some(id);
            g.agent_flame_graph.tip_until = f32::MAX;
            let current = g.agent_flame_graph.zoom.unwrap_or("orchestrator");
            if current == id {
                if parent >= 0 { g.agent_flame_graph.aim(zoom_of(parent as usize), g.agent_flame_graph.metric); }
            } else {
                g.agent_flame_graph.aim(zoom_of(rec_i), g.agent_flame_graph.metric);
            }
            cx.notify();
        }))
        .on_key_down(cx.listener(move |g, ev: &KeyDownEvent, _, cx| {
            let key = ev.keystroke.key.as_str();
            let mods = &ev.keystroke.modifiers;
            if mods.control || mods.platform || mods.alt { return; }
            if key == "escape" || key == "backspace" {
                if let Some(zoom_id) = g.agent_flame_graph.zoom {
                    if let Some(node) = tree().iter().find(|node| node.id == zoom_id) {
                        if node.parent >= 0 { g.agent_flame_graph.aim(zoom_of(node.parent as usize), g.agent_flame_graph.metric); }
                    }
                } else {
                    g.agent_flame_graph.focus = None;
                    g.agent_flame_graph.tip = None;
                }
            } else if key == "enter" || key == "space" {
                let current = g.agent_flame_graph.zoom.unwrap_or("orchestrator");
                if current == id {
                    if parent >= 0 { g.agent_flame_graph.aim(zoom_of(parent as usize), g.agent_flame_graph.metric); }
                } else {
                    g.agent_flame_graph.aim(zoom_of(rec_i), g.agent_flame_graph.metric);
                }
            } else if (key == "r" || ev.keystroke.key_char.as_deref() == Some("R")) && failed {
                g.agent_flame_graph.auto = false;
                g.agent_flame_graph.retry = Some(id);
                g.agent_flame_graph.retry_p = 0.;
            }
            cx.notify();
        }));
    if running {
        let sweep_w = w1;
        let edge = colors[1];
        let sheen = sk.card;
        let clear = sheen.opacity(0.);
        el = el.child(div().absolute().top(px(0.)).bottom(px(0.)).w(px(60.)).h(px(BLOCK_H)).flex().opacity(0.7)
            .child(div().w(px(30.)).h(px(BLOCK_H)).bg(linear_gradient(90., linear_color_stop(clear, 0.), linear_color_stop(sheen, 1.))))
            .child(div().w(px(30.)).h(px(BLOCK_H)).bg(linear_gradient(90., linear_color_stop(sheen, 0.), linear_color_stop(clear, 1.))))
            .with_animation(format!("afg-sweep-{id}"), Animation::new(Duration::from_millis(1500)).repeat(), move |bar, t| {
                bar.left(px(-60. + t * (sweep_w + 60.)))
            })).child(div().absolute().top(px(0.)).bottom(px(0.)).right(px(0.)).w(px(28_f32.min(w1)))
            .bg(linear_gradient(90., linear_color_stop(edge.opacity(0.), 0.), linear_color_stop(edge, 1.)))
            .with_animation(format!("afg-glow-{id}"), Animation::new(Duration::from_millis(1100)).repeat(), |bar, t| {
                bar.opacity(0.45 + 0.55 * (t * std::f32::consts::PI).sin())
            }));
    }
    if w1 >= 40. { el = el.child(block_label(node, span, state.metric, w1 >= 150., running, colors[3], sk)); }
    if gliding {
        el.with_animation(format!("afg-mv-{id}-{glide}"), Animation::new(Duration::from_millis(450)).with_easing(ease), move |el, t| {
            el.left(px(x0 + (x1 - x0) * t)).top(px(y0 + (y1 - y0) * t)).w(px((w0 + (w1 - w0) * t).max(1.))).opacity(if seen { opacity } else { opacity * t })
        }).into_any_element()
    } else if glide == 0 {
        el.with_animation(format!("afg-in-{id}"), Animation::new(Duration::from_millis(total as u64)), move |el, t| {
            let p = ((t * total - delay) / 560.).clamp(0., 1.);
            el.w(px((w1 * ease(p)).max(0.)))
        }).into_any_element()
    } else {
        el.into_any_element()
    }
}
fn block_label(node: &Rec, span: &Span, metric: Metric, show_value: bool, running: bool, ink: Hsla, sk: &Skin) -> AnyElement {
    let value = metric_value(span, metric);
    let failed = span.failed;
    let mark = if node.kind == Kind::Agent {
        div().ml(px(-2.)).mr(px(-2.)).child(pixel_mark(node.id, running, sk.mark, 16.)).into_any_element()
    } else if let Some(kind) = brand_glyph(node.brand) {
        glyph(kind, ink, 12.).into_any_element()
    } else {
        div().size(px(8.)).rounded(px(2.)).bg(tone(node.kind, span.failed, sk)[2]).into_any_element()
    };
    div().relative().h_full().pl(px(6.)).pr(px(2.)).flex().items_center().gap(px(5.)).overflow_hidden().text_size(px(12.)).line_height(px(BLOCK_H)).text_color(ink)
        .font_weight(if node.kind == Kind::Agent { FontWeight::MEDIUM } else { FontWeight::NORMAL })
        .child(mark).child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().when(!show_value, |name| name.pr(px(4.))).child(node.name))
        .children(show_value.then(|| div().ml_auto().h(px(16.)).px(px(4.)).rounded(px(2.)).bg(sk.card).flex().items_center().line_height(px(16.))
            .font_weight(FontWeight::NORMAL).font_features(nums()).text_color(if failed { sk.err[3] } else { sk.text }).child(value)))
        .into_any_element()
}
fn tip_el(state: &AgentFlameGraphState, spans: &[Span], kids: &[Vec<usize>], geom: &[Geom], sk: &Skin, cx: &mut Context<Gallery>) -> Option<AnyElement> {
    let id = state.tip.or(state.focus)?;
    let nodes = tree();
    let index = spans.iter().position(|span| nodes[span.rec].id == id)?;
    let place = geom.get(index)?;
    if !place.shown { return None; }
    let span = &spans[index];
    let node = &nodes[span.rec];
    let colors = tone(node.kind, span.failed, sk);
    let left = (place.x + place.w * 0.5 - 140.).clamp(0., PLOT - 280.);
    let above = place.y > 96.;
    let top = if above { (24. + place.y - 8. - 188.).max(4.) } else { 24. + place.y + BLOCK_H + 8. };
    let self_ms = exclusive(spans, kids, index);
    let total_ms = (span.e - span.s).max(0.);
    let share = (!kids[index].is_empty() && total_ms > 0.).then(|| fmt_pct(self_ms / total_ms));
    let (running, failed) = (span.running, span.failed);
    let lift = if above { 3. } else { -3. };
    let badge_px = if sk.round { 8. } else { 6. };
    let mut card = div().id(format!("afg-tipcard-{id}")).absolute().left(px(12. + left)).top(px(top)).w(px(280.)).p(px(12.)).rounded(px(sk.tip_r))
        .bg(sk.card).shadow(sk.pop.clone()).text_size(px(13.)).line_height(px(20.)).text_color(sk.text)
        .on_hover(cx.listener(move |g, hovered: &bool, _, cx| {
            if *hovered { g.agent_flame_graph.tip = Some(id); g.agent_flame_graph.tip_until = f32::MAX; }
            else if g.agent_flame_graph.tip == Some(id) { g.agent_flame_graph.tip_until = g.agent_flame_graph.ms + 80.; }
            cx.notify();
        }))
        .with_animation(format!("afg-tip-{id}"), Animation::new(Duration::from_millis(160)).with_easing(ease), move |el, t| {
            el.opacity(t).mt(px((1. - t) * lift))
        })
        .child(div().flex().items_center().gap(px(10.))
            .child(div().size(px(28.)).rounded(px(if sk.round { 9. } else { 7. })).bg(colors[0]).shadow(inset_ring(colors[1], 0.5))
                .flex().items_center().justify_center().child(tip_icon(node, running, colors[2], sk)))
            .child(div().flex_1().min_w_0()
                .child(div().text_size(px(13.)).line_height(px(20.)).font_weight(sk.title).text_color(sk.strong).line_clamp(2).child(node.name))
                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).whitespace_nowrap().overflow_hidden().text_ellipsis().child(subtitle(node))))
            .children(running.then(|| div().h(px(18.)).px(px(badge_px)).rounded(px(sk.badge_r)).bg(sk.brand_bg).flex().items_center().text_size(px(12.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(sk.brand_fg).child("Running")))
            .children((failed && !running).then(|| div().h(px(18.)).px(px(badge_px)).rounded(px(sk.badge_r)).bg(sk.err[0]).flex().items_center().text_size(px(12.)).line_height(px(18.)).font_weight(FontWeight::MEDIUM).text_color(sk.err[3]).child("Failed"))))
        .child(div().mt(px(10.)).pt(px(10.)).border_t(px(0.5)).border_color(sk.line).flex().flex_col().gap(px(6.))
            .child(div().flex().gap(px(12.))
                .child(stat("Total", fmt_dur(total_ms), None, sk))
                .child(stat("Self", fmt_dur(self_ms), share.as_deref(), sk)))
            .child(div().flex().gap(px(12.))
                .child(stat("Tokens", if span.tok > 0. { fmt_tokens(span.tok) } else { "–".into() }, None, sk))
                .child(stat("Cost", if span.usd > 0. { fmt_cost(span.usd) } else { "–".into() }, None, sk))));
    if failed && !node.error.is_empty() {
        card = card.child(div().mt(px(10.)).py(px(6.)).px(px(8.)).rounded(px(if sk.round { 10. } else { 6. })).bg(sk.err[0]).text_size(px(12.)).line_height(px(16.)).text_color(sk.err[3]).line_clamp(4).child(node.error));
    }
    if !node.detail.is_empty() {
        card = card.child(div().mt(px(8.)).text_size(px(12.)).line_height(px(16.)).text_color(sk.text).line_clamp(2).child(node.detail));
    }
    if failed {
        card = card.child(div().mt(px(12.)).flex().items_center().gap(px(10.))
            .child(div().id(format!("afg-retry-{id}")).h(px(28.)).pl(px(if sk.round { 10. } else { 8. })).pr(px(if sk.round { 12. } else { 10. }))
                .rounded(px(if sk.round { 999. } else { 6. })).bg(sk.card).shadow(sk.shadow.clone())
                .flex().items_center().gap(px(6.)).text_size(px(13.)).line_height(px(20.)).font_weight(sk.retry_w).text_color(sk.ink).cursor_pointer()
                .hover(|el| el.bg(hue(0xfafafaff)))
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.agent_flame_graph.auto = false;
                    g.agent_flame_graph.retry = Some(id);
                    g.agent_flame_graph.retry_p = 0.;
                    cx.notify();
                }))
                .child(glyph(Glyph::Retry, sk.ink, 14.)).child("Retry"))
            .child(div().flex().items_center()
                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child("or press"))
                .child(div().ml(px(2.)).min_w(px(18.)).h(px(18.)).px(px(4.)).rounded(px(if sk.round { 6. } else { 4. })).bg(sk.fill)
                    .flex().items_center().justify_center().text_size(px(12.)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).text_color(sk.text).child("R"))));
    }
    Some(card.into_any_element())
}
fn stat(label: &'static str, value: String, share: Option<&str>, sk: &Skin) -> AnyElement {
    div().w(px(122.)).min_w_0()
        .child(div().text_size(px(12.)).line_height(px(16.)).text_color(sk.muted).child(label))
        .child(div().flex().items_center().overflow_hidden().text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::MEDIUM).font_features(nums()).text_color(sk.ink).whitespace_nowrap()
            .child(div().min_w_0().overflow_hidden().text_ellipsis().child(value))
            .children(share.map(|share| div().flex_shrink_0().font_weight(FontWeight::NORMAL).text_color(sk.muted).child(format!(" · {share}")))))
        .into_any_element()
}
fn tip_icon(node: &Rec, running: bool, swatch: Hsla, sk: &Skin) -> AnyElement {
    if node.kind == Kind::Agent { return pixel_mark(node.id, running, sk.mark, 16.).into_any_element(); }
    if let Some(kind) = brand_glyph(node.brand) { return glyph(kind, sk.text, 14.).into_any_element(); }
    div().size(px(8.)).rounded(px(2.)).bg(swatch).into_any_element()
}
fn pixel_mark(id: &'static str, busy: bool, color: Hsla, size: f32) -> impl IntoElement {
    let bits = mark_bits(id);
    let cell = size * 3. / 16.;
    let gap = size * 1.5 / 16.;
    let origin = (size - (3. * cell + 2. * gap)) / 2.;
    let mut mark = div().relative().size(px(size));
    for i in 0..9 {
        if !bits[i] { continue; }
        let x = origin + (i % 3) as f32 * (cell + gap);
        let y = origin + (i / 3) as f32 * (cell + gap);
        let dot = div().absolute().left(px(x)).top(px(y)).size(px(cell)).rounded(px(0.75)).bg(color);
        mark = mark.child(if busy {
            let delay = PIXEL_DELAY[i];
            dot.with_animation(format!("afg-px-{id}-{i}"), Animation::new(Duration::from_millis(1200)).repeat(), move |el, t| {
                let local = (t - delay / 1200.).rem_euclid(1.);
                el.opacity(1. - 0.8 * (local * std::f32::consts::PI).sin())
            }).into_any_element()
        } else { dot.into_any_element() });
    }
    mark
}
}
