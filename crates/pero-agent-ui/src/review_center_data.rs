//! Item copy, diffs and the flag index shared by the queue and the stage.

use super::mark::Logo;

pub(crate) const CLAUSE: &str = "Each party's total liability under this Agreement is limited to the fees paid in the 12 months before the claim, except for breaches of confidentiality, gross negligence and indemnity obligations.";

const DRAFTS: [&str; 4] = ["1 months", " months", "2 months", "24 months"];

pub(crate) fn meta(id: super::Id) -> super::Meta {
    match id {
        super::Id::Retry => super::Meta { title: "Merge #511 – retries for webhook delivery", agent: "Coder", model: "GPT-6 Sol", kind: "Code change", risk: super::Risk::High, confidence: 410, age0: 28 * 60_000, why: "Deliveries time out under load – I added retries with backoff. Tests pass.", logo: Logo::OpenAi },
        super::Id::Clause => super::Meta { title: "Redline §7.2 Limitation of liability", agent: "Legal agent", model: "Opus 5.5", kind: "Contract clause", risk: super::Risk::High, confidence: 580, age0: 18 * 60_000, why: "Northwind asked for unlimited liability. The playbook caps it at 12 months of fees, so I kept the cap and added the carve-outs they usually accept.", logo: Logo::Claude },
        super::Id::Migration => super::Meta { title: "Split customers.name into first and last name", agent: "Data agent", model: "Opus 5.5", kind: "Migration", risk: super::Risk::Medium, confidence: 640, age0: 14 * 60_000, why: "Billing needs first names for invoices. 48,210 rows; the split takes about 40 seconds.", logo: Logo::Claude },
        super::Id::Rotate => super::Meta { title: "Rotate the Stripe API keys", agent: "Ops agent", model: "Sonnet 5.5", kind: "Plan", risk: super::Risk::Medium, confidence: 720, age0: 11 * 60_000, why: "The current key is 13 months old; the security policy asks for a rotation every 12.", logo: Logo::Claude },
        super::Id::Refund => super::Meta { title: "Refund order #4821 for Maya Chen", agent: "Support agent", model: "Sonnet 5.5", kind: "Refund", risk: super::Risk::Medium, confidence: 620, age0: 9 * 60_000, why: "Her blender arrived cracked – two photos in the ticket. Damaged items are covered within 30 days.", logo: Logo::Claude },
        super::Id::Triage => super::Meta { title: "Tag 14 tickets as Billing", agent: "Ops agent", model: "Haiku 5", kind: "Triage", risk: super::Risk::Low, confidence: 970, age0: 6 * 60_000, why: "All 14 mention an invoice, a charge or a refund in the first message.", logo: Logo::Claude },
        super::Id::Bump => super::Meta { title: "Bump @stripe/stripe-js to 4.2.1", agent: "Coder", model: "GPT-6 Mini", kind: "Code change", risk: super::Risk::Low, confidence: 950, age0: 4 * 60_000, why: "", logo: Logo::OpenAi },
        super::Id::Notes => super::Meta { title: "Post release notes to #announcements", agent: "Marketing agent", model: "GPT-6 Mini", kind: "Slack message", risk: super::Risk::Low, confidence: 910, age0: 2 * 60_000, why: "", logo: Logo::OpenAi },
        super::Id::Invoice => super::Meta { title: "Pay INV-2207 from Acme Logistics", agent: "Finance agent", model: "Gemini 3.8 Pro", kind: "Invoice", risk: super::Risk::High, confidence: 550, age0: 0, why: "Amount and line items match PO-118. The bank details differ from the last six payments to Acme.", logo: Logo::Gemini },
    }
}

pub(crate) fn editable(id: super::Id) -> bool {
    let doc = doc(id);
    !doc.fields.is_empty() || !doc.body.is_empty()
}

pub(crate) fn wait_label(age: u32) -> String {
    let mins = age / 60_000;
    if mins < 1 {
        "now".into()
    } else if mins < 60 {
        format!("{mins}m")
    } else {
        let hours = mins / 60;
        if hours < 24 {
            if mins % 60 == 0 { format!("{hours}h") } else { format!("{hours}h {}m", mins % 60) }
        } else {
            format!("{}d", hours / 24)
        }
    }
}

pub(crate) fn sla(age: u32) -> super::Sla {
    if age >= 1_800_000 {
        super::Sla::Over
    } else if age >= 1_350_000 {
        super::Sla::Near
    } else {
        super::Sla::Ok
    }
}

