//! Tool Calls Network. The run starts at 58s, advances 1.5×, and holds at 2m 14s.
//! Clicks freeze the run clock. Breathe, sweep, pixel marks and fades keep moving.

use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::sync::Arc;
use gpui_kit::prelude::*;
use gpui_kit::*;
use super::gallery::Gallery;
use crate::look::Look;
pub(crate) const START: f32 = 58_000.;
pub(crate) const END: f32 = 134_000.;
pub(crate) const TICK: f32 = 50.;
pub(crate) const SPEED: f32 = 1.5;
pub(crate) const FOLLOW: f32 = 36_000.;
pub(crate) const CARD: f32 = 920.;
pub(crate) const STRIP: f32 = 896.;
pub(crate) const ROW: f32 = 28.;
pub(crate) const VIEW_H: f32 = 340.;
pub(crate) const WF: f32 = 287.;
pub(crate) const NICE: [f32; 25] = [
    10., 15., 20., 30., 45., 60., 90., 120., 150., 180., 240., 300., 450., 600., 900., 1_200.,
    1_800., 2_700., 3_600., 5_400., 7_200., 10_800., 21_600., 43_200., 86_400.,
];
pub(crate) const AGENTS: [&str; 5] = ["Planner", "Researcher", "Coder", "Test Runner", "Writer"];
pub(crate) const AGENT_INK: [u32; 5] = [0x0060e2c7, 0xa651f0d9, 0x14a078d9, 0xf28a2ee6, 0xee3e9ecc];
pub(crate) const SYSTEMS: [&str; 5] = [
    "You are the Planner. Break the release into tasks, hand them out and decide when it ships.",
    "You are the Researcher. Find the cause, cite the code and the docs, keep it short.",
    "You are the Coder. Make the smallest change that fixes it, with tests.",
    "You are the Test Runner. Run the suite, read the failures, report what broke and why.",
    "You are the Writer. Plain words, one idea per sentence, no marketing.",
];
pub(crate) const PROMPT: &str = "Ship v2.4: invoice totals are off by 1\u{00a2} when a line has three decimals.";
pub(crate) const PIXEL: [f32; 9] = [0., 120., 240., 120., 240., 360., 240., 360., 480.];

pub(crate) struct Call {
    pub(crate) id: &'static str,
    pub(crate) agent: u8,
    pub(crate) kind: u8,
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) start: f32,
    pub(crate) dur: f32,
    pub(crate) q: f32,
    pub(crate) w: f32,
    pub(crate) tin: u32,
    pub(crate) tout: u32,
    pub(crate) bytes: u32,
    pub(crate) code: &'static str,
    pub(crate) fail: bool,
    pub(crate) retry: f32,
    pub(crate) error: &'static str,
    pub(crate) body: &'static str,
    pub(crate) req: &'static str,
    pub(crate) res: &'static str,
}

pub(crate) const fn llm(
    id: &'static str, agent: u8, name: &'static str, detail: &'static str, start: f32, dur: f32,
    q: f32, w: f32, tin: u32, tout: u32, body: &'static str,
) -> Call {
    Call {
        id, agent, kind: 0, name, detail, start, dur, q, w, tin, tout, bytes: 0, code: "200",
        fail: false, retry: 0., error: "", body, req: "", res: "",
    }
}

