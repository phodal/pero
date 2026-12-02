//! Script and display copy used by the Gallery's trip-planning preview.

use std::collections::VecDeque;

use gpui_kit::SharedString;

use crate::components::run_controls::{
    PermissionOption, Phase, QueuedMessage, RunControlsCopy, RunControlsIcons,
};

use super::{Queued, RunControlsState};

pub(super) const PROMPT: &str =
    r#"Plan four days in Lisbon in March – good food, one day trip, nothing too touristy."#;

pub(super) const PLAN: &str = r#"Day 1 – Alfama and Graça. Start at the Miradouro da Senhora do Monte before the crowds, then walk down through Graça to a late lunch at a tasca near the Feira da Ladra.

Day 2 – Campo de Ourique and the market. Coffee and a pastel at the old bakery on Rua Saraiva de Carvalho, then lunch at the market stalls and a slow afternoon in Estrela park.

Day 3 – Day trip to Setúbal. Grilled cuttlefish by the harbour, a boat out to see the dolphins in the Sado estuary, back by train for dinner.

Day 4 – Marvila and the river. Small breweries in old warehouses, the tile museum on the way, and sunset along the river at Cais do Sodré."#;

pub(super) const STEER: &str = r#"Keep it to three days"#;

pub(super) const THREE: &str = r#"Three days it is – the market moves to Day 1's afternoon.

Day 2 – Day trip to Setúbal. Grilled cuttlefish by the harbour, a boat out to the dolphins in the Sado estuary, the train back in time for dinner.

Day 3 – Marvila and the river. Breweries in old warehouses, the tile museum on the way, and sunset at Cais do Sodré."#;

pub(super) const PACK_ASK: &str = r#"Add a packing list for March weather"#;

pub(super) const PACK: &str = r#"March in Lisbon is mild but changeable – around 17 °C by day, cooler and windy by the river at night.

· A light rain jacket and a warm layer for the evenings
· Shoes with grip – the calçada gets slippery when it's wet
· A small day bag for the Setúbal trip, sunglasses and sunscreen"#;

const AGENT: &str = "Trip planner";
pub(super) const AGENT_ID: &str = "travel";

pub(super) fn word_like(text: &str) -> usize {
    if text.trim().is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut in_word = false;
    for ch in text.chars() {
        let word = ch.is_alphanumeric();
        if word && !in_word {
            count += 1;
        }
        in_word = word;
    }
    count
}

