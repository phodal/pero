//! GPUI gallery for the Agents component library.
//!
//! Visuals follow the public affectUI preview (Clean and Default), including
//! the Agent Lanes demo clock. The Pro registry source is not included.

#![recursion_limit = "1024"]

mod agent_checkpoints;
mod agent_checkpoints_draw;
mod agent_crew;
mod agent_crew_draw;
mod agent_crew_view;
mod agent_cursors;
mod agent_cursors_mark;
mod agent_finder;
mod agent_finder_draw;
mod agent_findings;
mod agent_findings_mark;
mod agent_flame_graph;
mod agent_flame_graph_mark;
mod agent_fleet;
mod agent_graph;
mod agent_handoff;
mod agent_issue_stack;
mod agent_ledger;
mod agent_ledger_mark;
mod agent_loop;
mod agent_loop_draw;
mod agent_metro_draw;
mod agent_metro_map;
mod agent_monitor;
mod agent_monitor_marks;
mod agent_org_chart;
mod agent_org_chart_card;
mod agent_overlap_map;
mod agent_overlap_map_model;
mod agent_plan;
mod agent_plan_mark;
mod agent_queue;
mod agent_queue_draw;
mod agent_router;
mod agent_sequence;
mod agent_sequence_draw;
mod agent_state_machine;
mod agent_state_machine_draw;
mod agent_timing;
mod agent_timing_draw;
mod agent_trail;
mod agent_trail_mark;
mod agent_tree;
mod agent_tree_draw;
mod agent_tree_chrome;
mod agent_workbench;
mod agent_workbench_mark;
mod agent_overview;
mod agent_overview_charts;
mod approval_gates;
mod approval_gates_mark;
mod autonomy_dial;
mod autonomy_dial_look;
mod autonomy_dial_mark;
mod collaboration_stream;
mod collaboration_stream_mark;
mod commit_trail;
mod commit_trail_mark;
mod conflict_radar;
mod conflict_radar_mark;
mod context_compaction;
mod context_compaction_mark;
mod context_map;
mod context_map_mark;
mod cost_waterfall;
mod cost_waterfall_view;
mod critical_path;
mod critical_path_draw;
#[rustfmt::skip]
mod decision_table;
mod decision_table_mark;
mod decision_tree;
mod decision_tree_draw;
mod deep_research_progress;
mod deep_research_progress_mark;
mod delegate_board;
mod delegate_board_mark;
mod diff_timeline;
mod diff_timeline_draw;
mod fallback_chain;
mod fallback_chain_card;
mod fallback_chain_draw;
mod fan_out_grid;
mod fan_out_grid_draw;
mod flow_builder;
mod flow_builder_mark;
mod guardrail_funnel;
mod guardrail_funnel_draw;
mod handoff_relay;
mod handoff_relay_card;
mod handoff_relay_mark;
mod handoff_swimlanes;
mod handoff_swimlanes_draw;
mod judge_bracket;
mod judge_bracket_mark;
mod memory_graph;
mod memory_graph_draw;
mod memory_panel;
mod model_router;
mod parallel_attempts;
mod parallel_attempts_draw;
mod permission_request;
mod petri_net;
mod petri_net_draw;
mod plan_vs_actual;
mod plan_vs_actual_view;
mod rate_limit_planner;
#[rustfmt::skip]
mod rate_limit_planner_draw;
mod reasoning_summary;
mod reasoning_summary_mark;
mod repo_map;
mod repo_map_draw;
mod response_stream;
mod response_stream_draw;
mod review_center;
mod root_cause_tree;
mod root_cause_tree_draw;
mod run_controls;
mod run_controls_view;
mod scheduled_runs;
mod token_flow;
mod token_flow_draw;
mod tool_access_map;
mod tool_access_map_draw;
mod tool_call_card;
mod tool_calls_network;
mod tool_calls_network_view;
mod trace_waterfall;
mod trace_waterfall_draw;
mod voice_session;
mod live_session;
mod live_session_draw;
mod mission_control;
mod mission_control_board;
mod mission_timeline;
mod mission_timeline_motion;
#[rustfmt::skip] mod mission_timeline_stage;
mod run_inspector;
mod run_inspector_view;
mod activity;
mod approval;
mod away;
mod budget;
mod catalog;
#[cfg(test)]
mod checks;
mod components;
mod context_window;
mod previews;
mod gallery;
mod inline_diff;
mod inbox;
mod lanes;
mod lanes_mark;
mod latency;
mod look;
mod recap;
mod running;
mod run_window;
mod steering;
mod timesplit;
mod transit;

use gpui_kit::{px, size, AppContext, Bounds, WindowBounds, WindowOptions};

fn main() -> anyhow::Result<()> {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        cx.text_system()
            .add_fonts(vec![
                std::borrow::Cow::Borrowed(include_bytes!("../../../web/public/fonts/Inter-Regular.ttf").as_slice()),
                std::borrow::Cow::Borrowed(include_bytes!("../../../web/public/fonts/Workbench-regular.ttf").as_slice()),
                std::borrow::Cow::Borrowed(include_bytes!("../../../web/public/fonts/Workbench-bold.ttf").as_slice()),
            ])
            .expect("agent gallery fonts");
        let options = WindowOptions {
            show: true,
            focus: true,
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.), px(800.)),
                cx,
            ))),
            window_min_size: Some(size(px(960.), px(640.))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            window.set_window_title("Agent UI");
            cx.new(|cx| gallery::Gallery::new(window, cx))
        })
        .expect("agent gallery window");
    });
    Ok(())
}
