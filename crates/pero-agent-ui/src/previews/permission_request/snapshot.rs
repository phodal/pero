//! Adapts the Gallery script state into drawable cards.

use crate::components::permission_request::{
    PermissionActionLabel, PermissionAnswer, PermissionArtworkPalette, PermissionHeading,
    PermissionItems, PermissionMetadata, PermissionPanel, PermissionPrompt,
    PermissionRequestSnapshot, PermissionResult, PermissionRow, PermissionRun, PermissionScope,
    permission_artwork_palette,
};
use crate::look::Look;

use super::mark::{Badge, RowIcon, StatusMark, badge_icon, logo, row_icon, status_glyph, tool};
use super::{
    Ask, Civil, DESTRUCTIVE_HINT, Meta, PermissionRequestState, Risk, Run, VerdictKind, allow_text,
    ask, choices, civil_from_ms, describe, preview_limit, preview_total, scope_text, shown_scope,
};

impl PermissionRequestState {
    pub(crate) fn snapshot(&self, look: Look) -> PermissionRequestSnapshot {
        let palette = permission_artwork_palette(look);
        let shown = self.shown();
        let now = civil_from_ms(shown);
        let runs = self
            .runs()
            .iter()
            .map(|run| snapshot_run(run, shown, now, &palette))
            .collect();
        PermissionRequestSnapshot { runs }
    }
}

fn snapshot_run(
    run: &Run,
    shown: i64,
    now: Civil,
    palette: &PermissionArtworkPalette,
) -> PermissionRun {
    let request = ask(run.req);
    let panel = if let Some(decision) = run.decision {
        let at = civil_from_ms(decision.at);
        let until = decision.until.map(civil_from_ms);
        let verdict = describe(request, decision, shown, at, until, now);
        let (kind, color) = match verdict.kind {
            VerdictKind::Allowed => (StatusMark::Allowed, palette.ok),
            VerdictKind::Denied => (StatusMark::Denied, palette.danger),
            VerdictKind::Expired => (StatusMark::Expired, palette.muted),
        };
        PermissionPanel::Resolved(PermissionResult {
            icon: status_glyph(kind, color),
            head: verdict.head,
            action_suffix: format!(" · {}", request.action),
            note: verdict.note,
            button: verdict.button.to_string(),
            drain: verdict.drain,
        })
    } else {
        PermissionPanel::Pending(snapshot_prompt(run, request, palette))
    };
    PermissionRun {
        id: run.id,
        stamp: run.stamp,
        panel,
    }
}

fn snapshot_prompt(
    run: &Run,
    request: &Ask,
    palette: &PermissionArtworkPalette,
) -> PermissionPrompt {
    let detail = if request.target.is_empty() {
        request.model
    } else {
        request.target
    };
    let (badge, label, ink) = match request.risk {
        Risk::Risky => (Badge::Risky, "Risky", palette.warning),
        Risk::Destructive => (Badge::Destructive, "Destructive", palette.danger),
    };
    let heading = PermissionHeading {
        name: request.name.to_string(),
        action: request.action.to_string(),
        title_link: " wants to ".to_string(),
        detail: detail.to_string(),
        risk: request.risk,
        risk_label: label.to_string(),
        avatar: logo(request.avatar, palette.logo, palette.strong),
        tool: tool(request.tool, palette.strong),
        badge: badge_icon(badge, ink),
    };
    let total = preview_total(request);
    let limit = preview_limit();
    let shown = if run.open { total } else { total.min(limit) };
    let rows = (0..shown)
        .map(|index| {
            let (label, meta, icon) = row_at(request, index);
            PermissionRow {
                label,
                meta: match meta {
                    Meta::None => PermissionMetadata::None,
                    Meta::Text(text) => PermissionMetadata::Text(text.to_string()),
                    Meta::Diff { add, del } => PermissionMetadata::Diff { add, del },
                },
                icon: row_icon(icon, palette.row),
            }
        })
        .collect();
    let disclosure = (total > limit).then(|| {
        if run.open {
            "Show less".to_string()
        } else {
            format!("{} more", total - limit)
        }
    });
    let items = PermissionItems {
        heading: request.title.to_string(),
        total,
        rows,
        disclosure,
        expanded: run.open,
    };
    let selected = shown_scope(run.scope, request.risk);
    let answer = PermissionAnswer {
        selected,
        scopes: choices(request.risk)
            .iter()
            .map(|&scope| PermissionScope {
                scope,
                label: scope_text(scope),
            })
            .collect(),
        hint: (request.risk == Risk::Destructive).then(|| DESTRUCTIVE_HINT.to_string()),
        risk: request.risk,
        deny: PermissionActionLabel {
            text: "Deny".to_string(),
            shortcut: "Esc".to_string(),
        },
        allow: PermissionActionLabel {
            text: allow_text(selected),
            shortcut: "\u{21b5}".to_string(),
        },
    };
    PermissionPrompt {
        heading,
        reason: request.reason.to_string(),
        items,
        answer,
    }
}

fn row_at(request: &Ask, index: usize) -> (String, Meta, RowIcon) {
    if index < request.rows.len() {
        let row = &request.rows[index];
        (row.label.to_string(), row.meta, row.icon)
    } else {
        (
            format!("customer{}@example.com", index + 1),
            Meta::None,
            RowIcon::Person,
        )
    }
}
