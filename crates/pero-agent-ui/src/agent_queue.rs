//! Agent Queue — jobs drop into a pool, glide onto workers, and drain into Done or Failed.
//!
//! The clock matches the affectUI preview: 50ms steps, a 106s warm start, then the same
//! script (a batch, a VIP, a 9s token limit, a retry, a refund that fails). Gallery ticks
//! call `tick`. Pause keeps that clock and only stops new assignments. Pinning a job,
//! changing the worker count, promoting, or cancelling sets `auto` false and the script stops.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent_queue_draw::*;
use super::gallery::Gallery;
use crate::look::Look;

const CYCLE: f32 = 34_000.;
const WINDOW: f32 = 96_000.;
const PREROLL: i32 = 2_120;
const COOL: f32 = 300.;
const ERR_504: &str = "Attempt 1: 504 Gateway Timeout from acme.com";
const ERR_CARD: &str = "The card issuer declined the refund – payments are never retried";
const CREW: [(&str, Mark); 6] = [
    ("Sonnet 5.5", Mark::Claude),
    ("GPT-6 Sol", Mark::OpenAi),
    ("Gemini 3.8 Flash", Mark::Gemini),
    ("Haiku 5", Mark::Claude),
    ("GPT-6 mini", Mark::OpenAi),
    ("Gemini 3.8 Pro", Mark::Gemini),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Queued,
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pri {
    High,
    Normal,
    #[allow(dead_code)]
    Low,
}

struct Job {
    id: u32,
    name: String,
    kind: Kind,
    detail: &'static str,
    mark: Mark,
    status: Status,
    priority: Pri,
    enqueued: f32,
    started: Option<f32>,
    ended: Option<f32>,
    worker: Option<u8>,
    slot: Option<u8>,
    estimate: f32,
    prog: f32,
    attempt: u8,
    max_attempts: u8,
    error: &'static str,
    flaky: bool,
    fails: bool,
    fresh: bool,
    born: f32,
}

#[derive(Clone, Copy)]
struct Tpl {
    name: fn(u32) -> String,
    kind: Kind,
    detail: &'static str,
    mark: Option<Mark>,
    min: f32,
    max: f32,
}

fn ticket(n: u32) -> String {
    format!("Summarize ticket #{}", 4821 + n)
}
fn draft(n: u32) -> String {
    const NAMES: [&str; 5] = ["Acme", "Globex", "Initech", "Umbrella", "Hooli"];
    format!("Draft reply – {}", NAMES[(n as usize) % 5])
}
fn classify(_: u32) -> String {
    "Classify 12 support emails".into()
}
fn translate(_: u32) -> String {
    "Translate release notes".into()
}
fn pr_desc(n: u32) -> String {
    format!("Write PR description #{}", 470 + n % 30)
}
fn invoice(n: u32) -> String {
    format!("Extract invoice fields #{}", 2190 + n % 40)
}
fn lead(n: u32) -> String {
    const NAMES: [&str; 4] = ["Northwind", "Contoso", "Fabrikam", "Tailspin"];
    format!("Score lead – {}", NAMES[(n as usize) % 4])
}
fn scrape(_: u32) -> String {
    "Scrape pricing page".into()
}
fn embed(_: u32) -> String {
    "Embed 240 docs".into()
}
fn deals(_: u32) -> String {
    "Sync HubSpot deals".into()
}
fn digest(_: u32) -> String {
    "Post digest to #support".into()
}
fn open_pr(n: u32) -> String {
    format!("Open PR #{}", 482 + n % 20)
}
fn roadmap(_: u32) -> String {
    "Update roadmap page".into()
}
fn search_docs(_: u32) -> String {
    "Search docs: refunds".into()
}
fn evals(_: u32) -> String {
    "Run eval suite".into()
}
fn research(_: u32) -> String {
    "Research competitor pricing".into()
}
fn triage(_: u32) -> String {
    "Triage new GitHub issues".into()
}
fn refund_name(_: u32) -> String {
    "Refund order #1193".into()
}

const LLM: [Tpl; 7] = [
    Tpl {
        name: ticket,
        kind: Kind::Llm,
        detail: "Zendesk",
        mark: None,
        min: 1.6,
        max: 3.,
    },
    Tpl {
        name: draft,
        kind: Kind::Llm,
        detail: "Support inbox",
        mark: None,
        min: 1.8,
        max: 3.2,
    },
    Tpl {
        name: classify,
        kind: Kind::Llm,
        detail: "Gmail",
        mark: None,
        min: 1.6,
        max: 2.6,
    },
    Tpl {
        name: translate,
        kind: Kind::Llm,
        detail: "DE, FR, JA",
        mark: None,
        min: 2.,
        max: 3.2,
    },
    Tpl {
        name: pr_desc,
        kind: Kind::Llm,
        detail: "GitHub",
        mark: None,
        min: 1.6,
        max: 2.6,
    },
    Tpl {
        name: invoice,
        kind: Kind::Llm,
        detail: "PDF",
        mark: None,
        min: 1.6,
        max: 2.8,
    },
    Tpl {
        name: lead,
        kind: Kind::Llm,
        detail: "HubSpot",
        mark: None,
        min: 1.6,
        max: 2.4,
    },
];
const TOOL: [Tpl; 7] = [
    Tpl {
        name: scrape,
        kind: Kind::Tool,
        detail: "acme.com/pricing",
        mark: Some(Mark::Globe),
        min: 0.8,
        max: 1.6,
    },
    Tpl {
        name: embed,
        kind: Kind::Tool,
        detail: "pgvector",
        mark: Some(Mark::Db),
        min: 1.2,
        max: 1.6,
    },
    Tpl {
        name: deals,
        kind: Kind::Tool,
        detail: "HubSpot",
        mark: Some(Mark::Hub),
        min: 0.7,
        max: 1.4,
    },
    Tpl {
        name: digest,
        kind: Kind::Tool,
        detail: "Slack",
        mark: Some(Mark::Slack),
        min: 0.7,
        max: 1.1,
    },
    Tpl {
        name: open_pr,
        kind: Kind::Tool,
        detail: "GitHub",
        mark: Some(Mark::Git),
        min: 0.8,
        max: 1.4,
    },
    Tpl {
        name: roadmap,
        kind: Kind::Tool,
        detail: "Notion",
        mark: Some(Mark::Notion),
        min: 0.7,
        max: 1.2,
    },
    Tpl {
        name: search_docs,
        kind: Kind::Tool,
        detail: "Docs",
        mark: Some(Mark::Search),
        min: 0.7,
        max: 1.1,
    },
];
const AGENT: [Tpl; 3] = [
    Tpl {
        name: evals,
        kind: Kind::Agent,
        detail: "214 cases",
        mark: None,
        min: 3.2,
        max: 4.6,
    },
    Tpl {
        name: research,
        kind: Kind::Agent,
        detail: "Researcher",
        mark: None,
        min: 3.4,
        max: 4.8,
    },
    Tpl {
        name: triage,
        kind: Kind::Agent,
        detail: "Triage agent",
        mark: Some(Mark::Git),
        min: 3.2,
        max: 4.4,
    },
];
const REFUND: Tpl = Tpl {
    name: refund_name,
    kind: Kind::Tool,
    detail: "Stripe",
    mark: Some(Mark::Card),
    min: 1.,
    max: 1.3,
};

struct Limit {
    from: f32,
    until: f32,
}

#[derive(Clone, Copy)]
struct Glide {
    from: Spot,
    to: Spot,
    n: u32,
    at: f32,
}

#[derive(Clone, Copy)]
struct At {
    id: u32,
    spot: Spot,
    index: Option<u16>,
    full: bool,
    flash: bool,
}

struct Board {
    at: Vec<At>,
    queued: usize,
    running: usize,
    more: usize,
}

pub(super) struct AgentQueueState {
    pub(super) auto: bool,
    fx: f32,
    t: f32,
    paused: bool,
    workers: u8,
    jobs: Vec<Job>,
    limits: Vec<Limit>,
    free: [f32; 6],
    next: f32,
    seq: u32,
    rng: u32,
    fired: [i32; 6],
    done: u32,
    failed: u32,
    live: bool,
    open: Option<u32>,
    hover: Option<u32>,
    glides: HashMap<u32, Glide>,
    flash: HashMap<u32, f32>,
    gone: HashMap<u32, f32>,
    wait_n: f32,
    run_n: f32,
    rate_n: f32,
    p95_n: f32,
    done_n: f32,
    fail_n: f32,
    ymax_n: f32,
    well: f32,
}

impl AgentQueueState {
    pub(super) fn new() -> Self {
        let mut state = Self {
            auto: true,
            fx: 0.,
            t: 0.,
            paused: false,
            workers: 4,
            jobs: Vec::new(),
            limits: Vec::new(),
            free: [0.; 6],
            next: 400.,
            seq: 0,
            rng: 7,
            fired: [-1; 6],
            done: 0,
            failed: 0,
            live: false,
            open: None,
            hover: None,
            glides: HashMap::new(),
            flash: HashMap::new(),
            gone: HashMap::new(),
            wait_n: 0.,
            run_n: 0.,
            rate_n: 0.,
            p95_n: 0.,
            done_n: 0.,
            fail_n: 0.,
            ymax_n: 4.,
            well: 0.,
        };
        for _ in 0..PREROLL {
            state.step(50.);
        }
        state.live = true;
        let (wait, run, rate, p95) = state.meter();
        state.wait_n = wait;
        state.run_n = run;
        state.rate_n = rate;
        state.p95_n = p95;
        state.done_n = state.done as f32;
        state.fail_n = state.failed as f32;
        state.ymax_n = state.ymax();
        state.well = if wait <= 3. { 0. } else { 1. };
        state.sync();
        state
    }

    pub(super) fn tick(&mut self) {
        self.fx += 50.;
        if self.auto {
            self.step(50.);
        }
        self.expire();
        self.ease_nums();
        self.sync();
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.events();
        let phase = self.t % CYCLE;
        let pace = if phase < 16_000. { 1.25 } else { 0.62 };
        while self.t >= self.next {
            let tpl = self.pick();
            self.push(tpl, None, None, Pri::Normal, false, false, None);
            self.next += (0.3 + self.unit() * 1.4) * 1000. / pace;
        }
        if self.limit().is_none() {
            self.advance(dt);
            if !self.paused {
                self.assign();
            }
        }
        self.prune();
    }

    fn events(&mut self) {
        let phase = self.t % CYCLE;
        let cycle = (self.t / CYCLE).floor() as i32;
        if phase >= 1_000. && self.fired[0] != cycle {
            self.fired[0] = cycle;
            for n in 1..=5 {
                self.push(
                    TOOL[1],
                    Some(format!("Embed 240 docs · {n}/5")),
                    None,
                    Pri::Normal,
                    false,
                    false,
                    None,
                );
            }
        }
        if phase >= 3_500. && self.fired[1] != cycle {
            self.fired[1] = cycle;
            self.push(
                LLM[1],
                Some("Draft reply – Acme VIP".into()),
                Some("Enterprise SLA"),
                Pri::High,
                false,
                false,
                None,
            );
        }
        if phase >= 7_000. && self.fired[2] != cycle {
            self.fired[2] = cycle;
            self.limits.push(Limit {
                from: self.t,
                until: self.t + 9_000.,
            });
        }
        if phase >= 10_500. && self.fired[3] != cycle {
            self.fired[3] = cycle;
            for n in 1..=6 {
                self.push(
                    LLM[2],
                    Some(format!("Classify support emails · {n}/6")),
                    None,
                    Pri::Normal,
                    false,
                    false,
                    None,
                );
            }
        }
        if phase >= 19_000. && self.fired[4] != cycle {
            self.fired[4] = cycle;
            self.push(TOOL[0], None, None, Pri::Normal, true, false, None);
        }
        if phase >= 25_000. && self.fired[5] != cycle {
            self.fired[5] = cycle;
            self.push(REFUND, None, None, Pri::Normal, false, true, Some(1));
        }
    }

    fn pick(&mut self) -> Tpl {
        let u = self.unit();
        let pool: &[Tpl] = if u < 0.45 {
            &LLM
        } else if u < 0.86 {
            &TOOL
        } else {
            &AGENT
        };
        let i = ((self.unit() * pool.len() as f32).floor() as usize).min(pool.len() - 1);
        pool[i]
    }

    fn push(
        &mut self,
        tpl: Tpl,
        name: Option<String>,
        detail: Option<&'static str>,
        priority: Pri,
        flaky: bool,
        fails: bool,
        max_attempts: Option<u8>,
    ) {
        self.seq += 1;
        let id = self.seq;
        let estimate = (tpl.min + self.unit() * (tpl.max - tpl.min)) * 1000.;
        self.jobs.push(Job {
            id,
            name: name.unwrap_or_else(|| (tpl.name)(id)),
            kind: tpl.kind,
            detail: detail.unwrap_or(tpl.detail),
            mark: tpl.mark.unwrap_or_else(|| kind_mark(tpl.kind)),
            status: Status::Queued,
            priority,
            enqueued: self.t,
            started: None,
            ended: None,
            worker: None,
            slot: None,
            estimate,
            prog: 0.,
            attempt: 1,
            max_attempts: max_attempts.unwrap_or(3),
            error: "",
            flaky,
            fails,
            fresh: self.live,
            born: self.fx,
        });
    }

    fn advance(&mut self, dt: f32) {
        let mut done = Vec::new();
        for job in &mut self.jobs {
            if job.status != Status::Running {
                continue;
            }
            job.prog = (job.prog + dt / job.estimate.max(1.)).min(1.);
            if job.prog >= 1. {
                done.push(job.id);
            }
        }
        for id in done {
            self.complete(id);
        }
    }

    fn complete(&mut self, id: u32) {
        let Some(pos) = self.jobs.iter().position(|job| job.id == id) else {
            return;
        };
        let worker = self.jobs[pos].worker;
        let flaky = self.jobs[pos].flaky && self.jobs[pos].attempt == 1;
        let fails = self.jobs[pos].fails;
        let now = self.t;
        {
            let job = &mut self.jobs[pos];
            if flaky {
                job.status = Status::Queued;
                job.attempt = 2;
                job.enqueued = now;
                job.started = None;
                job.worker = None;
                job.prog = 0.;
                job.error = ERR_504;
            } else if fails {
                job.status = Status::Failed;
                job.ended = Some(now);
                job.error = ERR_CARD;
            } else {
                job.status = Status::Done;
                job.ended = Some(now);
                job.error = "";
            }
        }
        if let Some(w) = worker {
            self.free[w as usize] = if flaky || fails { now + 400. } else { now };
        }
        if flaky {
            self.mark_flash(id);
        } else if fails {
            self.failed += 1;
            self.mark_gone(id);
        } else {
            self.done += 1;
            self.mark_gone(id);
        }
    }

    fn assign(&mut self) {
        let mut order: Vec<usize> = (0..self.jobs.len())
            .filter(|&i| self.jobs[i].status == Status::Queued)
            .collect();
        order.sort_by(|&a, &b| {
            pri_key(self.jobs[a].priority)
                .cmp(&pri_key(self.jobs[b].priority))
                .then(self.jobs[a].enqueued.total_cmp(&self.jobs[b].enqueued))
                .then(self.jobs[a].id.cmp(&self.jobs[b].id))
        });
        let mut next = 0;
        for w in 0..self.workers {
            let busy = self
                .jobs
                .iter()
                .any(|job| job.status == Status::Running && job.worker == Some(w));
            if busy || self.t - self.free[w as usize] < COOL || next >= order.len() {
                continue;
            }
            let idx = order[next];
            next += 1;
            let job = &mut self.jobs[idx];
            job.status = Status::Running;
            job.worker = Some(w);
            job.slot = Some(w);
            job.started = Some(self.t);
            job.prog = 0.;
        }
    }

    fn prune(&mut self) {
        let keep = self.t - WINDOW - 4_000.;
        if self.jobs.len() > 40 && self.seq % 8 == 0 {
            self.jobs
                .retain(|job| job.ended.is_none_or(|ended| ended > keep));
        }
        self.limits.retain(|limit| limit.until > keep);
    }

    fn unit(&mut self) -> f32 {
        let e = (self.rng as i32).wrapping_add(1_831_565_813);
        self.rng = e as u32;
        let mut t = (e ^ ((e as u32) >> 15) as i32).wrapping_mul(1 | e);
        let mixed = (t ^ ((t as u32) >> 7) as i32).wrapping_mul(61 | t);
        t = t.wrapping_add(mixed) ^ t;
        ((t ^ ((t as u32) >> 14) as i32) as u32) as f32 / 4_294_967_296.
    }

    fn mark_flash(&mut self, id: u32) {
        if self.live {
            self.flash.insert(id, self.fx);
        }
    }
    fn mark_gone(&mut self, id: u32) {
        if self.live {
            self.gone.insert(id, self.fx);
        }
    }

    fn expire(&mut self) {
        let fx = self.fx;
        self.flash.retain(|_, at| fx - *at <= 1_500.);
        self.gone.retain(|_, at| fx - *at <= 1_100.);
    }

    fn limit(&self) -> Option<&Limit> {
        self.limits
            .iter()
            .find(|limit| limit.from <= self.t && self.t < limit.until)
    }

    fn meter(&self) -> (f32, f32, f32, f32) {
        let now = self.t;
        let n = self.workers;
        let wait = self
            .jobs
            .iter()
            .filter(|job| job.status == Status::Queued)
            .count() as f32;
        let run = self
            .jobs
            .iter()
            .filter(|job| job.status == Status::Running && job.worker.is_some_and(|w| w < n))
            .count() as f32;
        let rate = self
            .jobs
            .iter()
            .filter(|job| {
                job.status == Status::Done
                    && job
                        .ended
                        .is_some_and(|ended| ended > now - 60_000. && ended <= now)
            })
            .count() as f32;
        let mut waits = Vec::new();
        for job in &self.jobs {
            if job.status == Status::Queued {
                waits.push(now - job.enqueued);
            } else if let Some(started) = job.started {
                if started > now - 60_000. {
                    waits.push(started - job.enqueued);
                }
            }
        }
        (wait, run, rate, percentile(&mut waits))
    }

    fn series(&self) -> Vec<(f32, f32)> {
        let now = self.t;
        let start = now - WINDOW;
        let step = WINDOW / 96.;
        let mut ins = Vec::with_capacity(self.jobs.len());
        let mut outs = Vec::with_capacity(self.jobs.len());
        for job in &self.jobs {
            ins.push(job.enqueued);
            let left = if job.status == Status::Queued {
                f32::INFINITY
            } else {
                job.started
                    .or(job.ended)
                    .unwrap_or(f32::INFINITY)
                    .max(job.enqueued)
            };
            outs.push(left);
        }
        ins.sort_by(|a, b| a.total_cmp(b));
        outs.sort_by(|a, b| a.total_cmp(b));
        let depth =
            |x: f32| (ins.partition_point(|t| *t <= x) - outs.partition_point(|t| *t <= x)) as f32;
        let mut pts = vec![(start, depth(start))];
        let mut x = (start / step).ceil() * step;
        while x < now - step * 0.25 {
            pts.push((x, depth(x)));
            x += step;
        }
        pts.push((
            now,
            self.jobs
                .iter()
                .filter(|job| job.status == Status::Queued)
                .count() as f32,
        ));
        pts
    }

    fn ymax(&self) -> f32 {
        let peak = self.series().iter().fold(0_f32, |m, p| m.max(p.1));
        let need = (peak * 1.15).max(14.4).max(4.);
        const NICE: [f32; 25] = [
            4., 6., 8., 10., 12., 16., 20., 24., 30., 40., 50., 60., 80., 100., 120., 160., 200.,
            300., 400., 500., 600., 800., 1_000., 1_500., 2_000.,
        ];
        NICE.into_iter()
            .find(|n| *n >= need)
            .unwrap_or_else(|| (need / 500.).ceil() * 500.)
    }

    fn ease_nums(&mut self) {
        let (wait, run, rate, p95) = self.meter();
        let snap = |target: f32| 0.001 * target.abs().max(1.) + 0.004;
        glide_num(&mut self.wait_n, wait, 110., snap(wait));
        glide_num(&mut self.run_n, run, 110., snap(run));
        glide_num(&mut self.rate_n, rate, 110., snap(rate));
        glide_num(&mut self.p95_n, p95, 110., snap(p95));
        glide_num(
            &mut self.done_n,
            self.done as f32,
            110.,
            snap(self.done as f32),
        );
        glide_num(
            &mut self.fail_n,
            self.failed as f32,
            110.,
            snap(self.failed as f32),
        );
        let ymax = self.ymax();
        glide_num(&mut self.ymax_n, ymax, 160., 0.01);
        glide_num(&mut self.well, if wait <= 3. { 0. } else { 1. }, 140., 0.02);
    }

    fn board(&self) -> Board {
        let (cols, rows) = pool(self.workers as usize);
        let cap = cols * rows;
        let mut queued: Vec<usize> = (0..self.jobs.len())
            .filter(|&i| self.jobs[i].status == Status::Queued)
            .collect();
        queued.sort_by(|&a, &b| {
            visual_key(&self.jobs[a], self.fx)
                .cmp(&visual_key(&self.jobs[b], self.fx))
                .then(self.jobs[a].enqueued.total_cmp(&self.jobs[b].enqueued))
                .then(self.jobs[a].id.cmp(&self.jobs[b].id))
        });
        let queued_len = queued.len();
        let overflow = queued_len > 3 + cap;
        let squares = if overflow { cap.saturating_sub(3) } else { cap };
        let more = queued_len.saturating_sub(3 + squares);
        let mut at = Vec::new();
        let mut rank = 0u16;
        for idx in queued {
            let job = &self.jobs[idx];
            let flash = self.flash.contains_key(&job.id);
            if let Some(w) = self.hold(job, self.flash.get(&job.id).copied(), 520.) {
                at.push(At {
                    id: job.id,
                    spot: Spot::Bar(w),
                    index: None,
                    full: true,
                    flash: true,
                });
                continue;
            }
            let r = rank;
            rank += 1;
            if (r as usize) < 3 {
                at.push(At {
                    id: job.id,
                    spot: Spot::Chip(r as u8),
                    index: Some(r),
                    full: false,
                    flash,
                });
            } else if (r as usize) < 3 + squares {
                at.push(At {
                    id: job.id,
                    spot: Spot::Square((r - 3) as u16),
                    index: Some(r),
                    full: false,
                    flash,
                });
            }
        }
        for job in &self.jobs {
            if job.status == Status::Running {
                if let Some(w) = job.worker {
                    if w < self.workers {
                        at.push(At {
                            id: job.id,
                            spot: Spot::Bar(w),
                            index: None,
                            full: false,
                            flash: false,
                        });
                    }
                }
            } else if matches!(job.status, Status::Done | Status::Failed) {
                let Some(at_fx) = self.gone.get(&job.id).copied() else {
                    continue;
                };
                let hold = if job.status == Status::Done {
                    200.
                } else {
                    520.
                };
                if let Some(w) = self.hold(job, Some(at_fx), hold) {
                    at.push(At {
                        id: job.id,
                        spot: Spot::Bar(w),
                        index: None,
                        full: true,
                        flash: false,
                    });
                } else {
                    let kind = if job.status == Status::Done { 0 } else { 1 };
                    at.push(At {
                        id: job.id,
                        spot: Spot::Gone(kind),
                        index: None,
                        full: false,
                        flash: false,
                    });
                }
            }
        }
        let running = self
            .jobs
            .iter()
            .filter(|job| {
                job.status == Status::Running && job.worker.is_some_and(|w| w < self.workers)
            })
            .count();
        Board {
            at,
            queued: queued_len,
            running,
            more,
        }
    }

    fn hold(&self, job: &Job, at: Option<f32>, limit: f32) -> Option<u8> {
        let at = at?;
        if self.fx - at >= limit {
            return None;
        }
        let w = job.slot?;
        (w < self.workers).then_some(w)
    }

    fn sync(&mut self) {
        let board = self.board();
        let mut keep = HashSet::new();
        for item in &board.at {
            keep.insert(item.id);
            let spot = item.spot;
            if let Some(glide) = self.glides.get_mut(&item.id) {
                if glide.to != spot {
                    glide.from = glide.to;
                    glide.to = spot;
                    glide.n = glide.n.wrapping_add(1);
                    glide.at = self.fx;
                }
            } else {
                self.glides.insert(
                    item.id,
                    Glide {
                        from: spot,
                        to: spot,
                        n: 0,
                        at: self.fx,
                    },
                );
            }
        }
        self.glides.retain(|id, _| keep.contains(id));
        let visible = |id: u32| {
            board
                .at
                .iter()
                .any(|item| item.id == id && !matches!(item.spot, Spot::Gone(_)))
        };
        if self.open.is_some_and(|id| !visible(id)) {
            self.open = None;
        }
        if self.hover.is_some_and(|id| !visible(id)) {
            self.hover = None;
        }
    }

    fn shown(&self, id: u32) -> bool {
        self.board()
            .at
            .iter()
            .any(|item| item.id == id && !matches!(item.spot, Spot::Gone(_)))
    }

    fn toggle(&mut self, id: u32) {
        if !self.shown(id) {
            return;
        }
        self.auto = false;
        self.open = if self.open == Some(id) {
            None
        } else {
            Some(id)
        };
    }

    fn point(&mut self, id: u32, on: bool) {
        if on {
            if self.shown(id) {
                self.hover = Some(id);
            }
        } else if self.hover == Some(id) {
            self.hover = None;
        }
    }

    fn close(&mut self) {
        self.auto = false;
        self.open = None;
    }

    fn nudge(&mut self, delta: i8) {
        self.auto = false;
        let next = (self.workers as i8 + delta).clamp(1, 6) as u8;
        if next < self.workers {
            let drop = self.workers - 1;
            let mut flashed = Vec::new();
            for job in &mut self.jobs {
                if job.status == Status::Running && job.worker == Some(drop) {
                    job.status = Status::Queued;
                    job.worker = None;
                    job.started = None;
                    job.prog = 0.;
                    flashed.push(job.id);
                }
            }
            for id in flashed {
                self.mark_flash(id);
            }
        }
        self.workers = next;
        self.sync();
    }

    fn promote(&mut self, id: u32) {
        self.auto = false;
        if let Some(job) = self
            .jobs
            .iter_mut()
            .find(|job| job.id == id && job.status == Status::Queued)
        {
            job.priority = Pri::High;
        }
        self.sync();
    }

    fn cancel(&mut self, id: u32) {
        self.auto = false;
        let worker = self
            .jobs
            .iter()
            .find(|job| job.id == id)
            .and_then(|job| job.worker);
        if let Some(w) = worker {
            self.free[w as usize] = self.t;
        }
        self.jobs.retain(|job| job.id != id);
        self.flash.remove(&id);
        self.gone.remove(&id);
        if self.open == Some(id) {
            self.open = None;
        }
        if self.hover == Some(id) {
            self.hover = None;
        }
        self.sync();
    }
}

fn pri_key(priority: Pri) -> u8 {
    match priority {
        Pri::High => 0,
        Pri::Normal => 1,
        Pri::Low => 2,
    }
}

fn visual_key(job: &Job, fx: f32) -> u8 {
    let key = pri_key(job.priority);
    if key == 0 && job.fresh && fx - job.born < 520. {
        1
    } else {
        key
    }
}

fn pool(workers: usize) -> (usize, usize) {
    let n = workers.max(1);
    let stack = n as f32 * 40. + (n - 1) as f32 * 6.;
    let rows = ((stack.max(178.) - 114.) / 16.).floor().max(1.) as usize;
    (12, rows)
}

fn percentile(values: &mut [f32]) -> f32 {
    if values.is_empty() {
        return 0.;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    values[((0.95 * values.len() as f32).floor() as usize).min(values.len() - 1)]
}

fn glide_num(shown: &mut f32, target: f32, tau: f32, snap: f32) {
    let d = target - *shown;
    if d.abs() < snap {
        *shown = target;
    } else {
        *shown += d * (1. - (-50. / tau).exp());
    }
}

fn glide_t(glide: &Glide, fx: f32, clean: bool) -> f32 {
    if glide.n == 0 {
        return 1.;
    }
    let dur = if matches!(glide.to, Spot::Gone(_)) {
        480.
    } else {
        560.
    };
    ease(clean, ((fx - glide.at) / dur).clamp(0., 1.))
}

pub(super) fn agent_queue_view(
    state: &AgentQueueState,
    look: Look,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let skin = skin(look == Look::Clean);
    let card_w = if skin.clean { 820. } else { 812. };
    let geom = geom(card_w, state.workers as usize);
    let board = state.board();
    let limited = state.limit().is_some();
    let mut root = div()
        .id("agent-queue")
        .w(px(820.))
        .font_family("Inter")
        .line_height(px(20.))
        .text_color(skin.text);
    root = if skin.clean {
        root.text_size(px(13.))
            .rounded(px(12.))
            .bg(skin.card)
            .shadow(skin.shadow.clone())
    } else {
        root.text_size(px(14.))
            .rounded(px(20.))
            .bg(skin.tray)
            .p(px(4.))
    };
    let card = queue_card(state, &board, &geom, &skin, card_w, limited, cx);
    root.child(header(state, &skin, card_w, limited, cx))
        .child(card)
        .into_any_element()
}

fn header(
    state: &AgentQueueState,
    skin: &Skin,
    width: f32,
    limited: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut head = div().w(px(width)).flex().items_center().gap(px(8.));
    head = if skin.clean {
        head.h(px(52.))
            .pl(px(16.))
            .pr(px(12.))
            .border_b(px(0.5))
            .border_color(skin.line)
    } else {
        head.h(px(44.)).pl(px(12.)).pr(px(4.))
    };
    head.child(icon(Mark::Queue, skin.accent, 16.))
        .child(
            div()
                .flex_shrink_0()
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(skin.strong)
                .child("Queue"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .text_color(skin.muted)
                .child("agent-jobs"),
        )
        .child(status_pill(state, skin, limited))
        .child(tools(state, skin, cx))
        .into_any_element()
}

fn status_pill(state: &AgentQueueState, skin: &Skin, limited: bool) -> AnyElement {
    let (text, fg, bg, live) = if let Some(limit) = state.limit() {
        let secs = ((limit.until - state.t) / 1000.).ceil().max(0.) as i32;
        let remain = if secs < 100 {
            format!("{secs}s")
        } else {
            dur(secs as f32 * 1000.)
        };
        (
            format!("Rate limited · {remain}"),
            skin.warn_fg,
            skin.warn_bg,
            true,
        )
    } else if state.paused {
        (
            "Paused".into(),
            skin.text,
            if skin.clean { skin.fill } else { skin.card },
            false,
        )
    } else if state
        .jobs
        .iter()
        .any(|job| matches!(job.status, Status::Queued | Status::Running))
    {
        (
            "Live".into(),
            skin.brand_fg,
            if skin.clean { skin.brand_bg } else { skin.card },
            true,
        )
    } else {
        (
            "Idle".into(),
            skin.text,
            if skin.clean { skin.fill } else { skin.card },
            false,
        )
    };
    let mut pill = div()
        .h(px(if skin.clean { 20. } else { 22. }))
        .px(px(if skin.clean { 7. } else { 9. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(if skin.clean { 5. } else { 6. }))
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .bg(bg)
        .whitespace_nowrap();
    pill = if skin.clean {
        pill.rounded(px(5.))
    } else {
        pill.rounded_full()
    };
    if !skin.clean && !limited {
        pill = pill.shadow(skin.shadow.clone());
    }
    if limited && !skin.clean {
        pill = pill.shadow(vec![inset_line(skin.warn_edge, 1.)]);
    }
    if live {
        pill = pill.child(pulse(fg));
    }
    pill.child(text).into_any_element()
}

fn pulse(color: Hsla) -> AnyElement {
    div()
        .size(px(6.))
        .rounded_full()
        .bg(color)
        .with_animation(
            "agq-pulse",
            Animation::new(Duration::from_millis(1400)).repeat(),
            |el, t| el.opacity(1. - 0.65 * (t * std::f32::consts::PI).sin()),
        )
        .into_any_element()
}

fn tools(state: &AgentQueueState, skin: &Skin, cx: &mut Context<Gallery>) -> AnyElement {
    let paused = state.paused;
    let workers = state.workers;
    let clean = skin.clean;
    let icon_color = if paused {
        skin.brand_fg
    } else {
        skin.icon_muted
    };
    let mut pause = div()
        .id("agq-pause")
        .h(px(28.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(if clean { 6. } else { 9. }))
        .bg(skin.card)
        .shadow(skin.shadow.clone())
        .cursor_pointer()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if paused {
            skin.brand_fg
        } else {
            if clean {
                skin.strong
            } else {
                skin.ink
            }
        })
        .on_click(cx.listener(|g, _, _, cx| {
            g.agent_queue.paused = !g.agent_queue.paused;
            cx.notify();
        }));
    pause = if clean {
        pause.pl(px(6.)).pr(px(10.))
    } else {
        pause.pl(px(9.)).pr(px(11.))
    };
    let less = step_btn("agq-less", Mark::Minus, workers > 1, -1, skin, cx);
    let more = step_btn("agq-more", Mark::Plus, workers < 6, 1, skin, cx);
    div()
        .ml_auto()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(if clean { 8. } else { 6. }))
        .child(
            pause
                .child(icon(
                    if paused { Mark::Play } else { Mark::Pause },
                    icon_color,
                    if clean { 16. } else { 14. },
                ))
                .child(if paused { "Resume" } else { "Pause" }),
        )
        .child(
            div()
                .h(px(28.))
                .pl(px(10.))
                .pr(px(2.))
                .flex()
                .items_center()
                .rounded(px(if clean { 6. } else { 9. }))
                .bg(skin.card)
                .shadow(skin.shadow.clone())
                .child(less)
                .child(
                    div()
                        .min_w(px(18.))
                        .text_size(px(13.))
                        .font_weight(if clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(if clean { skin.strong } else { skin.ink })
                        .text_center()
                        .child(workers.to_string()),
                )
                .child(more),
        )
        .into_any_element()
}

fn step_btn(
    id: &'static str,
    mark: Mark,
    enabled: bool,
    delta: i8,
    skin: &Skin,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let color = skin.icon_muted;
    let btn = div()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(if skin.clean { 4. } else { 7. }))
        .text_color(color);
    if enabled {
        btn.id(id)
            .cursor_pointer()
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_queue.nudge(delta);
                cx.notify();
            }))
            .child(icon(mark, color, 14.))
            .into_any_element()
    } else {
        btn.opacity(0.35)
            .child(icon(mark, color, 14.))
            .into_any_element()
    }
}

fn queue_card(
    state: &AgentQueueState,
    board: &Board,
    geom: &Geom,
    skin: &Skin,
    width: f32,
    limited: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut card = div().relative().w(px(width));
    if !skin.clean {
        card = card
            .rounded(px(16.))
            .bg(skin.card)
            .shadow(skin.shadow.clone());
    }
    let mut card = card
        .child(stats(state, board, skin))
        .child(flow(state, board, geom, skin, limited, cx))
        .child(chart(state, board, skin, width, limited));
    if let Some(pop) = pop(state, board, geom, skin, limited, cx) {
        card = card.child(pop);
    }
    card.into_any_element()
}

fn stats(state: &AgentQueueState, board: &Board, skin: &Skin) -> AnyElement {
    let warn = board.queued > 12;
    let labels = if skin.clean {
        ["WAITING", "RUNNING", "THROUGHPUT", "WAIT P95"]
    } else {
        ["Waiting", "Running", "Throughput", "Wait p95"]
    };
    let values = [
        (
            commas(state.wait_n.round() as i64),
            String::new(),
            if warn { skin.warn_fg } else { skin.ink },
        ),
        (
            commas(state.run_n.round() as i64),
            format!("/{}", state.workers),
            skin.ink,
        ),
        (commas(state.rate_n.round() as i64), "/min".into(), skin.ink),
        (dur(state.p95_n), String::new(), skin.ink),
    ];
    let rule = if skin.clean { 0.5 } else { 1. };
    let mut row = div()
        .h(px(if skin.clean { 66. } else { 68. }))
        .flex()
        .border_b(px(rule))
        .border_color(skin.line);
    for (i, (label, (value, suffix, color))) in labels.iter().zip(values).enumerate() {
        let mut cell = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(2.))
            .pr(px(if i == 3 { 10. } else { 16. }));
        cell = if i == 0 {
            cell.pl(px(22.))
        } else {
            cell.pl(px(16.)).border_l(px(rule)).border_color(skin.line)
        };
        row = row.child(
            cell.child(
                div()
                    .text_size(px(if skin.clean { 10. } else { 12. }))
                    .font_weight(if skin.clean {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(skin.muted)
                    .line_height(px(16.))
                    .child(*label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .text_size(px(if skin.clean { 15. } else { 16. }))
                    .font_weight(if skin.clean {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .text_color(color)
                    .line_height(px(if skin.clean { 24. } else { 22. }))
                    .child(value)
                    .when(!suffix.is_empty(), move |el| {
                        el.child(
                            div()
                                .ml(px(1.))
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(skin.muted)
                                .child(suffix),
                        )
                    }),
            ),
        );
    }
    row.into_any_element()
}

fn flow(
    state: &AgentQueueState,
    board: &Board,
    geom: &Geom,
    skin: &Skin,
    limited: bool,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let mut nodes = Vec::new();
    nodes.push(col_head(
        geom.queue,
        if skin.clean { "QUEUE" } else { "Queue" },
        commas(state.wait_n.round() as i64),
        skin,
    ));
    nodes.push(col_head(
        geom.workers,
        if skin.clean { "WORKERS" } else { "Workers" },
        format!("{}/{}", board.running, state.workers),
        skin,
    ));
    nodes.push(well(geom, skin, state.well));
    if board.queued == 0 {
        nodes.push(empty(geom, skin));
    }
    if board.more > 0 {
        nodes.push(more_badge(geom, board.more, skin));
    }
    for i in 0..state.workers as usize {
        let busy = state
            .jobs
            .iter()
            .any(|job| job.status == Status::Running && job.worker == Some(i as u8));
        let (name, mark) = CREW[i];
        nodes.push(slot_el(
            i,
            name,
            mark,
            busy,
            limited || state.paused,
            geom,
            skin,
        ));
    }
    nodes.push(bin_el(true, state.done, state.done_n, geom.done, skin));
    nodes.push(bin_el(false, state.failed, state.fail_n, geom.failed, skin));
    let mut order: Vec<usize> = (0..board.at.len()).collect();
    order.sort_by_key(|&i| {
        let item = &board.at[i];
        let layer = if matches!(item.spot, Spot::Gone(_)) {
            0
        } else if state.open == Some(item.id) {
            3
        } else if state.hover == Some(item.id) {
            2
        } else {
            1
        };
        (layer, item.id)
    });
    for i in order {
        let item = &board.at[i];
        let Some(job) = state.jobs.iter().find(|job| job.id == item.id) else {
            continue;
        };
        let Some(glide) = state.glides.get(&item.id).copied() else {
            continue;
        };
        let hot = state.open == Some(item.id) || state.hover == Some(item.id);
        let flash_at = state.flash.get(&item.id).copied();
        nodes.push(job_el(
            job, item, glide, geom, skin, state.fx, state.t, limited, hot, flash_at, cx,
        ));
    }
    div()
        .relative()
        .h(px(geom.height))
        .w_full()
        .border_b(px(if skin.clean { 0.5 } else { 1. }))
        .border_color(skin.line)
        .children(nodes)
        .into_any_element()
}

fn col_head(rect: Rect, label: &str, count: String, skin: &Skin) -> AnyElement {
    div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.w))
        .h(px(rect.h))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(if skin.clean { 10. } else { 12. }))
        .font_weight(if skin.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .line_height(px(16.))
        .text_color(skin.muted)
        .child(label.to_string())
        .child(
            div()
                .text_size(px(if skin.clean { 12. } else { 12. }))
                .font_weight(if skin.clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(skin.ink)
                .child(count),
        )
        .into_any_element()
}

fn well(geom: &Geom, skin: &Skin, opacity: f32) -> AnyElement {
    let mut el = div()
        .absolute()
        .left(px(geom.well.x))
        .top(px(geom.well.y))
        .w(px(geom.well.w))
        .h(px(geom.well.h))
        .rounded(px(if skin.clean { 6. } else { 8. }))
        .bg(skin.well)
        .opacity(opacity);
    el = el.shadow(vec![inset_line(
        if skin.clean { skin.line } else { skin.grid },
        if skin.clean { 0.5 } else { 1. },
    )]);
    el.into_any_element()
}

fn empty(geom: &Geom, skin: &Skin) -> AnyElement {
    let top = geom.chips[0].y;
    let h = geom.well.y + geom.well.h - top;
    let clean = skin.clean;
    div()
        .absolute()
        .left(px(geom.chips[0].x))
        .top(px(top))
        .w(px(geom.chips[0].w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(if clean { 13. } else { 14. }))
        .text_color(skin.faint)
        .child("Nothing waiting")
        .with_animation(
            "agq-empty",
            Animation::new(Duration::from_millis(300)).with_easing(move |t| ease(clean, t)),
            |el, t| el.opacity(t),
        )
        .into_any_element()
}

fn more_badge(geom: &Geom, more: usize, skin: &Skin) -> AnyElement {
    let cell = geom.cols * geom.rows - 3;
    let col = cell % geom.cols.max(1);
    let row = cell / geom.cols.max(1);
    div()
        .absolute()
        .left(px(geom.grid_x + col as f32 * geom.step))
        .top(px(geom.grid_y + row as f32 * 16.))
        .w(px(2. * geom.step + 12.))
        .h(px(12.))
        .rounded(px(3.))
        .bg(skin.chip)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.))
        .line_height(px(12.))
        .font_weight(if skin.clean {
            FontWeight::MEDIUM
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(skin.text)
        .child(format!("+{}", commas(more as i64)))
        .into_any_element()
}

fn job_el(
    job: &Job,
    item: &At,
    glide: Glide,
    geom: &Geom,
    skin: &Skin,
    fx: f32,
    now: f32,
    limited: bool,
    hot: bool,
    flash_at: Option<f32>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = job.id;
    let clean = skin.clean;
    let t = glide_t(&glide, fx, clean);
    let rect = spot_rect(geom, glide.from).mix(spot_rect(geom, glide.to), t);
    let radius = spot_radius(glide.from, clean)
        + (spot_radius(glide.to, clean) - spot_radius(glide.from, clean)) * t;
    let gone = matches!(glide.to, Spot::Gone(_));
    let square = matches!(glide.to, Spot::Square(_));
    let bar = matches!(glide.to, Spot::Bar(_));
    let flash = item.flash;
    let tone = tone(
        skin,
        job.kind,
        job.status == Status::Failed,
        job.status == Status::Done,
        flash,
    );
    let bg = if square || gone {
        tone.sq
    } else if flash {
        tone.bg
    } else {
        skin.card
    };
    let shadow = if gone {
        Vec::new()
    } else if square {
        let (spread, color) = if hot {
            (1.5, tone.ink)
        } else if job.priority == Pri::High {
            (1.5, skin.warn)
        } else {
            (if clean { 0.5 } else { 1. }, tone.edge)
        };
        vec![inset_line(color, spread)]
    } else if flash && !bar {
        vec![
            BoxShadow::new(px(0.), px(0.), tone.edge).spread_radius(px(if clean {
                0.5
            } else {
                1.
            })),
        ]
    } else if hot && !bar {
        hover_shadow(tone.edge, clean)
    } else if bar {
        skin.shadow.clone()
    } else {
        skin.lift.clone()
    };
    let age = flash_at.map(|at| (fx - at) / 420.).unwrap_or(-1.);
    let dx = if (0. ..1.).contains(&age) {
        shake(age)
    } else {
        0.
    };
    let fade = if !gone {
        1.
    } else {
        let life = if glide.n == 0 { 999. } else { fx - glide.at };
        if life < 220. {
            1.
        } else {
            (1. - (life - 220.) / 200.).clamp(0., 1.)
        }
    };
    let flashing = flash_at.is_some_and(|at| fx - at < 520.);
    let drop = !gone && (glide.n == 0 || flashing);
    let delay = if glide.n == 0 && !job.fresh && !flashing {
        ((item.index.unwrap_or(0) as f32) * 22.).min(420.)
    } else {
        0.
    };
    let drop_id = match flash_at {
        Some(at) if flashing => format!("agq-drop-{id}-{}", at as u32),
        _ => format!("agq-drop-{id}"),
    };
    let mut el = div()
        .id(format!("agq-j-{id}"))
        .overflow_hidden()
        .rounded(px(radius.max(1.)))
        .bg(bg)
        .shadow(shadow);
    if !gone {
        el = el
            .cursor_pointer()
            .on_hover(cx.listener(move |g, on: &bool, _, cx| {
                g.agent_queue.point(id, *on);
                cx.notify();
            }))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.agent_queue.toggle(id);
                cx.notify();
            }));
    }
    if bar || matches!(glide.from, Spot::Bar(_)) {
        el = el.child(job_fill(
            job, &glide, &tone, skin, rect.w, item.full, limited, fx,
        ));
    }
    if !square && !gone {
        el = el.child(job_row(job, &tone, skin, now, limited, flash));
    }
    let total = 520. + delay;
    if drop {
        el.with_animation(
            drop_id,
            Animation::new(Duration::from_millis(total as u64)),
            move |el, t| {
                let u = ((t * total - delay) / 520.).clamp(0., 1.);
                let e = ease(clean, u);
                let s = 0.6 + 0.4 * e;
                el.absolute()
                    .left(px(rect.x + dx + rect.w * (1. - s) * 0.5))
                    .top(px(rect.y - 10. * (1. - e) + rect.h * (1. - s) * 0.5))
                    .w(px((rect.w * s).max(1.)))
                    .h(px((rect.h * s).max(1.)))
                    .opacity((e * fade).max(0.))
            },
        )
        .into_any_element()
    } else {
        el.absolute()
            .left(px(rect.x + dx))
            .top(px(rect.y))
            .w(px(rect.w.max(1.)))
            .h(px(rect.h.max(1.)))
            .opacity(fade)
            .into_any_element()
    }
}

fn job_fill(
    job: &Job,
    glide: &Glide,
    tone: &Tone,
    skin: &Skin,
    width: f32,
    full: bool,
    limited: bool,
    fx: f32,
) -> AnyElement {
    let clean = skin.clean;
    let bar = matches!(glide.to, Spot::Bar(_));
    let p = if full || matches!(job.status, Status::Done | Status::Failed) {
        1.
    } else if job.status == Status::Running {
        job.prog.clamp(0.015, 1.)
    } else {
        0.
    };
    let halted = limited && job.status == Status::Running && bar;
    let opacity = if bar {
        if halted {
            0.55
        } else {
            1.
        }
    } else {
        (1. - glide_t(glide, fx, clean)).max(0.)
    };
    let mut fill = div()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .left(px(0.))
        .overflow_hidden()
        .bg(tone.bg)
        .shadow(vec![inset_line(tone.edge, if clean { 0.5 } else { 1. })]);
    if bar && !halted && job.status == Status::Running {
        let travel = width + 120.;
        let edge = tone.edge;
        fill = fill
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .w(px(60.))
                    .bg(hue(0xffffff73))
                    .with_animation(
                        format!("agq-sweep-{}", job.id),
                        Animation::new(Duration::from_millis(1500)).repeat(),
                        move |el, t| el.left(px(-60. + t * travel)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .right(px(0.))
                    .w(px(28.))
                    .bg(edge)
                    .with_animation(
                        format!("agq-glow-{}", job.id),
                        Animation::new(Duration::from_millis(2200)).repeat(),
                        |el, t| el.opacity(0.45 + 0.55 * (t * std::f32::consts::PI).sin()),
                    ),
            );
    }
    let n = glide.n;
    fill.with_animation(
        format!("agq-grow-{}-{n}", job.id),
        Animation::new(Duration::from_millis(560)).with_easing(move |t| ease(clean, t)),
        move |el, t| el.w(relative((p * t).clamp(0., 1.))).opacity(opacity),
    )
    .into_any_element()
}

fn job_row(
    job: &Job,
    tone: &Tone,
    skin: &Skin,
    now: f32,
    limited: bool,
    flash: bool,
) -> AnyElement {
    let clean = skin.clean;
    let meta = match job.status {
        Status::Queued => dur(now - job.enqueued),
        Status::Running if limited => "Paused".into(),
        Status::Running => dur(now - job.started.unwrap_or(now)),
        Status::Done => "Done".into(),
        Status::Failed => "Failed".into(),
    };
    let name_color = if flash { skin.error_ink } else { skin.ink };
    let meta_color = if flash {
        skin.error_ink
    } else if job.status == Status::Running && !limited {
        tone.ink
    } else {
        skin.muted
    };
    let mut row = div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(6.))
        .pr(px(if clean { 8. } else { 9. }))
        .overflow_hidden();
    let mut badge = div()
        .size(px(18.))
        .flex_shrink_0()
        .rounded(px(if clean { 4. } else { 5. }))
        .flex()
        .items_center()
        .justify_center();
    badge = if branded(job.mark) {
        badge.bg(skin.card).shadow(if clean {
            skin.shadow.clone()
        } else {
            vec![BoxShadow::new(px(0.), px(0.), skin.line).spread_radius(px(1.))]
        })
    } else {
        badge.bg(tone.bg)
    };
    row = row.child(badge.child(icon(job.mark, tone.ink, 11.))).child(
        div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(px(if clean { 12. } else { 12.5 }))
            .line_height(px(16.))
            .text_color(name_color)
            .child(job.name.clone()),
    );
    if job.priority == Pri::High {
        row = row.child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .line_height(px(16.))
                .bg(skin.warn_bg)
                .text_color(skin.warn_fg)
                .when(clean, |el| el.rounded(px(4.)))
                .when(!clean, |el| el.rounded_full())
                .child(icon(Mark::Up, skin.warn_fg, 10.)),
        );
    }
    if job.attempt > 1 {
        row = row.child(
            div()
                .h(px(16.))
                .px(px(4.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(2.))
                .bg(skin.error_bg)
                .text_color(skin.error_ink)
                .text_size(px(if clean { 10. } else { 10.5 }))
                .line_height(px(16.))
                .font_weight(if clean {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::SEMIBOLD
                })
                .when(clean, |el| el.rounded(px(4.)))
                .when(!clean, |el| el.rounded_full())
                .child(icon(Mark::Retry, skin.error_ink, 10.))
                .child(job.attempt.to_string()),
        );
    }
    row.child(
        div()
            .flex_shrink_0()
            .text_size(px(if clean { 12. } else { 11.5 }))
            .line_height(px(16.))
            .text_color(meta_color)
            .child(meta),
    )
    .into_any_element()
}

fn pop(
    state: &AgentQueueState,
    board: &Board,
    geom: &Geom,
    skin: &Skin,
    limited: bool,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let id = state.open.or(state.hover)?;
    let item = board
        .at
        .iter()
        .find(|item| item.id == id && !matches!(item.spot, Spot::Gone(_)))?;
    let job = state.jobs.iter().find(|job| job.id == id)?;
    let glide = state.glides.get(&id).copied()?;
    let pinned = state.open == Some(id);
    Some(pop_el(
        job,
        item,
        glide,
        geom,
        skin,
        state.fx,
        state.t,
        limited,
        pinned,
        board.queued,
        cx,
    ))
}

fn pop_el(
    job: &Job,
    item: &At,
    glide: Glide,
    geom: &Geom,
    skin: &Skin,
    fx: f32,
    now: f32,
    limited: bool,
    pinned: bool,
    queued: usize,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let id = job.id;
    let clean = skin.clean;
    let rect =
        spot_rect(geom, glide.from).mix(spot_rect(geom, glide.to), glide_t(&glide, fx, clean));
    let tone = tone(
        skin,
        job.kind,
        job.status == Status::Failed,
        job.status == Status::Done,
        item.flash,
    );
    let halted = limited && job.status == Status::Running;
    let word = if halted {
        "Paused"
    } else {
        match job.status {
            Status::Queued => "Waiting",
            Status::Running => "Running",
            Status::Done => "Done",
            Status::Failed => "Failed",
        }
    };
    let mut rows: Vec<(&str, String)> = Vec::new();
    if job.status == Status::Queued {
        rows.push(("Waiting", dur(now - job.enqueued)));
    } else {
        rows.push(("Waited", dur(job.started.unwrap_or(now) - job.enqueued)));
    }
    if job.status == Status::Running {
        rows.push((
            "Running",
            if halted {
                "Paused".into()
            } else {
                dur(now - job.started.unwrap_or(now))
            },
        ));
    }
    if job.status == Status::Queued {
        rows.push((
            "Position",
            format!("{} of {}", item.index.unwrap_or(0) as usize + 1, queued),
        ));
    }
    if job.status == Status::Running {
        if let Some(w) = job.worker {
            rows.push(("Worker", CREW[w as usize].0.into()));
        }
    }
    rows.push((
        "Priority",
        match job.priority {
            Pri::High => "High",
            Pri::Normal => "Normal",
            Pri::Low => "Low",
        }
        .into(),
    ));
    rows.push((
        "Attempt",
        format!("{} of {}", job.attempt, job.max_attempts),
    ));
    let actions = pinned && matches!(job.status, Status::Queued | Status::Running);
    let w = 280_f32.min(geom.width - 16.);
    let x = rect.x.clamp(8., (geom.width - w - 8.).max(8.));
    let ph = 24.
        + 40.
        + 10.
        + 20.
        + (rows.len() as f32 / 2.).ceil() * 36.
        + if job.error.is_empty() { 0. } else { 58. }
        + if actions { 36. } else { 0. };
    let below = rect.y + rect.h + 6.;
    let y = if below + ph > geom.height + 120. && rect.y - ph - 6. > 0. {
        rect.y - ph - 6.
    } else {
        below
    };
    let top = (if clean { 66. } else { 68. }) + y;
    let mut head = div().flex().items_center();
    let mut mark = div()
        .size(px(28.))
        .mr(px(10.))
        .flex_shrink_0()
        .rounded(px(if clean { 6. } else { 8. }))
        .flex()
        .items_center()
        .justify_center();
    mark = if branded(job.mark) {
        mark.bg(skin.card).shadow(skin.shadow.clone())
    } else {
        mark.bg(tone.bg)
            .shadow(vec![inset_line(tone.edge, if clean { 0.5 } else { 1. })])
    };
    head = head
        .child(mark.child(icon(job.mark, tone.ink, 15.)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .font_weight(if clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_size(px(if clean { 13. } else { 13.5 }))
                        .line_height(px(18.))
                        .text_color(skin.strong)
                        .child(job.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(skin.muted)
                        .child(format!("{} · {}", kind_label(job.kind), job.detail)),
                ),
        )
        .child(pop_pill(word, job.status, halted, skin));
    if pinned {
        head = head.child(
            div()
                .id("agq-close")
                .size(px(28.))
                .ml(px(4.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(if clean { 6. } else { 8. }))
                .cursor_pointer()
                .on_click(cx.listener(|g, _, _, cx| {
                    g.agent_queue.close();
                    cx.notify();
                }))
                .child(icon(Mark::Close, skin.muted, 14.)),
        );
    }
    let mut facts = div()
        .flex()
        .flex_wrap()
        .gap_x(px(12.))
        .gap_y(px(8.))
        .p(px(if clean { 8. } else { 10. }))
        .rounded(px(if clean { 8. } else { 10. }))
        .bg(if clean { hue(0x00000006) } else { skin.wash });
    if clean {
        facts = facts.shadow(vec![inset_line(skin.line, 0.5)]);
    }
    for (label, value) in rows {
        facts = facts.child(
            div()
                .w(relative(0.46))
                .child(
                    div()
                        .text_size(px(if clean { 10. } else { 11. }))
                        .font_weight(if clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .line_height(px(if clean { 16. } else { 14. }))
                        .text_color(skin.muted)
                        .child(if clean {
                            label.to_uppercase()
                        } else {
                            label.to_string()
                        }),
                )
                .child(
                    div()
                        .font_weight(if clean {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_size(px(13.))
                        .line_height(px(if clean { 20. } else { 18. }))
                        .text_color(skin.ink)
                        .child(value),
                ),
        );
    }
    let mut body = div()
        .absolute()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(if clean { 10. } else { 16. }))
        .bg(skin.card)
        .shadow(skin.pop.clone())
        .child(head)
        .child(facts);
    if !job.error.is_empty() {
        body = body.child(
            div()
                .flex()
                .gap(px(8.))
                .p(px(if clean { 8. } else { 8. }))
                .rounded(px(if clean { 8. } else { 10. }))
                .bg(skin.error_bg)
                .text_size(px(if clean { 12. } else { 12.5 }))
                .line_height(px(if clean { 16. } else { 17. }))
                .text_color(skin.error_ink)
                .child(icon(Mark::Warn, skin.error_ink, 14.))
                .child(div().flex_1().child(job.error)),
        );
    }
    if actions {
        let mut row = div().flex().gap(px(if clean { 8. } else { 6. }));
        if job.status == Status::Queued && item.index.unwrap_or(0) > 0 {
            row = row.child(
                div()
                    .id("agq-front")
                    .h(px(26.))
                    .pl(px(8.))
                    .pr(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .rounded(px(if clean { 6. } else { 9. }))
                    .bg(skin.card)
                    .shadow(skin.shadow.clone())
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if clean { skin.strong } else { skin.ink })
                    .on_click(cx.listener(move |g, _, _, cx| {
                        g.agent_queue.promote(id);
                        cx.notify();
                    }))
                    .child(icon(
                        Mark::Up,
                        skin.icon_muted,
                        if clean { 12. } else { 14. },
                    ))
                    .child("Move to front"),
            );
        }
        row = row.child(
            div()
                .id("agq-cancel")
                .h(px(26.))
                .pl(px(8.))
                .pr(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(if clean { 6. } else { 9. }))
                .bg(skin.card)
                .shadow(skin.shadow.clone())
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(skin.error_ink)
                .on_click(cx.listener(move |g, _, _, cx| {
                    g.agent_queue.cancel(id);
                    cx.notify();
                }))
                .child(icon(Mark::Close, skin.error_ink, 10.))
                .child("Cancel"),
        );
        body = body.child(row);
    }
    body.with_animation(
        format!("agq-pop-{id}-{}", pinned as u8),
        Animation::new(Duration::from_millis(200)).with_easing(move |t| ease(clean, t)),
        move |el, t| {
            let s = 0.97 + 0.03 * t;
            el.left(px(x + w * (1. - s) * 0.5))
                .top(px(top - 4. * (1. - t)))
                .w(px(w * s))
                .opacity(t)
        },
    )
    .into_any_element()
}

fn pop_pill(word: &str, status: Status, halted: bool, skin: &Skin) -> AnyElement {
    let (fg, bg) = if halted {
        (skin.muted, if skin.clean { skin.fill } else { skin.chip })
    } else {
        match status {
            Status::Running => (
                skin.brand_fg,
                if skin.clean {
                    skin.brand_bg
                } else {
                    skin.brand_bg
                },
            ),
            Status::Done => (skin.ok_fg, if skin.clean { skin.ok_bg } else { skin.chip }),
            Status::Failed => (
                skin.error_ink,
                if skin.clean { skin.error_bg } else { skin.chip },
            ),
            Status::Queued => (skin.text, if skin.clean { skin.fill } else { skin.chip }),
        }
    };
    let pill = div()
        .h(px(if skin.clean { 18. } else { 20. }))
        .px(px(if skin.clean { 6. } else { 7. }))
        .ml(px(8.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .text_size(px(11.))
        .line_height(px(if skin.clean { 18. } else { 20. }))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .bg(bg)
        .child(word.to_string());
    if skin.clean {
        pill.rounded(px(4.))
    } else {
        pill.rounded_full()
    }
    .into_any_element()
}

fn chart(
    state: &AgentQueueState,
    board: &Board,
    skin: &Skin,
    width: f32,
    limited: bool,
) -> AnyElement {
    let ymax = state.ymax().max(1.);
    let start = state.t - WINDOW;
    let map = |time: f32| (time - start) / WINDOW;
    let pts: Vec<(f32, f32)> = state
        .series()
        .into_iter()
        .map(|(time, y)| (map(time), y))
        .collect();
    let bands: Vec<(f32, f32)> = state
        .limits
        .iter()
        .filter(|limit| limit.until > start && limit.from < state.t)
        .map(|limit| (map(limit.from.max(start)), map(limit.until.min(state.t))))
        .collect();
    depth_chart(
        skin,
        width,
        ymax,
        state.ymax_n.max(1.),
        pts,
        bands,
        board.queued as f32,
        state.phase_live(limited),
    )
}

impl AgentQueueState {
    fn phase_live(&self, limited: bool) -> bool {
        limited
            || (!self.paused
                && self
                    .jobs
                    .iter()
                    .any(|job| matches!(job.status, Status::Queued | Status::Running)))
    }
}