pub(crate) const fn tool(
    id: &'static str, agent: u8, name: &'static str, detail: &'static str, start: f32, dur: f32,
    bytes: u32, code: &'static str, fail: bool, error: &'static str, req: &'static str, res: &'static str,
) -> Call {
    Call {
        id, agent, kind: 1, name, detail, start, dur, q: 50., w: 0., tin: 0, tout: 0, bytes, code,
        fail, retry: 0., error, body: "", req, res,
    }
}
pub(crate) const CALLS: &[Call] = &[
    llm("p1", 0, "claude-opus-5.5", "plan the release", 0., 7400., 120., 1400., 4210, 1850, "Five tasks: find the cause, fix it, test it, write the changelog and the help article, ship behind a review."),
    tool("n1", 0, "notion.fetch_page", "Release checklist", 7600., 1100., 24800, "200", false, "", r#"{"page_id":"c41f…9e2","format":"markdown"}"#, r#"{"title":"Release checklist","last_edited":"2026-11-21","blocks":38}"#),
    llm("p2", 0, "claude-opus-5.5", "split into tasks", 8900., 5200., 80., 900., 6120, 1240, ""),
    llm("r1", 1, "gemini-3-pro", "find the rounding bug", 14300., 4600., 400., 1100., 3820, 620, ""),
    tool("r2", 1, "github.search_code", "round( in billing/", 19100., 1300., 18400, "200", false, "", r#"{"q":"round( path:billing/","repo":"acme/billing","per_page":30}"#, r#"{"total_count":14,"items":[{"path":"billing/totals.ts","line":42},{"path":"billing/totals.ts","line":88},{"path":"billing/tax.ts","line":17}]}"#),
    tool("r3", 1, "github.search_code", "toFixed( in billing/", 19200., 1100., 9600, "200", false, "", r#"{"q":"toFixed( path:billing/","repo":"acme/billing","per_page":30}"#, r#"{"total_count":6,"items":[{"path":"billing/format.ts","line":12},{"path":"billing/totals.ts","line":91}]}"#),
    tool("r4", 1, "github.search_code", "taxRate in billing/", 19300., 1600., 31200, "200", false, "", r#"{"q":"taxRate path:billing/","repo":"acme/billing","per_page":30}"#, r#"{"total_count":22,"items":[{"path":"billing/tax.ts","line":8},{"path":"billing/tax.ts","line":31},{"path":"billing/invoice.ts","line":140}]}"#),
    tool("r5", 1, "notion.fetch_page", "Billing rules", 21000., 1800., 142000, "200", false, "", r#"{"page_id":"a9d2…41c","format":"markdown"}"#, r#"{"title":"Billing rules","content":"Taxes are added per line, then rounded. Discounts are applied before tax."}"#),
    tool("r6", 1, "browser.open", "stripe.com/docs/currencies", 21200., 3400., 486000, "200", false, "", r#"{"url":"https://stripe.com/docs/currencies","wait_until":"networkidle"}"#, r#"{"status":200,"title":"Supported currencies","text":"Amounts are integers in the smallest currency unit…"}"#),
    llm("r7", 1, "gemini-3-pro", "summarize the findings", 25000., 6100., 80., 1300., 12400, 1480, "Totals round per line in billing/totals.ts:42, then again per invoice – a line with three decimals loses a cent."),
    llm("c1", 2, "gpt-5.5-codex", "read billing/totals.ts", 31600., 5400., 300., 800., 9080, 940, ""),
    tool("c2", 2, "shell.run", "git checkout -b fix/rounding", 37200., 600., 312, "200", false, "", r#"{"cmd":"git checkout -b fix/invoice-rounding","cwd":"~/acme/billing","timeout_ms":120000}"#, r#"{"exit_code":0,"stdout":"Switched to a new branch 'fix/invoice-rounding'"}"#),
    tool("c3", 2, "github.search_code", "callers of lineTotal", 37900., 1200., 12100, "200", false, "", r#"{"q":"lineTotal(","repo":"acme/billing","per_page":30}"#, r#"{"total_count":9,"items":[{"path":"billing/invoice.ts","line":64},{"path":"billing/credit-note.ts","line":22}]}"#),
    llm("c4", 2, "gpt-5.5-codex", "write the fix", 39400., 11800., 80., 1000., 12200, 4120, "Round once per invoice, after tax, half to even. Lines keep full precision. 5 files, +128 \u{2212}41."),
    tool("c5", 2, "shell.run", "apply patch – 5 files", 51400., 900., 1840, "200", false, "", r#"{"cmd":"git apply fix.patch","cwd":"~/acme/billing","timeout_ms":120000}"#, r#"{"exit_code":0,"stdout":"5 files changed, 128 insertions(+), 41 deletions(-)"}"#),
    tool("t1", 3, "shell.run", "npm test -- billing", 52600., 9800., 64200, "exit 1", true, "2 of 312 tests failed – billing/tax.test.ts: rounds half to even, keeps the line precision.", r#"{"cmd":"npm test -- billing","cwd":"~/acme/billing","timeout_ms":120000}"#, "{\"exit_code\":1,\"stdout\":\"FAIL billing/tax.test.ts\\n  \u{2715} rounds half to even (12 ms)\\n  \u{2715} keeps the line precision (4 ms)\\n\\nTests: 2 failed, 310 passed, 312 total\"}"),
    llm("t2", 3, "gpt-5.5-mini", "read the failures", 62600., 3100., 80., 500., 7800, 410, "tax.test.ts expects 48.00 – the fix rounds half up, the spec says half to even."),
    llm("c6", 2, "gpt-5.5-codex", "fix half-to-even", 66000., 6400., 80., 900., 9100, 1650, ""),
    tool("c7", 2, "shell.run", "apply patch – 1 file", 72600., 500., 420, "200", false, "", r#"{"cmd":"git apply fix-2.patch","cwd":"~/acme/billing","timeout_ms":120000}"#, r#"{"exit_code":0,"stdout":"1 file changed, 6 insertions(+), 3 deletions(-)"}"#),
    tool("t3", 3, "shell.run", "npm test -- billing", 73400., 8900., 61800, "200", false, "", r#"{"cmd":"npm test -- billing","cwd":"~/acme/billing","timeout_ms":120000}"#, "{\"exit_code\":0,\"stdout\":\"PASS billing/totals.test.ts (88)\\nPASS billing/tax.test.ts (64)\\nPASS billing/invoice.test.ts (160)\\n\\nTests: 312 passed, 312 total\"}"),
    tool("t4", 3, "browser.open", "staging.acme.dev/invoices", 82600., 1400., 1180, "401", true, "401 Unauthorized – the staging session expired, so the invoice screenshot wasn't taken.", r#"{"url":"https://staging.acme.dev/invoices/INV-2041","wait_until":"networkidle","screenshot":true}"#, r#"{"status":401,"error":"unauthorized","message":"The session expired at 10:41. Sign in again."}"#),
    llm("t5", 3, "gpt-5.5-mini", "skip the visual check", 84200., 2200., 80., 400., 3200, 180, ""),
    tool("c8", 2, "github.create_pull_request", "#482 Round once per invoice", 86600., 2600., 24100, "201", false, "", r#"{"head":"fix/invoice-rounding","base":"main","title":"Round once per invoice","draft":false}"#, r#"{"number":482,"url":"https://github.com/acme/billing/pull/482","files_changed":6,"additions":134,"deletions":44}"#),
    Call { id: "w1", agent: 4, kind: 0, name: "claude-sonnet-5.5", detail: "draft the changelog", start: 89400., dur: 7600., q: 80., w: 1200., tin: 7400, tout: 1320, bytes: 0, code: "200", fail: false, retry: 87000., error: "Too Many Requests – retry after 2s", body: "Invoice totals now round once, after tax – no more cent-off totals on lines with three decimals.", req: "", res: "" },
    tool("w2", 4, "notion.fetch_page", "Changelog template", 89500., 900., 8200, "200", false, "", r#"{"page_id":"77be…0aa","format":"markdown"}"#, r#"{"title":"Changelog template","blocks":9}"#),
    tool("w3", 4, "github.search_code", "merged since v2.3", 89600., 1400., 14600, "200", false, "", r#"{"q":"is:merged merged:>2026-11-18","repo":"acme/billing","per_page":30}"#, r##"{"total_count":7,"items":[{"path":"#471","line":null},{"path":"#474","line":null},{"path":"#478","line":null}]}"##),
    llm("p3", 0, "claude-opus-5.5", "review PR #482", 89800., 9600., 80., 2100., 16800, 1960, "Approve with one nit: name the rounding mode in the function, not in a comment."),
    llm("r8", 1, "gemini-3-pro", "check the edge cases", 92000., 5800., 80., 900., 8800, 960, ""),
    llm("w4", 4, "claude-sonnet-5.5", "write the help article", 97400., 10200., 80., 900., 9200, 2840, ""),
    tool("r9", 1, "browser.open", "en.wikipedia.org/wiki/Rounding", 98000., 2100., 312000, "200", false, "", r#"{"url":"https://en.wikipedia.org/wiki/Rounding#Rounding_half_to_even"}"#, r#"{"status":200,"title":"Rounding – Wikipedia"}"#),
    tool("p4", 0, "github.search_code", "tests touching tax", 99600., 1000., 7900, "200", false, "", r#"{"q":"tax path:billing/**/*.test.ts","repo":"acme/billing","per_page":30}"#, r#"{"total_count":4,"items":[{"path":"billing/tax.test.ts","line":1},{"path":"billing/invoice.test.ts","line":12}]}"#),
    tool("p5", 0, "linear.create_issue", "BIL-519 Backfill rounded totals", 101000., 900., 2100, "201", false, "", r#"{"team":"BIL","title":"Backfill rounded totals","priority":2}"#, r#"{"id":"BIL-519","url":"https://linear.app/acme/issue/BIL-519"}"#),
    tool("p6", 0, "linear.create_issue", "BIL-520 Staging login for bots", 101200., 800., 2040, "201", false, "", r#"{"team":"BIL","title":"Staging login for bots","priority":3}"#, r#"{"id":"BIL-520","url":"https://linear.app/acme/issue/BIL-520"}"#),
    llm("c9", 2, "gpt-5.5-codex", "address the review", 101600., 7200., 80., 900., 10200, 1180, ""),
    tool("w5", 4, "notion.fetch_page", "Help center – Invoices", 107800., 1300., 56000, "200", false, "", r#"{"page_id":"e012…7c4","format":"markdown"}"#, r#"{"title":"Help center – Invoices","blocks":64}"#),
    tool("c10", 2, "shell.run", "git push", 109000., 1600., 640, "200", false, "", r#"{"cmd":"git push origin fix/invoice-rounding","cwd":"~/acme/billing","timeout_ms":120000}"#, "{\"exit_code\":0,\"stdout\":\"To github.com:acme/billing.git\\n   3f2a1c0..9b41e7d  fix/invoice-rounding\"}"),
    llm("w6", 4, "claude-sonnet-5.5", "tighten the copy", 109400., 4800., 80., 900., 5600, 820, ""),
    tool("t6", 3, "shell.run", "npm test -- billing", 110800., 8400., 62400, "200", false, "", r#"{"cmd":"npm test -- billing","cwd":"~/acme/billing","timeout_ms":120000}"#, r#"{"exit_code":0,"stdout":"Tests: 312 passed, 312 total"}"#),
    tool("w7", 4, "slack.post_message", "#releases – draft", 114400., 700., 1200, "200", false, "", r##"{"channel":"#releases","text":"Draft changelog for v2.4 – have a look before 3pm."}"##, r#"{"ok":true,"ts":"1764062210.4"}"#),
    llm("p7", 0, "claude-opus-5.5", "go / no-go", 119400., 6200., 80., 1600., 11600, 940, "Go. Tests pass, the review is addressed, the changelog is ready."),
    tool("c11", 2, "shell.run", "npm run build", 119600., 7800., 9400, "200", false, "", r#"{"cmd":"npm run build","cwd":"~/acme/billing","timeout_ms":120000}"#, "{\"exit_code\":0,\"stdout\":\"\\u{2713} built in 7.6s\"}"),
    llm("r10", 1, "gemini-3-pro", "final check", 120000., 4400., 80., 900., 6400, 380, ""),
    tool("p8", 0, "slack.post_message", "#releases – Ship v2.4", 125800., 800., 1400, "200", false, "", r##"{"channel":"#releases","text":"v2.4 is out – invoice totals round once, after tax."}"##, r#"{"ok":true,"ts":"1764062290.1"}"#),
    tool("p9", 0, "linear.create_issue", "BIL-521 Watch rounding", 126000., 700., 2080, "201", false, "", r#"{"team":"BIL","title":"Watch rounding complaints for a week","priority":3}"#, r#"{"id":"BIL-521"}"#),
    llm("w9", 4, "claude-sonnet-5.5", "summary for the team", 126000., 5600., 80., 900., 4800, 760, ""),
    tool("w8", 4, "slack.post_message", "#support – heads-up", 126400., 900., 1300, "200", false, "", r##"{"channel":"#support","text":"Heads-up: totals on old invoices may change by 1¢ after the backfill."}"##, r#"{"ok":true,"ts":"1764062301.8"}"#),
    tool("t7", 3, "shell.run", "smoke test", 127200., 4100., 12600, "200", false, "", r#"{"cmd":"npm run smoke","cwd":"~/acme/billing","timeout_ms":120000}"#, "{\"exit_code\":0,\"stdout\":\"\\u{2713} 18 checks\"}"),
    llm("p10", 0, "claude-opus-5.5", "wrap up", 128400., 5600., 80., 800., 9400, 620, ""),
];
#[derive(Clone, Copy)]
pub(crate) struct Item {
    pub(crate) ix: u16,
    pub(crate) first: f32,
    pub(crate) start: f32,
    pub(crate) end: f32,
    pub(crate) dur: f32,
    pub(crate) q: f32,
    pub(crate) w: f32,
    pub(crate) rest: f32,
    pub(crate) status: u8,
    pub(crate) busy: bool,
    pub(crate) retried: bool,
    pub(crate) tokens: u32,
    pub(crate) size: u32,
    pub(crate) bytes_on: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Drag {
    pub(crate) mode: u8,
    pub(crate) x0: f32,
    pub(crate) t0: f32,
    pub(crate) a: f32,
    pub(crate) b: f32,
}

pub(crate) struct Span {
    pub(crate) range: f32,
    pub(crate) from: f32,
    pub(crate) span: f32,
    pub(crate) window: bool,
    pub(crate) live: bool,
}

pub(crate) fn project(now: f32) -> Vec<Item> {
    let mut out = Vec::new();
    for (ix, c) in CALLS.iter().enumerate() {
        let full = c.start + c.dur;
        let retry = c.retry > 0.;
        if c.start > now && !(retry && c.retry <= now) {
            continue;
        }
        let mut status = if c.fail { 3 } else { 2 };
        let mut start = c.start;
        let mut ended = true;
        let mut q0 = c.q;
        let mut known = true;
        let mut tin = c.tin;
        let mut tout = c.tout;
        let mut bytes_on = c.kind == 1;
        let mut retried = retry;
        if now < full {
            ended = false;
            if retry && now < c.retry + 320. {
                status = 1;
                start = c.retry;
                q0 = 0.;
                known = false;
                tout = 0;
                retried = false;
            } else if now < c.start {
                status = 0;
                tout = 0;
            } else if now < c.start + c.q {
                status = 0;
                tin = 0;
                tout = 0;
                bytes_on = false;
            } else if c.kind == 0 {
                status = 1;
                let past = now >= c.start + c.q + c.w;
                if !past {
                    known = false;
                }
                tout = if past {
                    let denom = (full - c.start - c.q - c.w).max(1.);
                    ((c.tout as f32 * ((now - c.start - c.q - c.w) / denom).min(1.)).round()) as u32
                } else {
                    0
                };
            } else {
                status = 1;
                bytes_on = false;
            }
        }
        let busy = status <= 1;
        let end = if ended { full } else { now.max(start) };
        let dur = (end - start).max(0.);
        let q = if status == 0 { dur } else { q0.clamp(0., dur) };
        let w = if c.kind != 0 {
            0.
        } else if status == 1 && !known {
            (dur - q).max(0.)
        } else {
            c.w.clamp(0., (dur - q).max(0.))
        };
        let tokens = tin + tout;
        out.push(Item {
            ix: ix as u16,
            first: if retried { c.retry.min(start) } else { start },
            start,
            end,
            dur,
            q,
            w,
            rest: (dur - q - w).max(0.),
            status,
            busy,
            retried,
            tokens,
            size: if c.kind == 0 { tokens.saturating_mul(4) } else if bytes_on { c.bytes } else { 0 },
            bytes_on,
        });
    }
    out
}
pub(crate) fn nice(ms: f32) -> f32 {
    NICE.iter().map(|step| step * 1000.).find(|n| *n >= ms).unwrap_or(86_400_000.)
}
pub(crate) fn span_of(now: f32, brush: Option<(f32, f32)>, trailing: bool) -> Span {
    let items = project(now);
    let live = now < END;
    let mut far = if live { now } else { 0. };
    for it in &items {
        far = far.max(it.end);
    }
    let range = nice((far * 1.08).max(10_000.));
    let window = live && brush.is_none() && trailing && range > FOLLOW;
    let (from, span) = if let Some((a, b)) = brush {
        (a, (b - a).max(1.))
    } else if window {
        ((now + FOLLOW * 0.08 - FOLLOW).max(0.), FOLLOW)
    } else {
        (0., range)
    };
    Span { range, from, span, window, live }
}
pub(crate) fn glide(cur: f32, goal: f32) -> f32 {
    let next = cur + (goal - cur) * (1. - (-TICK / 110.).exp());
    if (next - goal).abs() < 0.5 { goal } else { next }
}
pub(crate) fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    let mut u = x;
    for _ in 0..6 {
        let slope = bez_slope(u, 0.32, 0.24);
        if slope.abs() < 1e-4 {
            break;
        }
        u = (u - (bez(u, 0.32, 0.24) - x) / slope).clamp(0., 1.);
    }
    bez(u, 0.72, 1.)
}
pub(crate) fn bez(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1. - t;
    3. * u * u * t * p1 + 3. * u * t * t * p2 + t * t * t
}
pub(crate) fn bez_slope(t: f32, p1: f32, p2: f32) -> f32 {
    let u = 1. - t;
    3. * u * u * p1 + 6. * u * t * (p2 - p1) + 3. * t * t * (1. - p2)
}
pub(crate) fn risen(born: f32, motion: f32, ms: f32) -> f32 {
    if born < 0. { 0. } else { ease(((motion - born) / ms).clamp(0., 1.)) }
}
pub(crate) fn compact(n: u32) -> String {
    let t = n as f32;
    if t < 1000. {
        return format!("{n}");
    }
    let units = [(1e3, "K"), (1e6, "M"), (1e9, "B"), (1e12, "T")];
    let mut i = 0;
    while i < 3 && t / units[i].0 >= 999.95 {
        i += 1;
    }
    let text = format!("{:.1}", t / units[i].0);
    format!("{}{}", text.strip_suffix(".0").unwrap_or(&text), units[i].1)
}
pub(crate) fn byte_label(n: u32) -> String {
    let t = n as f32;
    if t < 1000. {
        return format!("{n} B");
    }
    let names = ["KB", "MB", "GB", "TB", "PB"];
    let mut v = t / 1000.;
    let mut i = 0;
    while i < 4 && v >= 999.95 {
        v /= 1000.;
        i += 1;
    }
    let text = format!("{v:.1}");
    format!("{} {}", text.strip_suffix(".0").unwrap_or(&text), names[i])
}
pub(crate) fn dur_label(ms: f32) -> String {
    let t = ms.max(0.);
    if t < 1000. {
        return format!("{}ms", t.round() as i32);
    }
    if t < 10_000. {
        return format!("{:.1}s", t / 1000.);
    }
    let n = (t / 1000.).round() as i32;
    if n < 60 {
        return format!("{n}s");
    }
    let m = n / 60;
    if m < 60 {
        return format!("{m}m {:02}s", n % 60);
    }
    let h = m / 60;
    if h < 24 {
        format!("{h}h {:02}m", m % 60)
    } else {
        format!("{}d {}h", h / 24, h % 24)
    }
}
pub(crate) fn tick_label(ms: f32) -> String {
    let t = (ms / 1000.).round() as i32;
    if t < 60 {
        return format!("{t}s");
    }
    if t >= 3600 {
        let h = t / 3600;
        let m = (t % 3600) / 60;
        return if m == 0 { format!("{h}h") } else { format!("{h}h {m}m") };
    }
    let m = t / 60;
    let s = t % 60;
    if s == 0 { format!("{m}m") } else { format!("{m}m {s}s") }
}

pub(crate) fn keep(it: &Item, filter: u8, query: &str, brush: Option<(f32, f32)>) -> bool {
    let c = &CALLS[it.ix as usize];
    let ok = match filter {
        1 => c.kind == 0,
        2 => c.kind == 1,
        3 => it.status == 3,
        4 => it.retried,
        _ => true,
    };
    if !ok {
        return false;
    }
    if let Some((a, b)) = brush {
        if !(it.first <= b && it.end >= a) {
            return false;
        }
    }
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    let q = q.to_lowercase();
    c.name.to_lowercase().contains(&q)
        || c.detail.to_lowercase().contains(&q)
        || AGENTS[c.agent as usize].to_lowercase().contains(&q)
        || c.code.to_lowercase().contains(&q)
}

pub(crate) fn order(mut items: Vec<Item>, sort: u8, dir: i8) -> Vec<Item> {
    items.sort_by(|a, b| {
        use std::cmp::Ordering::*;
        let cmp = if sort == 0 {
            CALLS[a.ix as usize].name.cmp(CALLS[b.ix as usize].name)
        } else {
            let (va, vb) = match sort {
                1 => (a.size as f32, b.size as f32),
                2 => (a.dur, b.dur),
                _ => (a.first, b.first),
            };
            va.partial_cmp(&vb).unwrap_or(Equal)
        };
        let cmp = if dir < 0 { cmp.reverse() } else { cmp };
        if sort == 0 {
            cmp.then(a.ix.cmp(&b.ix))
        } else {
            let second = a.first.partial_cmp(&b.first).unwrap_or(Equal);
            cmp.then(if dir < 0 { second.reverse() } else { second }).then(a.ix.cmp(&b.ix))
        }
    });
    items
}

pub(crate) fn tally(items: &[Item]) -> [usize; 5] {
    let mut n = [0, 0, 0, 0, 0];
    n[0] = items.len();
    for it in items {
        if CALLS[it.ix as usize].kind == 0 { n[1] += 1; } else { n[2] += 1; }
        if it.status == 3 { n[3] += 1; }
        if it.retried { n[4] += 1; }
    }
    n
}

pub(crate) fn lanes(items: &[Item], cache: &mut [u8], range: f32) -> (Vec<u8>, usize) {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        items[a].first.partial_cmp(&items[b].first).unwrap_or(std::cmp::Ordering::Equal).then(items[a].ix.cmp(&items[b].ix))
    });
    let gap = range / 160.;
    let mut free: Vec<f32> = Vec::new();
    let mut out = vec![0u8; CALLS.len()];
    for i in order {
        let it = &items[i];
        let mut lane = cache[it.ix as usize];
        let blocked = lane != 255 && free.get(lane as usize).copied().unwrap_or(f32::NEG_INFINITY) > it.first;
        if lane == 255 || blocked {
            lane = free.iter().position(|t| *t <= it.first).map(|i| i as u8).unwrap_or(free.len() as u8);
            cache[it.ix as usize] = lane;
        }
        let slot = lane as usize;
        if free.len() <= slot {
            free.resize(slot + 1, f32::NEG_INFINITY);
        }
        free[slot] = if it.busy { f32::INFINITY } else { free[slot].max(it.end + gap) };
        out[it.ix as usize] = lane;
    }
    (out, free.len().max(4))
}

pub(crate) fn near(scroll: &ScrollHandle) -> bool {
    let max = scroll.max_offset().y.as_f32();
    max < 8. || (scroll.offset().y.as_f32() + max).abs() < ROW / 2.
}

pub(crate) fn hue(color: u32) -> Hsla {
    rgba(color).into()
}

pub(crate) fn nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
pub(crate) fn breathe(motion: f32) -> f32 {
    1. - 0.65 * ((motion / 1400.).rem_euclid(1.) * PI).sin()
}
pub(crate) fn cap(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub(crate) fn pretty(src: &str) -> String {
    let mut out = String::new();
    let mut indent: i32 = 0;
    let mut in_str = false;
    let mut esc = false;
    for c in src.chars() {
        if in_str {
            out.push(c);
            if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; }
            continue;
        }
        match c {
            '"' => { in_str = true; out.push(c); }
            '{' | '[' => {
                out.push(c);
                indent += 1;
                out.push('\n');
                for _ in 0..indent { out.push_str("  "); }
            }
            '}' | ']' => {
                indent = (indent - 1).max(0);
                out.push('\n');
                for _ in 0..indent { out.push_str("  "); }
                out.push(c);
            }
            ',' => {
                out.push(',');
                out.push('\n');
                for _ in 0..indent { out.push_str("  "); }
            }
            ':' => out.push_str(": "),
            ' ' | '\n' | '\t' => {}
            _ => out.push(c),
        }
    }
    out.replace("\\n", "\n")
}

pub(crate) fn request_of(c: &Call) -> String {
    if !c.req.is_empty() {
        return pretty(c.req);
    }
    pretty(&format!(
        r#"{{"model":"{}","max_tokens":4096,"temperature":0.2,"messages":[{{"role":"system","content":"{}"}},{{"role":"user","content":"{} – {}"}}],"tools":["github.search_code","notion.fetch_page","shell.run"]}}"#,
        c.name, SYSTEMS[c.agent as usize], cap(c.detail), PROMPT
    ))
}

pub(crate) fn response_of(c: &Call) -> String {
    if !c.res.is_empty() {
        return pretty(c.res);
    }
    let content = if c.body.is_empty() { format!("Done – {}.", c.detail) } else { c.body.to_string() };
    pretty(&format!(
        r#"{{"id":"msg_{}7f3a","stop_reason":"end_turn","content":"{}","usage":{{"input_tokens":{},"output_tokens":{}}}}}"#,
        c.id, content, c.tin, c.tout
    ))
}
pub(crate) fn brand(name: &str) -> u8 {
    if name.starts_with("claude") { 0 }
    else if name.starts_with("gpt") { 1 }
    else if name.starts_with("gemini") { 2 }
    else if name.starts_with("github") { 3 }
    else if name.starts_with("notion") { 4 }
    else if name.starts_with("slack") { 5 }
    else if name.starts_with("linear") { 6 }
    else if name.starts_with("shell") { 7 }
    else { 8 }
}

pub(crate) const fn mark_bits(id: &[u8]) -> [bool; 9] {
    let mut t: u32 = 0;
    let mut i = 0;
    while i < id.len() {
        t = t.wrapping_mul(31).wrapping_add(id[i] as u32);
        i += 1;
    }
    let mut n = 0;
    while n < 64 {
        let bits = (t >> (n % 26)) & 63;
        let mut row = [false; 9];
        let mut ones = 0;
        let mut g = 0;
        while g < 3 {
            let a = (bits >> (g * 2)) & 1 == 1;
            let b = (bits >> (g * 2 + 1)) & 1 == 1;
            row[g * 3] = a;
            row[g * 3 + 1] = b;
            row[g * 3 + 2] = a;
            ones += a as u8 + b as u8 + a as u8;
            g += 1;
        }
        if ones >= 5 {
            return row;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12345);
        n += 1;
    }
    [true, false, true, false, true, false, true, false, true]
}
pub(crate) const MARKS: [[bool; 9]; 5] = [
    mark_bits(b"planner"),
    mark_bits(b"researcher"),
    mark_bits(b"coder"),
    mark_bits(b"tests"),
    mark_bits(b"writer"),
];

pub(crate) struct Skin {
    pub(crate) clean: bool,
    pub(crate) ink: u32,
    pub(crate) text: u32,
    pub(crate) muted: u32,
    pub(crate) faint: u32,
    pub(crate) line: u32,
    pub(crate) hover: u32,
    pub(crate) selected: u32,
    pub(crate) track: u32,
    pub(crate) fill: u32,
    pub(crate) card: f32,
    pub(crate) seg: f32,
    pub(crate) seg_x: f32,
    pub(crate) search: f32,
    pub(crate) search_l: f32,
    pub(crate) search_r: f32,
    pub(crate) strip: f32,
    pub(crate) icon: f32,
    pub(crate) icon_lg: f32,
    pub(crate) badge: f32,
    pub(crate) badge_x: f32,
    pub(crate) pill: f32,
    pub(crate) chip: f32,
    pub(crate) legend: f32,
    pub(crate) code: f32,
    pub(crate) head: FontWeight,
}

pub(crate) fn skin(look: Look) -> Skin {
    let clean = look == Look::Clean;
    if clean {
        Skin {
            clean, ink: 0x000000e0, text: 0x0000009c, muted: 0x00000073, faint: 0x00000045,
            line: 0x0000000f, hover: 0x00000006, selected: 0x0000000d, track: 0x0000000b, fill: 0x0000000f,
            card: 14., seg: 6., seg_x: 9., search: 8., search_l: 9., search_r: 4., strip: 8.,
            icon: 5., icon_lg: 7., badge: 4., badge_x: 5., pill: 5., chip: 6., legend: 10., code: 8.,
            head: FontWeight::MEDIUM,
        }
    } else {
        Skin {
            clean, ink: 0x171717ff, text: 0x6b6b6bff, muted: 0x8a8a8aff, faint: 0xb5b5b5ff,
            line: 0xecececff, hover: 0x00000006, selected: 0xf3f3f3ff, track: 0xf3f3f3ff, fill: 0xecececff,
            card: 16., seg: 999., seg_x: 10., search: 999., search_l: 12., search_r: 6., strip: 10.,
            icon: 6., icon_lg: 8., badge: 999., badge_x: 6., pill: 999., chip: 999., legend: 12., code: 10.,
            head: FontWeight::SEMIBOLD,
        }
    }
}

pub(crate) fn card_shadow(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000001a)).blur_radius(px(1.)).spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000a)).blur_radius(px(2.)),
        ]
    }
}

pub(crate) fn raised(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x0000000f)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(1.), hue(0x00000014)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000f)).blur_radius(px(2.)),
        ]
    }
}

pub(crate) fn grip_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), hue(0x0000004d)).spread_radius(px(0.5)),
        BoxShadow::new(px(0.), px(1.), hue(0x0000001f)).blur_radius(px(2.)),
    ]
}

pub(crate) fn pop(sk: &Skin) -> Vec<BoxShadow> {
    if sk.clean {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(0x00000014)).spread_radius(px(0.5)),
            BoxShadow::new(px(0.), px(10.), hue(0x0000002e)).blur_radius(px(24.)).spread_radius(px(-8.)),
            BoxShadow::new(px(0.), px(1.), hue(0x0000000d)).blur_radius(px(2.)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.), px(0.), hue(sk.line)).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(16.), hue(0x00000033)).blur_radius(px(32.)).spread_radius(px(-12.)),
        ]
    }
}

pub(crate) fn panel_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(-0.5), px(0.), hue(0x00000014)),
        BoxShadow::new(px(-16.), px(0.), hue(0x00000038)).blur_radius(px(32.)).spread_radius(px(-18.)),
    ]
}

pub(crate) fn inset(color: u32, spread: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), hue(color)).spread_radius(px(spread)).inset()
}

pub(crate) struct ToolCallsNetworkState {
    pub(crate) auto: bool,
    pub(crate) clock: f32,
    pub(crate) motion: f32,
    pub(crate) filter: u8,
    pub(crate) query: String,
    pub(crate) typing: bool,
    pub(crate) sort: u8,
    pub(crate) dir: i8,
    pub(crate) brush: Option<(f32, f32)>,
    pub(crate) brush_at: f32,
    pub(crate) drag: Option<Drag>,
    pub(crate) open: Option<u16>,
    pub(crate) closing: Option<(u16, f32)>,
    pub(crate) open_at: f32,
    pub(crate) tab: u8,
    pub(crate) copied_at: f32,
    pub(crate) legend: bool,
    pub(crate) legend_ms: f32,
    pub(crate) follow: bool,
    pub(crate) pending: u16,
    pub(crate) pending_at: f32,
    pub(crate) boot: u8,
    pub(crate) hold: u8,
    pub(crate) born: Vec<f32>,
    pub(crate) lanes: RefCell<Vec<u8>>,
    pub(crate) hot: Option<u16>,
    pub(crate) focus: RefCell<Option<FocusHandle>>,
    pub(crate) scroll: ScrollHandle,
    pub(crate) strip: Arc<Cell<(f32, f32)>>,
    pub(crate) view_range: f32,
    pub(crate) view_from: f32,
    pub(crate) view_span: f32,
}

impl ToolCallsNetworkState {
    pub(crate) fn new() -> Self {
        let span = span_of(START, None, true);
        let mut born = vec![-1.; CALLS.len()];
        let mut items = project(START);
        items.sort_by(|a, b| a.first.partial_cmp(&b.first).unwrap_or(std::cmp::Ordering::Equal).then(a.ix.cmp(&b.ix)));
        for (row, it) in items.iter().enumerate() {
            born[it.ix as usize] = (row as f32 * 22.).min(360.);
        }
        Self {
            auto: true, clock: START, motion: 0., filter: 0, query: String::new(), typing: false,
            sort: 3, dir: 1, brush: None, brush_at: -1., drag: None, open: None, closing: None,
            open_at: 0., tab: 0, copied_at: -9_999., legend: false, legend_ms: 0., follow: true,
            pending: 0, pending_at: 0., boot: 8, hold: 0, born, lanes: RefCell::new(vec![255; CALLS.len()]),
            hot: None, focus: RefCell::new(None), scroll: ScrollHandle::new(),
            strip: Arc::new(Cell::new((0., STRIP))), view_range: span.range, view_from: span.from,
            view_span: span.span,
        }
    }
    pub(crate) fn tick(&mut self) {
        self.motion += TICK;
        if self.legend {
            self.legend_ms += TICK;
        }
        if self.auto && self.clock < END {
            self.clock = (self.clock + TICK * SPEED).min(END);
        }
        self.note_new();
        let trailing = self.follow && self.sort == 3 && self.dir > 0;
        if self.drag.is_some() {
            self.snap(trailing);
        } else {
            let span = span_of(self.clock, self.brush, trailing);
            self.view_range = glide(self.view_range, span.range);
            self.view_from = glide(self.view_from, span.from);
            self.view_span = glide(self.view_span, span.span.max(1.));
        }
        if self.boot > 0 {
            self.boot -= 1;
            if self.follow {
                self.scroll.scroll_to_bottom();
                self.hold = self.hold.max(2);
            }
        }
        if self.hold > 0 {
            self.hold -= 1;
        } else if self.sort == 3 && self.dir > 0 {
            if near(&self.scroll) {
                self.follow = true;
                self.pending = 0;
            } else {
                self.follow = false;
            }
        }
    }
    pub(crate) fn note_new(&mut self) {
        let mut arrived = false;
        for it in project(self.clock) {
            if self.born[it.ix as usize] >= 0. {
                continue;
            }
            self.born[it.ix as usize] = self.motion;
            if self.follow && self.sort == 3 && self.dir > 0 {
                arrived = true;
            } else {
                if self.pending == 0 {
                    self.pending_at = self.motion;
                }
                self.pending += 1;
            }
        }
        if arrived {
            self.hold = 4;
            self.scroll.scroll_to_bottom();
        }
    }
    pub(crate) fn trailing(&self) -> bool {
        self.follow && self.sort == 3 && self.dir > 0
    }
    pub(crate) fn snap(&mut self, trailing: bool) {
        let span = span_of(self.clock, self.brush, trailing);
        self.view_range = span.range;
        self.view_from = span.from;
        self.view_span = span.span.max(1.);
    }
    pub(crate) fn retarget(&mut self) {
        self.pending = 0;
        if self.sort == 3 && self.dir > 0 {
            self.follow = true;
            self.hold = 6;
            self.scroll.scroll_to_bottom();
        } else {
            self.follow = false;
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
    }
    pub(crate) fn time_at(&self, x: f32) -> f32 {
        let (ox, w) = self.strip.get();
        if w < 1. { 0. } else { ((x - ox) / w).clamp(0., 1.) * self.view_range.max(1.) }
    }
    pub(crate) fn set_brush(&mut self, next: Option<(f32, f32)>) {
        let had = self.brush.is_some();
        if self.brush.is_none() && next.is_some() {
            self.brush_at = self.motion;
        }
        if next.is_none() {
            self.brush_at = -1.;
        }
        self.brush = next;
        if had != next.is_some() {
            self.retarget();
        }
        if self.drag.is_some() {
            self.snap(self.trailing());
        }
    }
    pub(crate) fn begin(&mut self, x: f32) {
        self.auto = false;
        let t = self.time_at(x);
        let (_, w) = self.strip.get();
        let slop = if w < 1. { 0. } else { 8. / w * self.view_range.max(1.) };
        let (a, b) = self.brush.unwrap_or((0., 0.));
        let mode = if self.brush.is_some() && (t - a).abs() <= slop {
            2
        } else if self.brush.is_some() && (t - b).abs() <= slop {
            3
        } else if self.brush.is_some() && t > a && t < b {
            1
        } else {
            0
        };
        self.drag = Some(Drag { mode, x0: x, t0: t, a, b });
    }
    pub(crate) fn drag_to(&mut self, x: f32) {
        let Some(drag) = self.drag else { return };
        if drag.mode == 0 && (x - drag.x0).abs() < 4. {
            return;
        }
        let t = self.time_at(x);
        let range = span_of(self.clock, None, false).range;
        let next = match drag.mode {
            1 => {
                let w = (drag.b - drag.a).max(0.);
                let a = (drag.a + (t - drag.t0)).clamp(0., (range - w).max(0.));
                (a, a + w)
            }
            2 => (t.min(drag.b), t.max(drag.b)),
            3 => (drag.a.min(t), drag.a.max(t)),
            _ => (drag.t0.min(t), drag.t0.max(t)),
        };
        let fresh = self.brush.is_none();
        self.brush = Some(next);
        if fresh {
            self.brush_at = self.motion;
            self.retarget();
        }
        self.snap(self.trailing());
    }
    pub(crate) fn end_drag(&mut self, x: f32) {
        let Some(drag) = self.drag.take() else { return };
        if drag.mode == 0 && (x - drag.x0).abs() < 4. {
            self.set_brush(None);
            return;
        }
        if let Some((a, b)) = self.brush {
            let range = span_of(self.clock, None, false).range;
            if b - a < range / 60. {
                self.brush = Some((a, (a + range / 60.).min(range)));
            }
        }
    }
    pub(crate) fn nudge(&mut self, right: bool, shift: bool) {
        let range = span_of(self.clock, None, false).range;
        let step = range / 50.;
        let dir = if right { 1. } else { -1. };
        let Some((a, b)) = self.brush else {
            self.set_brush(Some((0., range / 5.)));
            return;
        };
        if shift {
            self.brush = Some((a, (b + dir * step).clamp(a + range / 60., range)));
        } else {
            let w = b - a;
            let na = (a + dir * step).clamp(0., (range - w).max(0.));
            self.brush = Some((na, na + w));
        }
        self.snap(self.trailing());
    }
    pub(crate) fn sort_by(&mut self, key: u8) {
        self.auto = false;
        if self.sort == key {
            self.dir = -self.dir;
        } else {
            self.sort = key;
            self.dir = if key == 1 || key == 2 { -1 } else { 1 };
        }
        self.retarget();
    }
    pub(crate) fn toggle(&mut self, ix: u16) {
        self.auto = false;
        self.typing = false;
        if self.open == Some(ix) {
            self.closing = Some((ix, self.motion));
            self.open = None;
        } else {
            if self.open.is_none() {
                self.open_at = self.motion;
            }
            self.open = Some(ix);
            self.closing = None;
        }
    }
    pub(crate) fn on_key(&mut self, key: &str, typed: Option<&str>, shift: bool, chord: bool) {
        if self.typing && !chord {
            match key {
                "escape" => {
                    self.query.clear();
                    self.typing = false;
                    self.retarget();
                }
                "backspace" => {
                    pop_char(&mut self.query);
                    self.retarget();
                }
                _ => {
                    if let Some(ch) = typed {
                        if !ch.chars().any(|c| c.is_control()) {
                            self.query.push_str(ch);
                            self.retarget();
                        }
                    }
                }
            }
            return;
        }
        match key {
            "escape" => {
                if self.open.is_some() {
                    if let Some(ix) = self.open.take() {
                        self.closing = Some((ix, self.motion));
                    }
                } else if self.brush.is_some() {
                    self.set_brush(None);
                } else if !self.query.is_empty() {
                    self.query.clear();
                    self.retarget();
                }
            }
            "backspace" | "delete" if self.brush.is_some() => self.set_brush(None),
            "left" | "arrowleft" => self.nudge(false, shift),
            "right" | "arrowright" => self.nudge(true, shift),
            _ => {}
        }
    }
}

pub(crate) fn pop_char(text: &mut String) {
    if let Some((index, _)) = text.char_indices().next_back() {
        text.truncate(index);
    }
}

pub(crate) fn focus_of(cell: &RefCell<Option<FocusHandle>>, cx: &mut Context<Gallery>) -> FocusHandle {
    if cell.borrow().is_none() {
        *cell.borrow_mut() = Some(cx.focus_handle());
    }
    cell.borrow().clone().expect("focus")
}

pub(super) fn tool_calls_network_view(state: &ToolCallsNetworkState, look: Look, cx: &mut Context<Gallery>) -> AnyElement {
    super::tool_calls_network_view::render(state, look, cx)
}
