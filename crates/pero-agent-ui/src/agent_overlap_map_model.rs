//! Overlap seating: who shares a conflict, and where the web layout puts them.
//!
//! The chain and the four barycenter passes are the preview's layout. The
//! GPUI view only paints the result.

use std::cmp::Ordering;

const AGENT_PITCH: f32 = 44.;
const BADGE_PITCH: f32 = 40.;
const PALETTE: [u32; 6] = [
    0x0060e2c7, 0xa651f0d9, 0x14b3f0cc, 0xf28a2ed1, 0x5fc88acc, 0xee3e9ec7,
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Logo {
    Claude,
    Codex,
    Gemini,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sev {
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy)]
pub(super) struct Person {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) note: &'static str,
}

#[derive(Clone, Copy)]
pub(super) struct Side {
    pub(super) person: usize,
    pub(super) agent: &'static str,
    pub(super) logo: Logo,
}

pub(super) struct Conflict {
    pub(super) label: &'static str,
    pub(super) title: &'static str,
    pub(super) severity: Sev,
    pub(super) sides: &'static [Side],
}

pub(super) const PEOPLE: [Person; 9] = [
    Person {
        id: "sam",
        name: "Sam Ortiz",
        note: "Moving checkout to the new API",
    },
    Person {
        id: "priya",
        name: "Priya Nair",
        note: "Pricing page and plan limits",
    },
    Person {
        id: "lena",
        name: "Lena Vogel",
        note: "Billing emails",
    },
    Person {
        id: "marco",
        name: "Marco Rossi",
        note: "Invoice PDFs",
    },
    Person {
        id: "ava",
        name: "Ava Chen",
        note: "Design tokens",
    },
    Person {
        id: "jonas",
        name: "Jonas Weber",
        note: "Onboarding flow",
    },
    Person {
        id: "noah",
        name: "Noah Kim",
        note: "Usage-based billing",
    },
    Person {
        id: "elif",
        name: "Elif Demir",
        note: "Billing docs",
    },
    Person {
        id: "tom",
        name: "Tom Becker",
        note: "Dashboard theming",
    },
];