pub(super) fn format_clock(seconds: f32) -> String {
    let total = seconds.max(0.).round() as u32;
    let hours = total / 3_600;
    let minutes = (total % 3_600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

pub(super) fn pixel_bits(id: &str) -> [bool; 9] {
    let mut t: u32 = 0;
    for ch in id.chars() {
        t = t.wrapping_mul(31).wrapping_add(ch as u32);
    }
    for i in 0..64u32 {
        let n = (t >> (i % 26)) & 63;
        let mut bits = [false; 9];
        let mut count = 0u32;
        for row in 0..3u32 {
            let left = ((n >> (row * 2)) & 1) == 1;
            let mid = ((n >> (row * 2 + 1)) & 1) == 1;
            bits[(row * 3) as usize] = left;
            bits[(row * 3 + 1) as usize] = mid;
            bits[(row * 3 + 2) as usize] = left;
            count += u32::from(left) * 2 + u32::from(mid);
        }
        if count >= 5 {
            return bits;
        }
        t = t.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    [true, false, true, false, true, false, true, false, true]
}

pub(super) fn first_pass(text: &str) -> String {
    let count = text.chars().count();
    let shown = if count <= 60 {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(57).collect::<String>())
    };
    format!(
        "Here's a first pass at “{shown}”. I'll keep it short and to the point, then you can steer me if it should go a different way – or stop me and pick it up later from where I left off."
    )
}

const SEND_A: &str = "M12 5.5V19";
const SEND_B: &str = "M18 11C18 11 13.5811 5.00001 12 5C10.4188 4.99999 6 11 6 11";
const PLAY: &str = "M18.8906 12.846C18.5371 14.189 16.8667 15.138 13.5257 17.0361C10.296 18.8709 8.6812 19.7884 7.37983 19.4196C6.8418 19.2671 6.35159 18.9776 5.95624 18.5787C5 17.6139 5 15.7426 5 12C5 8.2574 5 6.3861 5.95624 5.42132C6.35159 5.02245 6.8418 4.73288 7.37983 4.58042C8.6812 4.21165 10.296 5.12907 13.5257 6.96393C16.8667 8.86197 18.5371 9.811 18.8906 11.154C19.0365 11.7084 19.0365 12.2916 18.8906 12.846Z";
const RETRY: &str = "M20.0092 2V5.13219C20.0092 5.42605 19.6418 5.55908 19.4537 5.33333C17.6226 3.2875 14.9617 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22C17.5228 22 22 17.5228 22 12";
const CLOSE: &str = "M18 6L6.00081 17.9992M17.9992 18L6 6.00085";
const STEER_A: &str = "M4 3V5.07692C4 7.07786 4 8.07833 4.14533 8.91545C4.94529 13.5235 8.90656 17.1376 13.9574 17.8674C14.8749 18 16.8068 18 19 18";
const STEER_B: &str = "M17 21C17.6068 20.4102 20 18.8403 20 18C20 17.1597 17.6068 15.5898 17 15";
const QUEUE_A: &str = "M18 18H6C5.05719 18 4.58579 18 4.29289 17.7071C4 17.4142 4 16.9428 4 16C4 15.0572 4 14.5858 4.29289 14.2929C4.58579 14 5.05719 14 6 14H18C18.9428 14 19.4142 14 19.7071 14.2929C20 14.5858 20 15.0572 20 16C20 16.9428 20 17.4142 19.7071 17.7071C19.4142 18 18.9428 18 18 18Z";
const QUEUE_B: &str = "M4 10H20";
const QUEUE_C: &str = "M4 6H20";
const CHEVRON: &str = "M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9";
const CHECK: &str = "M5 14L8.5 17.5L19 6.5";
const SHIELD: &str = "M18.7088 3.49534C16.8165 2.55382 14.5009 2 12 2C9.4991 2 7.1835 2.55382 5.29116 3.49534C4.36318 3.95706 3.89919 4.18792 3.4496 4.91378C3 5.63965 3 6.34248 3 7.74814V11.2371C3 16.9205 7.54236 20.0804 10.173 21.4338C10.9067 21.8113 11.2735 22 12 22C12.7265 22 13.0933 21.8113 13.8269 21.4338C16.4576 20.0804 21 16.9205 21 11.2371L21 7.74814C21 6.34249 21 5.63966 20.5504 4.91378C20.1008 4.18791 19.6368 3.95706 18.7088 3.49534Z";
const PENCIL_A: &str = "M16.4249 4.60509L17.4149 3.6151C18.2351 2.79497 19.5648 2.79497 20.3849 3.6151C21.205 4.43524 21.205 5.76493 20.3849 6.58507L19.3949 7.57506M16.4249 4.60509L9.76558 11.2644C9.25807 11.772 8.89804 12.4078 8.72397 13.1041L8 16L10.8959 15.276C11.5922 15.102 12.228 14.7419 12.7356 14.2344L19.3949 7.57506M16.4249 4.60509L19.3949 7.57506";
const PENCIL_B: &str = "M18.9999 13.5C18.9999 16.7875 18.9999 18.4312 18.092 19.5376C17.9258 19.7401 17.7401 19.9258 17.5375 20.092C16.4312 21 14.7874 21 11.4999 21H11C7.22876 21 5.34316 21 4.17159 19.8284C3.00003 18.6569 3 16.7712 3 13V12.5C3 9.21252 3 7.56879 3.90794 6.46244C4.07417 6.2599 4.2599 6.07417 4.46244 5.90794C5.56879 5 7.21252 5 10.5 5";
const BOLT: &str = "M5.22576 11.3294L12.224 2.34651C12.7713 1.64397 13.7972 2.08124 13.7972 3.01707V9.96994C13.7972 10.5305 14.1995 10.985 14.6958 10.985H18.0996C18.8729 10.985 19.2851 12.0149 18.7742 12.6706L11.776 21.6535C11.2287 22.356 10.2028 21.9188 10.2028 20.9829V14.0301C10.2028 13.4695 9.80048 13.015 9.3042 13.015H5.90035C5.12711 13.015 4.71494 11.9851 5.22576 11.3294Z";

pub(super) fn icons() -> RunControlsIcons {
    RunControlsIcons {
        send: svg(&[SEND_A, SEND_B]),
        resume: svg(&[PLAY]),
        retry: svg(&[RETRY]),
        close: svg(&[CLOSE]),
        steer: svg(&[STEER_A, STEER_B]),
        queue: svg(&[QUEUE_A, QUEUE_B, QUEUE_C]),
        disclosure: svg(&[CHEVRON]),
        check: svg(&[CHECK]),
    }
}
fn svg(paths: &[&str]) -> SharedString {
    let body: String = paths
        .iter()
        .map(|d| format!(r#"<path d="{d}"/>"#))
        .collect();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    ).into()
}

pub(super) fn labels(state: &RunControlsState) -> RunControlsCopy {
    let status = status(state);
    let outcome = if matches!(state.phase, Phase::Done | Phase::Stopped) {
        stopped_or_done(state)
    } else {
        String::new()
    };
    RunControlsCopy {
        agent: AGENT.into(),
        empty: format!("Ask {AGENT} anything – steer it or stop it while it works.").into(),
        status: status.into(),
        outcome,
        escape: "Esc".into(),
        escape_hint: " to stop".into(),
        resume: "Resume".into(),
        retry: "Retry".into(),
        dismiss: "Dismiss".into(),
        queue: "Queue".into(),
        steer: "Steer".into(),
        modes: ["Chat".into(), "Act".into()],
        permissions: [
            PermissionOption {
                label: "Ask first".into(),
                hint: "Asks before every change".into(),
                icon: svg(&[SHIELD]),
            },
            PermissionOption {
                label: "Auto-edit".into(),
                hint: "Edits files, asks for the rest".into(),
                icon: svg(&[PENCIL_A, PENCIL_B]),
            },
            PermissionOption {
                label: "Full access".into(),
                hint: "Runs commands without asking".into(),
                icon: svg(&[BOLT]),
            },
        ],
    }
}

pub(super) fn queue(items: &VecDeque<Queued>) -> Vec<QueuedMessage> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| QueuedMessage {
            id: item.id,
            text: item.text.clone(),
            born: item.born,
            label: if index == 0 {
                "Next".into()
            } else {
                format!("#{}", index + 1).into()
            },
        })
        .collect()
}
fn status(state: &RunControlsState) -> &'static str {
    match state.phase {
        Phase::Running if state.answer.is_empty() => "Thinking",
        Phase::Running
            if state
                .steers
                .iter()
                .any(|steer| steer.at <= state.answer.len()) =>
        {
            "Writing · steered"
        }
        Phase::Running => "Writing",
        Phase::Stopped => "Stopped",
        Phase::Done => "Done",
        Phase::Idle => "",
    }
}
fn stopped_or_done(state: &RunControlsState) -> String {
    if state.phase == Phase::Done {
        return match state.took {
            Some(seconds) => format!("Done in {}", format_clock(seconds)),
            None => "Done".to_string(),
        };
    }
    let count = word_like(&state.answer);
    if count == 0 {
        "Stopped before it answered".to_string()
    } else if count == 1 {
        "Stopped at 1 word".to_string()
    } else {
        format!("Stopped at {count} words")
    }
}
