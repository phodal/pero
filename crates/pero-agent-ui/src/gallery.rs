use std::time::Duration;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::activity::{activity_view, ActivityState};
use super::agent_checkpoints::{agent_checkpoints_view, AgentCheckpointsState};
use super::agent_crew::{agent_crew_view, AgentCrewState};
use super::agent_cursors::{agent_cursors_view, AgentCursorsState};
use super::agent_finder::{agent_finder_view, AgentFinderState};
use super::agent_findings::{agent_findings_view, AgentFindingsState};
use super::agent_flame_graph::{agent_flame_graph_view, AgentFlameGraphState};
use super::agent_fleet::{agent_fleet_view, AgentFleetState};
use super::agent_graph::{agent_graph_view, AgentGraphState};
use super::agent_handoff::{agent_handoff_view, AgentHandoffState};
use super::agent_issue_stack::{agent_issue_stack_view, AgentIssueStackState};
use super::agent_ledger::{agent_ledger_view, AgentLedgerState};
use super::agent_loop::{agent_loop_view, AgentLoopState};
use super::agent_metro_map::{agent_metro_map_view, AgentMetroMapState};
use super::agent_monitor::{agent_monitor_view, AgentMonitorState};
use super::agent_org_chart::{agent_org_chart_view, AgentOrgChartState};
use super::agent_overlap_map::{agent_overlap_map_view, AgentOverlapMapState};
use super::agent_overview::{agent_overview_view, AgentOverviewState};
use crate::{components::agent_plan::AgentPlan, previews::agent_plan::AgentPlanState};
use super::agent_queue::{agent_queue_view, AgentQueueState};
use super::agent_router::{agent_router_view, AgentRouterState};
use super::agent_sequence::{agent_sequence_view, AgentSequenceState};
use super::agent_state_machine::{agent_state_machine_view, AgentStateMachineState};
use super::agent_timing::{agent_timing_view, AgentTimingState};
use super::agent_trail::{agent_trail_view, AgentTrailState};
use super::agent_tree::{agent_tree_view, AgentTreeState};
use super::agent_workbench::{agent_workbench_view, AgentWorkbenchState};
use super::approval::{approval_view, ApprovalState};
use super::approval_gates::{approval_gates_view, ApprovalGatesState};
use super::autonomy_dial::{autonomy_dial_view, AutonomyDialState};
use super::away::{away_view, AwayState};
use super::budget::{budget_view, BudgetState};
use super::catalog::CATALOG;
use super::collaboration_stream::{collaboration_stream_view, CollaborationStreamState};
use super::commit_trail::{commit_trail_view, CommitTrailState};
use super::conflict_radar::{conflict_radar_view, ConflictRadarState};
use super::context_compaction::{context_compaction_view, ContextCompactionState};
use super::context_map::{context_map_view, ContextMapState};
use super::context_window::{context_window_view, ContextWindowState};
use super::cost_waterfall::{cost_waterfall_view, CostWaterfallState};
use super::critical_path::{critical_path_view, CriticalPathState};
use crate::components::decision::DecisionCard;
use crate::previews::decision::DecisionState;
use super::decision_table::{decision_table_view, DecisionTableState};
use super::decision_tree::{decision_tree_view, DecisionTreeState};
use super::deep_research_progress::{deep_research_progress_view, DeepResearchProgressState};
use super::delegate_board::{delegate_board_view, DelegateBoardState};
use super::diff_timeline::{diff_timeline_view, DiffTimelineState};
use super::fallback_chain::{fallback_chain_view, FallbackChainState};
use super::fan_out_grid::{fan_out_grid_view, FanOutGridState};
use super::flow_builder::{flow_builder_view, FlowBuilderState};
use super::guardrail_funnel::{guardrail_funnel_view, GuardrailFunnelState};
use super::handoff_relay::{handoff_relay_view, HandoffRelayState};
use super::handoff_swimlanes::{handoff_swimlanes_view, HandoffSwimlanesState};
use super::inbox::{inbox_view, InboxState};
use super::inline_diff::{inline_diff_view, InlineDiffState};
use super::judge_bracket::{judge_bracket_view, JudgeBracketState};
use super::lanes::{lanes_view, LanesDemo};
use crate::look::Look;
use super::latency::{latency_view, LatencyState};
use super::live_session::{live_session_view, LiveSessionState};
use super::memory_graph::{memory_graph_view, MemoryGraphState};
use super::memory_panel::{memory_panel_view, MemoryPanelState};
use super::mission_control::{mission_control_view, MissionControlState};
use super::mission_timeline::{mission_timeline_view, MissionTimelineState};
use super::model_router::{model_router_view, ModelRouterState};
use super::parallel_attempts::{parallel_attempts_view, ParallelAttemptsState};
use crate::{
    components::permission_request::PermissionRequestCard,
    previews::permission_request::PermissionRequestState,
};
use super::petri_net::{petri_net_view, PetriNetState};
use super::plan_vs_actual::{plan_vs_actual_view, PlanVsActualState};
use super::rate_limit_planner::{rate_limit_planner_view, RateLimitPlannerState};
use super::reasoning_summary::{reasoning_summary_view, ReasoningSummaryState};
use super::recap::{recap_view, RecapState};
use super::repo_map::{repo_map_view, RepoMapState};
use crate::{
    components::response_stream::ResponseStream,
    previews::response_stream::ResponseStreamState,
};
use super::review_center::{review_center_view, ReviewCenterState};
use super::root_cause_tree::{root_cause_tree_view, RootCauseTreeState};
use crate::{
    components::run_controls::{RunAction, RunControls, RunControlsEvent},
    previews::run_controls::{KeyEffect, RunControlsState, composer_field},
};
use super::run_inspector::{run_inspector_view, RunInspectorState};
use super::run_window::{run_window_view, RunWindowState};
use crate::{components::running_now::RunningNow, previews::running_now::RunningState};
use super::scheduled_runs::{scheduled_runs_view, ScheduledRunsState};
use super::steering::{steering_view, SteeringState};
use super::timesplit::{timesplit_view, TimeSplitState};
use super::token_flow::{token_flow_view, TokenFlowState};
use super::tool_access_map::{tool_access_map_view, ToolAccessMapState};
use crate::{
    components::tool_call_card::{ToolCallCard, ToolCallEvent},
    previews::tool_call_card::ToolCallCardState,
};
use super::tool_calls_network::{tool_calls_network_view, ToolCallsNetworkState};
use super::trace_waterfall::{trace_waterfall_view, TraceWaterfallState};
use super::transit::{transit_view, TransitState};
use super::voice_session::{voice_session_view, VoiceSessionState};