pub(crate) fn draft_body(step: u8) -> String {
    if step == 0 {
        CLAUSE.to_string()
    } else {
        CLAUSE.replace("12 months", DRAFTS[(step as usize - 1).min(3)])
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Seg {
    T(&'static str),
    F(&'static str, &'static str, &'static str),
}

pub(crate) struct Field {
    pub label: &'static str,
    pub value: &'static [Seg],
}

pub(crate) struct CodeFile {
    pub path: &'static str,
    pub add: u16,
    pub del: u16,
    pub start: u32,
    pub diff: &'static [Seg],
}

pub(crate) struct Step {
    pub title: &'static [Seg],
    pub tool: Option<&'static str>,
    pub logo: Option<Logo>,
}

pub(crate) struct Source {
    pub label: &'static str,
    pub logo: Option<Logo>,
}

pub(crate) struct Doc {
    pub fields: &'static [Field],
    pub body: &'static [Seg],
    pub files: &'static [CodeFile],
    pub steps: &'static [Step],
    pub sources: &'static [Source],
}

pub(crate) struct Note {
    pub index: u8,
    pub note: &'static str,
    pub source: &'static str,
}

const RETRY_DIFF: [Seg; 5] = [
    Seg::T("   const endpoint = await getEndpoint(event.accountId);\n-  "),
    Seg::F("if (!endpoint) return;", "Removed the null check – paused accounts have no endpoint, so this now throws for them.", "accounts.paused · 214 rows"),
    Seg::T("\n+  // endpoint is always set for active accounts\n   const body = JSON.stringify(event.payload);\n-  for (let i = 0; i < 3; i++) {\n+  for (let i = 0; "),
    Seg::F("i < 10", "Retries went from 3 to 10 with backoff – the last wait is over 2 minutes, longer than the worker's 60s timeout.", "queue/worker.ts"),
    Seg::T("; i++) {\n     const res = await post(endpoint.url, body);\n+    await sleep(250 * 2 ** i);"),
];

const RETRY_FILES: [CodeFile; 3] = [
    CodeFile { path: "src/webhooks/deliver.ts", add: 3, del: 2, start: 38, diff: &RETRY_DIFF },
    CodeFile { path: "src/webhooks/deliver.test.ts", add: 14, del: 0, start: 1, diff: &[] },
    CodeFile { path: "src/queue/config.ts", add: 1, del: 1, start: 1, diff: &[] },
];

const RETRY_SOURCES: [Source; 2] = [
    Source { label: "PR #511", logo: Some(Logo::GitHub) },
    Source { label: "CI run 1204", logo: Some(Logo::GitHub) },
];

const CLAUSE_BODY: [Seg; 5] = [
    Seg::T("Each party's total liability under this Agreement is limited to the fees paid in the "),
    Seg::F("12 months", "The playbook says 12 months, but Northwind's last two contracts used 24.", "Playbook · Liability"),
    Seg::T(" before the claim, except for breaches of confidentiality, "),
    Seg::F("gross negligence", "Not one of our standard carve-outs – usually needs a sign-off from Legal.", "Playbook · Carve-outs"),
    Seg::T(" and indemnity obligations."),
];

const CLAUSE_SOURCES: [Source; 3] = [
    Source { label: "Northwind MSA v3", logo: Some(Logo::Doc) },
    Source { label: "Legal playbook", logo: Some(Logo::Doc) },
    Source { label: "Deal · $240k", logo: Some(Logo::Hubspot) },
];

const MIG_DIFF: [Seg; 3] = [
    Seg::T("@@ -0,0 +1,5 @@\n+ALTER TABLE customers ADD COLUMN first_name text;\n+ALTER TABLE customers ADD COLUMN last_name text;\n+UPDATE customers SET first_name = split_part(name, ' ', 1),\n+  last_name = split_part(name, ' ', 2);\n+ALTER TABLE customers "),
    Seg::F("DROP COLUMN name", "Drops the original in the same step – 312 names have three or more parts and would lose them, with no way back.", "SELECT count(*) … 312 rows"),
    Seg::T(";"),
];

const MIG_FILES: [CodeFile; 1] = [
    CodeFile { path: "migrations/0042_split_customer_name.sql", add: 5, del: 0, start: 1, diff: &MIG_DIFF },
];

const MIG_SOURCES: [Source; 1] = [Source { label: "Ticket BILL-88", logo: Some(Logo::Doc) }];

const ROTATE_STEPS: [Step; 5] = [
    Step { title: &[Seg::T("Create a new restricted key")], tool: Some("Stripe"), logo: Some(Logo::Stripe) },
    Step { title: &[Seg::T("Store it in the vault as STRIPE_KEY_NEXT")], tool: Some("Vault"), logo: None },
    Step { title: &[Seg::T("Deploy api and workers with the new key")], tool: Some("GitHub Actions"), logo: Some(Logo::GitHub) },
    Step { title: &[Seg::F("Revoke the old key right away", "Workers still finishing a deploy hold the old key for up to 15 minutes – revoking now fails their charges.", "Deploy logs · last rotation")], tool: Some("Stripe"), logo: Some(Logo::Stripe) },
    Step { title: &[Seg::T("Post a summary in #ops")], tool: Some("Slack"), logo: Some(Logo::Slack) },
];

const ROTATE_SOURCES: [Source; 1] = [Source { label: "Security policy", logo: Some(Logo::Doc) }];

const REFUND_AMOUNT: [Seg; 1] = [Seg::F("$184.00", "The order was $164.00 plus $20.00 express shipping. Shipping is only refunded when we caused the delay.", "Refund policy §4")];
const REFUND_ORDER: [Seg; 1] = [Seg::T("#4821")];
const REFUND_CARD: [Seg; 1] = [Seg::T("Visa •••• 4242")];
const REFUND_FIELDS: [Field; 3] = [
    Field { label: "Amount", value: &REFUND_AMOUNT },
    Field { label: "Order", value: &REFUND_ORDER },
    Field { label: "Card", value: &REFUND_CARD },
];
const REFUND_BODY: [Seg; 1] = [Seg::T("Hi Maya, I'm so sorry your blender arrived cracked. I've refunded the full $184.00 to your Visa – no need to send it back.\n– Ava, Support")];
const REFUND_SOURCES: [Source; 2] = [
    Source { label: "Charge ch_3P8x…", logo: Some(Logo::Stripe) },
    Source { label: "Ticket #10293", logo: None },
];

const TRIAGE_TICKETS: [Seg; 1] = [Seg::T("14")];
const TRIAGE_TAG: [Seg; 1] = [Seg::T("Billing")];
const TRIAGE_FIELDS: [Field; 2] = [
    Field { label: "Tickets", value: &TRIAGE_TICKETS },
    Field { label: "Tag", value: &TRIAGE_TAG },
];

const BUMP_DIFF: [Seg; 1] = [Seg::T("@@ -24,4 +24,4 @@\n  \"dependencies\": {\n-    \"@stripe/stripe-js\": \"4.1.0\",\n+    \"@stripe/stripe-js\": \"4.2.1\",\n    \"react\": \"19.1.0\",")];
const BUMP_FILES: [CodeFile; 1] = [CodeFile { path: "package.json", add: 1, del: 1, start: 24, diff: &BUMP_DIFF }];
const BUMP_SOURCES: [Source; 1] = [Source { label: "PR #509", logo: Some(Logo::GitHub) }];

const NOTES_BODY: [Seg; 1] = [Seg::T("v4.12 is live – per-seat coupons, a faster pricing page and 9 fixes. Full notes in the changelog.")];
const NOTES_SOURCES: [Source; 1] = [Source { label: "#announcements", logo: Some(Logo::Slack) }];

const INVOICE_AMOUNT: [Seg; 1] = [Seg::T("$12,480.00")];
const INVOICE_DUE: [Seg; 1] = [Seg::T("Oct 24")];
const INVOICE_IBAN: [Seg; 1] = [Seg::F("DE89 •••• 3000", "New IBAN – changed by email two days ago. Confirm it by phone before paying.", "Email from billing@acme-logistics.co")];
const INVOICE_FIELDS: [Field; 3] = [
    Field { label: "Amount", value: &INVOICE_AMOUNT },
    Field { label: "Due", value: &INVOICE_DUE },
    Field { label: "IBAN", value: &INVOICE_IBAN },
];
const INVOICE_SOURCES: [Source; 3] = [
    Source { label: "INV-2207.pdf", logo: None },
    Source { label: "PO-118", logo: None },
    Source { label: "Vendor email", logo: None },
];

pub(crate) fn doc(id: super::Id) -> Doc {
    match id {
        super::Id::Retry => Doc { fields: &[], body: &[], files: &RETRY_FILES, steps: &[], sources: &RETRY_SOURCES },
        super::Id::Clause => Doc { fields: &[], body: &CLAUSE_BODY, files: &[], steps: &[], sources: &CLAUSE_SOURCES },
        super::Id::Migration => Doc { fields: &[], body: &[], files: &MIG_FILES, steps: &[], sources: &MIG_SOURCES },
        super::Id::Rotate => Doc { fields: &[], body: &[], files: &[], steps: &ROTATE_STEPS, sources: &ROTATE_SOURCES },
        super::Id::Refund => Doc { fields: &REFUND_FIELDS, body: &REFUND_BODY, files: &[], steps: &[], sources: &REFUND_SOURCES },
        super::Id::Triage => Doc { fields: &TRIAGE_FIELDS, body: &[], files: &[], steps: &[], sources: &[] },
        super::Id::Bump => Doc { fields: &[], body: &[], files: &BUMP_FILES, steps: &[], sources: &BUMP_SOURCES },
        super::Id::Notes => Doc { fields: &[], body: &NOTES_BODY, files: &[], steps: &[], sources: &NOTES_SOURCES },
        super::Id::Invoice => Doc { fields: &INVOICE_FIELDS, body: &[], files: &[], steps: &[], sources: &INVOICE_SOURCES },
    }
}

pub(crate) fn notes(id: super::Id) -> Vec<Note> {
    let mut out = Vec::new();
    let mut index = 0u8;
    let item = doc(id);
    for field in item.fields {
        push_notes(field.value, &mut index, &mut out);
    }
    push_notes(item.body, &mut index, &mut out);
    for file in item.files {
        push_notes(file.diff, &mut index, &mut out);
    }
    for step in item.steps {
        push_notes(step.title, &mut index, &mut out);
    }
    out
}

fn push_notes(segs: &[Seg], index: &mut u8, out: &mut Vec<Note>) {
    for seg in segs {
        if let Seg::F(_, note, source) = seg {
            out.push(Note { index: *index, note, source });
            *index += 1;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiffKind {
    Add,
    Del,
    Ctx,
    Hunk,
}

pub(crate) struct Part {
    pub text: String,
    pub flag: Option<u8>,
}

pub(crate) struct DiffLine {
    pub kind: DiffKind,
    pub num: u32,
    pub parts: Vec<Part>,
}

pub(crate) fn diff_lines(segs: &[Seg], start: u32, flag: &mut u8) -> Vec<DiffLine> {
    let mut rows: Vec<Vec<Part>> = vec![Vec::new()];
    for seg in segs {
        match *seg {
            Seg::T(text) => {
                for (index, bit) in text.split('\n').enumerate() {
                    if index > 0 {
                        rows.push(Vec::new());
                    }
                    if !bit.is_empty() {
                        rows.last_mut().unwrap().push(Part { text: bit.to_string(), flag: None });
                    }
                }
            }
            Seg::F(text, _, _) => {
                let at = *flag;
                *flag += 1;
                rows.last_mut().unwrap().push(Part { text: text.to_string(), flag: Some(at) });
            }
        }
    }
    let mut old_n = start;
    let mut new_n = start;
    let mut lines = Vec::new();
    for row in rows {
        if row.is_empty() {
            continue;
        }
        let head = if row[0].flag.is_none() { row[0].text.as_str() } else { "" };
        if head.starts_with("@@") {
            if let Some((old, new)) = hunk_nums(head) {
                old_n = old;
                new_n = new;
            }
            lines.push(DiffLine { kind: DiffKind::Hunk, num: 0, parts: row });
            continue;
        }
        let kind = if head.starts_with('+') {
            DiffKind::Add
        } else if head.starts_with('-') {
            DiffKind::Del
        } else {
            DiffKind::Ctx
        };
        let mut parts = row;
        if parts[0].flag.is_none() && !parts[0].text.is_empty() {
            parts[0].text = parts[0].text[1..].to_string();
        }
        let num = match kind {
            DiffKind::Add => {
                let num = new_n;
                new_n += 1;
                num
            }
            DiffKind::Del => {
                let num = old_n;
                old_n += 1;
                num
            }
            DiffKind::Ctx => {
                let num = new_n;
                old_n += 1;
                new_n += 1;
                num
            }
            DiffKind::Hunk => 0,
        };
        lines.push(DiffLine { kind, num, parts });
    }
    lines
}

fn hunk_nums(line: &str) -> Option<(u32, u32)> {
    let rest = line.split("@@").nth(1)?;
    let mut old = None;
    let mut new = None;
    for bit in rest.split_whitespace() {
        if let Some(num) = bit.strip_prefix('-') {
            old = num.split(',').next().and_then(|n| n.parse().ok());
        } else if let Some(num) = bit.strip_prefix('+') {
            new = num.split(',').next().and_then(|n| n.parse().ok());
        }
    }
    Some((old?, new?))
}