pub(super) const CONFLICTS: [Conflict; 8] = [
    Conflict {
        label: "Contradicts",
        title: "Priya’s agent raises the Pro limit to 50 seats while Lena’s keeps 25 in the emails",
        severity: Sev::High,
        sides: &[
            Side {
                person: 1,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
            Side {
                person: 2,
                agent: "Codex",
                logo: Logo::Codex,
            },
        ],
    },
    Conflict {
        label: "Same files",
        title: "Three agents are editing billing/invoice.ts at the same time",
        severity: Sev::High,
        sides: &[
            Side {
                person: 0,
                agent: "Codex",
                logo: Logo::Codex,
            },
            Side {
                person: 2,
                agent: "Codex",
                logo: Logo::Codex,
            },
            Side {
                person: 3,
                agent: "Gemini CLI",
                logo: Logo::Gemini,
            },
        ],
    },
    Conflict {
        label: "Same work",
        title: "Sam’s and Priya’s agents are both building the plan comparison table",
        severity: Sev::Medium,
        sides: &[
            Side {
                person: 0,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
            Side {
                person: 1,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
        ],
    },
    Conflict {
        label: "Out of sync",
        title: "Marco’s agent still uses the old price IDs Priya’s agent replaced this morning",
        severity: Sev::Medium,
        sides: &[
            Side {
                person: 3,
                agent: "Gemini CLI",
                logo: Logo::Gemini,
            },
            Side {
                person: 1,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
        ],
    },
    Conflict {
        label: "Same files",
        title: "Sam’s and Ava’s agents both touched tokens/colors.css",
        severity: Sev::Low,
        sides: &[
            Side {
                person: 0,
                agent: "Codex",
                logo: Logo::Codex,
            },
            Side {
                person: 4,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
        ],
    },
    Conflict {
        label: "Same work",
        title: "Noah’s and Elif’s agents are both writing the usage-based billing guide",
        severity: Sev::Medium,
        sides: &[
            Side {
                person: 6,
                agent: "Codex",
                logo: Logo::Codex,
            },
            Side {
                person: 7,
                agent: "Gemini CLI",
                logo: Logo::Gemini,
            },
        ],
    },
    Conflict {
        label: "Contradicts",
        title: "Elif’s agent rounds invoice totals per line while Marco’s rounds once per invoice",
        severity: Sev::High,
        sides: &[
            Side {
                person: 7,
                agent: "Gemini CLI",
                logo: Logo::Gemini,
            },
            Side {
                person: 3,
                agent: "Gemini CLI",
                logo: Logo::Gemini,
            },
        ],
    },
    Conflict {
        label: "Same files",
        title: "Tom’s and Ava’s agents both changed tailwind.config.ts",
        severity: Sev::Low,
        sides: &[
            Side {
                person: 8,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
            Side {
                person: 4,
                agent: "Claude Code",
                logo: Logo::Claude,
            },
        ],
    },
];

pub(super) struct Agent {
    pub(super) person: usize,
    pub(super) agent: &'static str,
    pub(super) logo: Logo,
    pub(super) conflicts: Vec<usize>,
    pub(super) color: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) agent: usize,
    pub(super) left: bool,
    pub(super) x: f32,
    pub(super) y: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Badge {
    pub(super) conflict: usize,
    pub(super) x: f32,
    pub(super) y: f32,
}

pub(super) struct Geom {
    pub(super) placed: Vec<Place>,
    pub(super) badges: Vec<Badge>,
    pub(super) h: f32,
    pub(super) node_w: f32,
    pub(super) map_w: f32,
    pub(super) wide: bool,
    pub(super) badge_max: f32,
}
pub(super) fn model() -> Vec<Agent> {
    let mut agents: Vec<Agent> = Vec::new();
    for (ci, conflict) in CONFLICTS.iter().enumerate() {
        for side in conflict.sides {
            if let Some(pos) = agents
                .iter()
                .position(|agent| agent.person == side.person && agent.agent == side.agent)
            {
                agents[pos].conflicts.push(ci);
            } else {
                let color = PALETTE[agents.len() % PALETTE.len()];
                agents.push(Agent {
                    person: side.person,
                    agent: side.agent,
                    logo: side.logo,
                    conflicts: vec![ci],
                    color,
                });
            }
        }
    }
    agents
}

fn share(a: &Agent, b: &Agent) -> usize {
    a.conflicts
        .iter()
        .filter(|id| b.conflicts.contains(id))
        .count()
}

fn frac(n: usize, i: usize) -> f32 {
    if n > 1 {
        i as f32 / (n - 1) as f32
    } else {
        0.5
    }
}

fn cmp_f(a: f32, b: f32) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

fn side_frac(agent: usize, left: &[usize], right: &[usize]) -> f32 {
    if let Some(i) = left.iter().position(|id| *id == agent) {
        frac(left.len(), i)
    } else if let Some(i) = right.iter().position(|id| *id == agent) {
        frac(right.len(), i)
    } else {
        0.5
    }
}

fn conflict_score(conflict: usize, agents: &[Agent], left: &[usize], right: &[usize]) -> f32 {
    let mut sum = 0.;
    let mut n = 0.;
    for (i, agent) in agents.iter().enumerate() {
        if agent.conflicts.contains(&conflict) {
            sum += side_frac(i, left, right);
            n += 1.;
        }
    }
    if n == 0. {
        0.5
    } else {
        sum / n
    }
}

fn agent_score(conflicts: &[usize], badges: &[usize]) -> f32 {
    if conflicts.is_empty() {
        return 0.5;
    }
    let sum: f32 = conflicts
        .iter()
        .map(|id| {
            frac(
                badges.len(),
                badges.iter().position(|badge| badge == id).unwrap_or(0),
            )
        })
        .sum();
    sum / conflicts.len() as f32
}

fn slot(n: usize, step: f32, i: usize, h: f32) -> f32 {
    if n == 0 {
        h / 2.
    } else {
        h / 2. + (i as f32 - (n as f32 - 1.) / 2.) * step
    }
}

pub(super) fn layout(agents: &[Agent], map_w: f32) -> Geom {
    let wide = map_w >= 560.;
    let mut rest: Vec<usize> = (0..agents.len()).collect();
    rest.sort_by(|&a, &b| agents[b].conflicts.len().cmp(&agents[a].conflicts.len()));
    let mut chain = Vec::new();
    while !rest.is_empty() {
        let mut pick = 0;
        if let Some(&prev) = chain.last() {
            let mut best = share(&agents[prev], &agents[rest[0]]);
            for (k, id) in rest.iter().copied().enumerate().skip(1) {
                let score = share(&agents[prev], &agents[id]);
                if score > best {
                    best = score;
                    pick = k;
                }
            }
        }
        chain.push(rest.remove(pick));
    }
    let mut left: Vec<usize> = chain
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| !wide || i % 2 == 0)
        .map(|(_, id)| id)
        .collect();
    let mut right: Vec<usize> = if wide {
        chain
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| i % 2 == 1)
            .map(|(_, id)| id)
            .collect()
    } else {
        Vec::new()
    };
    let mut badges: Vec<usize> = (0..CONFLICTS.len()).collect();
    if !agents.is_empty() {
        for _ in 0..4 {
            badges.sort_by(|&a, &b| {
                cmp_f(
                    conflict_score(a, agents, &left, &right),
                    conflict_score(b, agents, &left, &right),
                )
            });
            left.sort_by(|&a, &b| {
                cmp_f(
                    agent_score(&agents[a].conflicts, &badges),
                    agent_score(&agents[b].conflicts, &badges),
                )
            });
            right.sort_by(|&a, &b| {
                cmp_f(
                    agent_score(&agents[a].conflicts, &badges),
                    agent_score(&agents[b].conflicts, &badges),
                )
            });
        }
    }
    let h = (left.len() as f32 * AGENT_PITCH)
        .max(right.len() as f32 * AGENT_PITCH)
        .max(badges.len() as f32 * BADGE_PITCH)
        + 28.;
    let node_w = if wide {
        (map_w * 0.3).min(196.)
    } else {
        (map_w * 0.5).min(190.)
    };
    let badge_x = if wide { map_w / 2. } else { map_w - 24. };
    let badge_max = if wide {
        (map_w - node_w * 2. - 48.).min(180.)
    } else {
        (map_w - node_w - 24.).max(64.)
    };
    let mut placed = Vec::new();
    for (i, agent) in left.iter().copied().enumerate() {
        placed.push(Place {
            agent,
            left: true,
            x: 0.,
            y: slot(left.len(), AGENT_PITCH, i, h),
        });
    }
    for (i, agent) in right.iter().copied().enumerate() {
        placed.push(Place {
            agent,
            left: false,
            x: map_w - node_w,
            y: slot(right.len(), AGENT_PITCH, i, h),
        });
    }
    let n_badges = badges.len();
    let badges = badges
        .into_iter()
        .enumerate()
        .map(|(i, conflict)| Badge {
            conflict,
            x: badge_x,
            y: slot(n_badges, BADGE_PITCH, i, h),
        })
        .collect();
    Geom {
        placed,
        badges,
        h,
        node_w,
        map_w,
        wide,
        badge_max,
    }
}