pub(super) struct Gallery {
    pub(super) selected: usize,
    pub(super) look: Look,
    pub(super) lanes: LanesDemo,
    pub(super) inbox: InboxState,
    pub(super) approval: ApprovalState,
    pub(super) away: AwayState,
    pub(super) time_split: TimeSplitState,
    pub(super) decision: DecisionState,
    pub(super) running: RunningState,
    pub(super) transit: TransitState,
    pub(super) budget: BudgetState,
    pub(super) latency: LatencyState,
    pub(super) activity: ActivityState,
    pub(super) run_window: RunWindowState,
    pub(super) steering: SteeringState,
    pub(super) inline_diff: InlineDiffState,
    pub(super) recap: RecapState,
    pub(super) context_window: ContextWindowState,
    pub(super) agent_checkpoints: AgentCheckpointsState,
    pub(super) agent_crew: AgentCrewState,
    pub(super) agent_cursors: AgentCursorsState,
    pub(super) agent_finder: AgentFinderState,
    pub(super) agent_findings: AgentFindingsState,
    pub(super) agent_flame_graph: AgentFlameGraphState,
    pub(super) agent_fleet: AgentFleetState,
    pub(super) agent_graph: AgentGraphState,
    pub(super) agent_handoff: AgentHandoffState,
    pub(super) agent_issue_stack: AgentIssueStackState,
    pub(super) agent_ledger: AgentLedgerState,
    pub(super) agent_loop: AgentLoopState,
    pub(super) agent_metro_map: AgentMetroMapState,
    pub(super) agent_monitor: AgentMonitorState,
    pub(super) agent_org_chart: AgentOrgChartState,
    pub(super) agent_overlap_map: AgentOverlapMapState,
    pub(super) agent_plan: AgentPlanState,
    pub(super) agent_queue: AgentQueueState,
    pub(super) agent_router: AgentRouterState,
    pub(super) agent_sequence: AgentSequenceState,
    pub(super) agent_state_machine: AgentStateMachineState,
    pub(super) agent_timing: AgentTimingState,
    pub(super) agent_trail: AgentTrailState,
    pub(super) agent_tree: AgentTreeState,
    pub(super) agent_workbench: AgentWorkbenchState,
    pub(super) agent_overview: AgentOverviewState,
    pub(super) approval_gates: ApprovalGatesState,
    pub(super) autonomy_dial: AutonomyDialState,
    pub(super) collaboration_stream: CollaborationStreamState,
    pub(super) commit_trail: CommitTrailState,
    pub(super) conflict_radar: ConflictRadarState,
    pub(super) context_compaction: ContextCompactionState,
    pub(super) context_map: ContextMapState,
    pub(super) cost_waterfall: CostWaterfallState,
    pub(super) critical_path: CriticalPathState,
    pub(super) decision_table: DecisionTableState,
    pub(super) decision_tree: DecisionTreeState,
    pub(super) deep_research_progress: DeepResearchProgressState,
    pub(super) delegate_board: DelegateBoardState,
    pub(super) diff_timeline: DiffTimelineState,
    pub(super) fallback_chain: FallbackChainState,
    pub(super) fan_out_grid: FanOutGridState,
    pub(super) flow_builder: FlowBuilderState,
    pub(super) guardrail_funnel: GuardrailFunnelState,
    pub(super) handoff_relay: HandoffRelayState,
    pub(super) handoff_swimlanes: HandoffSwimlanesState,
    pub(super) judge_bracket: JudgeBracketState,
    pub(super) memory_graph: MemoryGraphState,
    pub(super) memory_panel: MemoryPanelState,
    pub(super) model_router: ModelRouterState,
    pub(super) parallel_attempts: ParallelAttemptsState,
    pub(super) permission_request: PermissionRequestState,
    pub(super) petri_net: PetriNetState,
    pub(super) plan_vs_actual: PlanVsActualState,
    pub(super) rate_limit_planner: RateLimitPlannerState,
    pub(super) reasoning_summary: ReasoningSummaryState,
    pub(super) repo_map: RepoMapState,
    pub(super) response_stream: ResponseStreamState,
    pub(super) review_center: ReviewCenterState,
    pub(super) root_cause_tree: RootCauseTreeState,
    pub(super) run_controls: RunControlsState,
    pub(super) run_controls_input: Entity<InputState>,
    run_controls_hint: &'static str,
    _run_controls_subscription: Subscription,
    pub(super) scheduled_runs: ScheduledRunsState,
    pub(super) token_flow: TokenFlowState,
    pub(super) tool_access_map: ToolAccessMapState,
    pub(super) tool_call_card: ToolCallCardState,
    pub(super) tool_calls_network: ToolCallsNetworkState,
    pub(super) trace_waterfall: TraceWaterfallState,
    pub(super) voice_session: VoiceSessionState,
    pub(super) live_session: LiveSessionState,
    pub(super) mission_control: MissionControlState,
    pub(super) mission_timeline: MissionTimelineState,
    pub(super) run_inspector: RunInspectorState,
}

impl Gallery {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let run_controls = RunControlsState::new();
        let run_controls_hint = run_controls.composer_placeholder();
        let run_controls_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(run_controls_hint));
        let run_controls_subscription = cx.subscribe_in(
            &run_controls_input,
            window,
            |gallery, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter {
                    secondary,
                    shift: false,
                } => {
                    let action = if *secondary {
                        RunAction::Queue
                    } else {
                        RunAction::Steer
                    };
                    gallery.apply_run_action(action, window, cx);
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        );
        let selected = 0;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            if this
                .update(cx, |this, cx| {
                    this.activity.tick();
                    this.lanes.tick();
                    this.inbox.tick();
                    this.time_split.tick();
                    this.running.tick();
                    this.transit.tick();
                    this.budget.tick();
                    this.run_window.tick();
                    this.steering.tick();
                    this.inline_diff.tick();
                    this.recap.tick();
                    this.context_window.tick();
                    this.agent_checkpoints.tick();
                    this.agent_crew.tick();
                    this.agent_cursors.tick();
                    this.agent_finder.tick();
                    this.agent_findings.tick();
                    this.agent_flame_graph.tick();
                    this.agent_fleet.tick();
                    this.agent_graph.tick();
                    this.agent_handoff.tick();
                    this.agent_issue_stack.tick();
                    this.agent_ledger.tick();
                    this.agent_loop.tick();
                    this.agent_metro_map.tick();
                    this.agent_monitor.tick();
                    this.agent_org_chart.tick();
                    this.agent_overlap_map.tick();
                    this.agent_plan.tick();
                    this.agent_queue.tick();
                    this.agent_router.tick();
                    this.agent_sequence.tick();
                    this.agent_state_machine.tick();
                    this.agent_timing.tick();
                    this.agent_trail.tick();
                    this.agent_tree.tick();
                    this.agent_workbench.tick();
                    this.agent_overview.tick();
                    this.approval_gates.tick();
                    this.autonomy_dial.tick();
                    this.away.tick();
                    this.collaboration_stream.tick();
                    this.commit_trail.tick();
                    this.conflict_radar.tick();
                    this.context_compaction.tick();
                    this.context_map.tick();
                    this.cost_waterfall.tick();
                    this.critical_path.tick();
                    this.decision.tick();
                    this.decision_table.tick();
                    this.decision_tree.tick();
                    this.deep_research_progress.tick();
                    this.delegate_board.tick();
                    this.diff_timeline.tick();
                    this.fallback_chain.tick();
                    this.fan_out_grid.tick();
                    this.flow_builder.tick();
                    this.guardrail_funnel.tick();
                    this.handoff_relay.tick();
                    this.handoff_swimlanes.tick();
                    this.judge_bracket.tick();
                    this.latency.tick();
                    this.memory_graph.tick();
                    this.memory_panel.tick();
                    this.model_router.tick();
                    this.parallel_attempts.tick();
                    this.permission_request.tick();
                    this.petri_net.tick();
                    this.plan_vs_actual.tick();
                    this.rate_limit_planner.tick();
                    this.reasoning_summary.tick();
                    this.repo_map.tick();
                    this.response_stream.tick();
                    this.review_center.tick();
                    this.root_cause_tree.tick();
                    this.run_controls.tick();
                    this.scheduled_runs.tick();
                    this.token_flow.tick();
                    this.tool_access_map.tick();
                    this.tool_call_card.tick();
                    this.tool_calls_network.tick();
                    this.trace_waterfall.tick();
                    this.voice_session.tick();
                    this.live_session.tick();
                    this.mission_control.tick();
                    this.mission_timeline.tick();
                    this.run_inspector.tick();
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        })
        .detach();
        Self {
            selected,
            look: Look::Clean,
            lanes: LanesDemo::new(),
            inbox: InboxState::new(),
            approval: ApprovalState::new(),
            away: AwayState::new(),
            time_split: TimeSplitState::new(),
            decision: DecisionState::new(Some(cx.focus_handle())),
            running: RunningState::new(),
            transit: TransitState::new(),
            budget: BudgetState::new(),
            latency: LatencyState::new(),
            activity: ActivityState::new(),
            run_window: RunWindowState::new(),
            steering: SteeringState::new(),
            inline_diff: InlineDiffState::new(),
            recap: RecapState::new(),
            context_window: ContextWindowState::new(),
            agent_checkpoints: AgentCheckpointsState::new(),
            agent_crew: AgentCrewState::new(),
            agent_cursors: AgentCursorsState::new(),
            agent_finder: AgentFinderState::new(),
            agent_findings: AgentFindingsState::new(),
            agent_flame_graph: AgentFlameGraphState::new(),
            agent_fleet: AgentFleetState::new(),
            agent_graph: AgentGraphState::new(),
            agent_handoff: AgentHandoffState::new(),
            agent_issue_stack: AgentIssueStackState::new(),
            agent_ledger: AgentLedgerState::new(),
            agent_loop: AgentLoopState::new(),
            agent_metro_map: AgentMetroMapState::new(),
            agent_monitor: AgentMonitorState::new(),
            agent_org_chart: AgentOrgChartState::new(),
            agent_overlap_map: AgentOverlapMapState::new(),
            agent_plan: AgentPlanState::new(),
            agent_queue: AgentQueueState::new(),
            agent_router: AgentRouterState::new(),
            agent_sequence: AgentSequenceState::new(),
            agent_state_machine: AgentStateMachineState::new(),
            agent_timing: AgentTimingState::new(),
            agent_trail: AgentTrailState::new(),
            agent_tree: AgentTreeState::new(),
            agent_workbench: AgentWorkbenchState::new(),
            agent_overview: AgentOverviewState::new(),
            approval_gates: ApprovalGatesState::new(),
            autonomy_dial: AutonomyDialState::new(),
            collaboration_stream: CollaborationStreamState::new(),
            commit_trail: CommitTrailState::new(),
            conflict_radar: ConflictRadarState::new(),
            context_compaction: ContextCompactionState::new(),
            context_map: ContextMapState::new(),
            cost_waterfall: CostWaterfallState::new(),
            critical_path: CriticalPathState::new(),
            decision_table: DecisionTableState::new(),
            decision_tree: DecisionTreeState::new(),
            deep_research_progress: DeepResearchProgressState::new(),
            delegate_board: DelegateBoardState::new(),
            diff_timeline: DiffTimelineState::new(),
            fallback_chain: FallbackChainState::new(),
            fan_out_grid: FanOutGridState::new(),
            flow_builder: FlowBuilderState::new(),
            guardrail_funnel: GuardrailFunnelState::new(),
            handoff_relay: HandoffRelayState::new(),
            handoff_swimlanes: HandoffSwimlanesState::new(),
            judge_bracket: JudgeBracketState::new(),
            memory_graph: MemoryGraphState::new(),
            memory_panel: MemoryPanelState::new(),
            model_router: ModelRouterState::new(),
            parallel_attempts: ParallelAttemptsState::new(),
            permission_request: PermissionRequestState::new(),
            petri_net: PetriNetState::new(),
            plan_vs_actual: PlanVsActualState::new(),
            rate_limit_planner: RateLimitPlannerState::new(),
            reasoning_summary: ReasoningSummaryState::new(),
            repo_map: RepoMapState::new(),
            response_stream: ResponseStreamState::new(),
            review_center: ReviewCenterState::new(),
            root_cause_tree: RootCauseTreeState::new(),
            run_controls,
            run_controls_input,
            run_controls_hint,
            _run_controls_subscription: run_controls_subscription,
            scheduled_runs: ScheduledRunsState::new(),
            token_flow: TokenFlowState::new(),
            tool_access_map: ToolAccessMapState::new(),
            tool_call_card: ToolCallCardState::new(),
            tool_calls_network: ToolCallsNetworkState::new(),
            trace_waterfall: TraceWaterfallState::new(),
            voice_session: VoiceSessionState::new(),
            live_session: LiveSessionState::new(),
            mission_control: MissionControlState::new(),
            mission_timeline: MissionTimelineState::new(),
            run_inspector: RunInspectorState::new(),
        }
    }

    fn apply_run_action(&mut self, action: RunAction, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self.run_controls_input.read(cx).value();
        if self.run_controls.apply(action, &draft) {
            self.run_controls_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    fn apply_run_controls_event(
        &mut self,
        event: &RunControlsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match *event {
            RunControlsEvent::Press => self.run_controls.nudge(),
            RunControlsEvent::ClickBackground => {
                self.run_controls.nudge();
                self.run_controls.close_menu();
            }
            RunControlsEvent::Key(key) => match self.run_controls.key_down(key) {
                KeyEffect::Bubble => {}
                KeyEffect::Consume => cx.stop_propagation(),
                KeyEffect::Queue => {
                    cx.stop_propagation();
                    self.apply_run_action(RunAction::Queue, window, cx);
                    return;
                }
            },
            RunControlsEvent::ScrollLog(delta) => self.run_controls.on_log_scroll(delta),
            RunControlsEvent::Action(action) => {
                self.apply_run_action(action, window, cx);
                return;
            }
            RunControlsEvent::Dismiss => self.run_controls.dismiss(),
            RunControlsEvent::FocusComposer => {
                self.run_controls_input
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
                return;
            }
            RunControlsEvent::RemoveQueued(id) => self.run_controls.unqueue(id),
            RunControlsEvent::SelectMode(mode) => self.run_controls.set_mode(mode),
            RunControlsEvent::TogglePermissions => self.run_controls.toggle_menu(),
            RunControlsEvent::SelectPermission(permission) => self.run_controls.set_perm(permission),
        }
        cx.notify();
    }

    fn sync_run_controls_placeholder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.run_controls.composer_placeholder();
        if self.run_controls_hint == want {
            return;
        }
        self.run_controls_hint = want;
        self.run_controls_input
            .update(cx, |input, cx| input.set_placeholder(want, window, cx));
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_run_controls_placeholder(window, cx);
        let entry = CATALOG[self.selected];
        let page = rgba(0xf7f7f8ff);
        let sidebar = rgba(0xf4f4f5ff);
        let line = rgba(0x0000000f);
        let ink = rgba(0x111111ff);
        let muted = rgba(0x000000a3);
        let selected_bg = rgba(0x0000000f);

        div()
            .id("agent-gallery")
            .size_full()
            .flex()
            .bg(page)
            .font_family("Inter")
            .text_color(ink)
            .child(
                div()
                    .id("agent-gallery-nav")
                    .w(px(260.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(sidebar)
                    .border_r_1()
                    .border_color(line)
                    .child(
                        div()
                            .px(px(16.))
                            .pt(px(16.))
                            .pb(px(8.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("Components  {}", CATALOG.len())),
                    )
                    .child(
                        div()
                            .id("agent-gallery-list")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(8.))
                            .pb(px(12.))
                            .children(CATALOG.iter().enumerate().map(|(index, item)| {
                                let on = index == self.selected;
                                div()
                                    .id(format!("agent-nav-{}", item.slug))
                                    .h(px(32.))
                                    .px(px(8.))
                                    .rounded(px(8.))
                                    .flex()
                                    .items_center()
                                    .text_size(px(13.))
                                    .text_color(if on { ink } else { muted })
                                    .font_weight(if on {
                                        FontWeight::MEDIUM
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .bg(if on { selected_bg } else { rgba(0x00000000) })
                                    .cursor_pointer()
                                    .when(!on, |el| el.hover(|el| el.bg(rgba(0x0000000a))))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected = index;
                                        cx.notify();
                                    }))
                                    .child(item.name)
                                    .when(item.drawn, |el| {
                                        el.child(
                                            div()
                                                .ml(px(6.))
                                                .size(px(5.))
                                                .rounded(px(3.))
                                                .bg(rgba(0x1e8a4fff)),
                                        )
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.stage_header(entry, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .id("agent-gallery-stage")
                            .overflow_y_scroll()
                            .p(px(32.))
                            .child(self.preview(entry, cx)),
                    ),
            )
    }
}

impl Gallery {
    fn preview(&self, entry: super::catalog::Entry, cx: &mut Context<Self>) -> AnyElement {
        match entry.slug {
            "agent-lanes" => lanes_view(
                self,
                Some(|gallery, task, window, cx| {
                    gallery.lanes.show_details(task, window, cx);
                    cx.notify();
                }),
                cx,
            ),
            "agent-inbox" => inbox_view(self, cx),
            "approval-card" => approval_view(self, cx),
            "away-summary" => away_view(self, cx),
            "agent-time-split" => timesplit_view(self, cx),
            "decision-card" => self.decision.frame(
                self.look,
                DecisionCard::new(self.decision.snapshot(), self.look)
                    .on_event(cx.listener(|gallery, event, _, cx| {
                        gallery.decision.apply(event);
                        cx.notify();
                    })),
            ),
            "running-now" => {
                RunningNow::new(self.running.snapshot(self.look, cx.reduce_motion()), self.look)
                    .on_event(cx.listener(|gallery, event, _, cx| {
                        gallery.running.apply(event);
                        cx.notify();
                    }))
                    .into_any_element()
            }
            "run-transit" => transit_view(self, cx),
            "token-budget" => budget_view(self, cx),
            "latency-range" => latency_view(self, cx),
            "tool-activity" => activity_view(self, cx),
            "run-window" => run_window_view(&self.run_window, self.look, cx),
            "agent-steering" => steering_view(&self.steering, self.look, cx),
            "inline-diff" => inline_diff_view(&self.inline_diff, self.look, cx),
            "agent-recap" => recap_view(&self.recap, self.look, cx),
            "context-window" => context_window_view(&self.context_window, self.look, cx),
            "agent-checkpoints" => agent_checkpoints_view(&self.agent_checkpoints, self.look, cx),
            "agent-crew" => agent_crew_view(&self.agent_crew, self.look, cx),
            "agent-cursors" => agent_cursors_view(&self.agent_cursors, self.look, cx),
            "agent-finder" => agent_finder_view(&self.agent_finder, self.look, cx),
            "agent-findings" => agent_findings_view(&self.agent_findings, self.look, cx),
            "agent-flame-graph" => agent_flame_graph_view(&self.agent_flame_graph, self.look, cx),
            "agent-fleet" => agent_fleet_view(&self.agent_fleet, self.look, cx),
            "agent-graph" => agent_graph_view(&self.agent_graph, self.look, cx),
            "agent-handoff" => agent_handoff_view(&self.agent_handoff, self.look, cx),
            "agent-issue-stack" => agent_issue_stack_view(&self.agent_issue_stack, self.look, cx),
            "agent-ledger" => agent_ledger_view(&self.agent_ledger, self.look, cx),
            "agent-loop" => agent_loop_view(&self.agent_loop, self.look, cx),
            "agent-metro-map" => agent_metro_map_view(&self.agent_metro_map, self.look, cx),
            "agent-monitor" => agent_monitor_view(&self.agent_monitor, self.look, cx),
            "agent-org-chart" => agent_org_chart_view(&self.agent_org_chart, self.look, cx),
            "agent-overlap-map" => agent_overlap_map_view(&self.agent_overlap_map, self.look, cx),
            "agent-plan" => AgentPlan::new(self.agent_plan.snapshot(self.look), self.look)
                .on_event(cx.listener(|gallery, event, _, cx| {
                    gallery.agent_plan.apply(event, gallery.look);
                    cx.notify();
                }))
                .into_any_element(),
            "agent-queue" => agent_queue_view(&self.agent_queue, self.look, cx),
            "agent-router" => agent_router_view(&self.agent_router, self.look, cx),
            "agent-sequence" => agent_sequence_view(&self.agent_sequence, self.look, cx),
            "agent-state-machine" => {
                agent_state_machine_view(&self.agent_state_machine, self.look, cx)
            }
            "agent-timing" => agent_timing_view(&self.agent_timing, self.look, cx),
            "agent-trail" => agent_trail_view(&self.agent_trail, self.look, cx),
            "agent-tree" => agent_tree_view(&self.agent_tree, self.look, cx),
            "agent-workbench" => agent_workbench_view(&self.agent_workbench, self.look, cx),
            "agent-overview" => agent_overview_view(&self.agent_overview, self.look, cx),
            "approval-gates" => approval_gates_view(&self.approval_gates, self.look, cx),
            "autonomy-dial" => autonomy_dial_view(&self.autonomy_dial, self.look, cx),
            "collaboration-stream" => {
                collaboration_stream_view(&self.collaboration_stream, self.look, cx)
            }
            "commit-trail" => commit_trail_view(&self.commit_trail, self.look, cx),
            "conflict-radar" => conflict_radar_view(&self.conflict_radar, self.look, cx),
            "context-compaction" => {
                context_compaction_view(&self.context_compaction, self.look, cx)
            }
            "context-map" => context_map_view(&self.context_map, self.look, cx),
            "cost-waterfall" => cost_waterfall_view(&self.cost_waterfall, self.look, cx),
            "critical-path" => critical_path_view(&self.critical_path, self.look, cx),
            "decision-table" => decision_table_view(&self.decision_table, self.look, cx),
            "decision-tree" => decision_tree_view(&self.decision_tree, self.look, cx),
            "deep-research-progress" => {
                deep_research_progress_view(&self.deep_research_progress, self.look, cx)
            }
            "delegate-board" => delegate_board_view(&self.delegate_board, self.look, cx),
            "diff-timeline" => diff_timeline_view(&self.diff_timeline, self.look, cx),
            "fallback-chain" => fallback_chain_view(&self.fallback_chain, self.look, cx),
            "fan-out-grid" => fan_out_grid_view(&self.fan_out_grid, self.look, cx),
            "flow-builder" => flow_builder_view(&self.flow_builder, self.look, cx),
            "guardrail-funnel" => guardrail_funnel_view(&self.guardrail_funnel, self.look, cx),
            "handoff-relay" => handoff_relay_view(&self.handoff_relay, self.look, cx),
            "handoff-swimlanes" => handoff_swimlanes_view(&self.handoff_swimlanes, self.look, cx),
            "judge-bracket" => judge_bracket_view(&self.judge_bracket, self.look, cx),
            "memory-graph" => memory_graph_view(&self.memory_graph, self.look, cx),
            "memory-panel" => memory_panel_view(&self.memory_panel, self.look, cx),
            "model-router" => model_router_view(&self.model_router, self.look, cx),
            "parallel-attempts" => parallel_attempts_view(&self.parallel_attempts, self.look, cx),
            "permission-request" => {
                PermissionRequestCard::new(self.permission_request.snapshot(self.look), self.look)
                    .on_event(cx.listener(|gallery, event, _, cx| {
                        gallery.permission_request.apply(event);
                        cx.notify();
                    }))
                    .into_any_element()
            }
            "petri-net" => petri_net_view(&self.petri_net, self.look, cx),
            "plan-vs-actual" => plan_vs_actual_view(&self.plan_vs_actual, self.look, cx),
            "rate-limit-planner" => {
                rate_limit_planner_view(&self.rate_limit_planner, self.look, cx)
            }
            "reasoning-summary" => reasoning_summary_view(&self.reasoning_summary, self.look, cx),
            "repo-map" => repo_map_view(&self.repo_map, self.look, cx),
            "response-stream" => {
                ResponseStream::new(self.response_stream.snapshot(self.look), self.look)
                    .on_event(cx.listener(|gallery, event, _, cx| {
                        gallery.response_stream.apply(event);
                        cx.notify();
                    }))
                    .into_any_element()
            }
            "review-center" => review_center_view(&self.review_center, self.look, cx),
            "root-cause-tree" => root_cause_tree_view(&self.root_cause_tree, self.look, cx),
            "run-controls" => {
                let field = composer_field(&self.run_controls_input, self.look);
                let has_draft = !self.run_controls_input.read(cx).value().trim().is_empty();
                RunControls::new(self.run_controls.snapshot(field, has_draft), self.look)
                    .on_event(cx.listener(|gallery, event, window, cx| {
                        gallery.apply_run_controls_event(event, window, cx);
                    }))
                    .into_any_element()
            }
            "scheduled-runs" => scheduled_runs_view(&self.scheduled_runs, self.look, cx),
            "token-flow" => token_flow_view(&self.token_flow, self.look, cx),
            "tool-access-map" => tool_access_map_view(&self.tool_access_map, self.look, cx),
            "tool-call-card" => ToolCallCard::new(self.tool_call_card.snapshot(), self.look)
                .on_event(cx.listener(|gallery, event, _, cx| {
                    gallery.tool_call_card.apply(event);
                    if let ToolCallEvent::Copy { text, .. } = event {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    }
                    cx.notify();
                }))
                .into_any_element(),
            "tool-calls-network" => {
                tool_calls_network_view(&self.tool_calls_network, self.look, cx)
            }
            "trace-waterfall" => trace_waterfall_view(&self.trace_waterfall, self.look, cx),
            "voice-session" => voice_session_view(&self.voice_session, self.look, cx),
            "live-session" => live_session_view(&self.live_session, self.look, cx),
            "mission-control" => mission_control_view(&self.mission_control, self.look, cx),
            "mission-timeline" => mission_timeline_view(&self.mission_timeline, self.look, cx),
            "run-inspector" => run_inspector_view(&self.run_inspector, self.look, cx),
            _ => self.pending(entry),
        }
    }

    fn stage_header(
        &self,
        entry: super::catalog::Entry,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let look = self.look;
        div()
            .flex_shrink_0()
            .px(px(32.))
            .pt(px(20.))
            .pb(px(8.))
            .flex()
            .items_end()
            .gap(px(16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(0x111111ff))
                            .child(entry.name),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .text_size(px(13.))
                            .text_color(rgba(0x000000a3))
                            .whitespace_normal()
                            .child(entry.description),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(4.))
                    .p(px(2.))
                    .rounded(px(8.))
                    .bg(rgba(0x0f000000))
                    .child(self.look_button("Clean", Look::Clean, look, cx))
                    .child(self.look_button("Default", Look::Default, look, cx)),
            )
    }

    fn look_button(
        &self,
        label: &'static str,
        value: Look,
        current: Look,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let on = value == current;
        div()
            .id(format!("agent-look-{label}"))
            .px(px(10.))
            .h(px(28.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .bg(if on {
                rgba(0xffffffff)
            } else {
                rgba(0x00000000)
            })
            .text_color(if on {
                rgba(0x111111ff)
            } else {
                rgba(0x000000a3)
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.look = value;
                cx.notify();
            }))
            .child(label)
    }

    fn pending(&self, entry: super::catalog::Entry) -> AnyElement {
        div()
            .w(px(760.))
            .p(px(24.))
            .rounded(px(10.))
            .bg(rgba(0xffffffff))
            .shadow(vec![BoxShadow::new(
                px(0.),
                px(1.),
                rgba(0x14000000).into(),
            )
            .blur_radius(px(2.))])
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(entry.name),
            )
            .child(
                div()
                    .mt(px(8.))
                    .text_size(px(13.))
                    .text_color(rgba(0x000000a3))
                    .whitespace_normal()
                    .child("This Agents preview is not drawn yet."),
            )
            .into_any_element()
    }
}
