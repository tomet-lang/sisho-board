//! Rendering for centered confirmation modals.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
};
use sisho_board_core::model::{Model, PendingTrustPrompt};
use sisho_board_core::trust::TrustState;
use sisho_tui::{ConfirmModal, KeyHint, Theme};

fn draw_confirm_modal<'a>(
    f: &mut Frame,
    area: Rect,
    title: &str,
    body_lines: Vec<Line<'a>>,
    actions: &[KeyHint<'_>],
    theme: &Theme,
) {
    ConfirmModal::new(title)
        .body(body_lines)
        .actions(actions)
        .border_color(theme.warning)
        .render(f, area, theme);
}

pub(super) fn draw_trust_confirm_modal(
    f: &mut Frame,
    area: Rect,
    prompt: &PendingTrustPrompt,
    theme: &Theme,
) {
    let (trust_label, trust_color) = match prompt.current_trust {
        TrustState::Allowed => ("Allowed", theme.success),
        TrustState::Untrusted => ("Untrusted", theme.warning),
        TrustState::Denied => ("Denied", theme.error),
    };

    let body_lines = vec![
        Line::from(vec![
            Span::styled("Extension: ", Style::default().fg(theme.muted)),
            Span::styled(
                format!("sisho-{}", prompt.word),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Path: ", Style::default().fg(theme.muted)),
            Span::styled(
                prompt.canonical_path.display().to_string(),
                Style::default().fg(theme.secondary),
            ),
        ]),
        Line::from(vec![
            Span::styled("Current: ", Style::default().fg(theme.muted)),
            Span::styled(trust_label, Style::default().fg(trust_color)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Allowing executes the extension binary for metadata, board panes, and TUI launch.",
            Style::default().fg(theme.muted),
        )),
    ];

    let actions = [
        KeyHint::new("y", "Allow (execute)"),
        KeyHint::new("d", "Deny (block)"),
        KeyHint::new("u", "Untrusted"),
        KeyHint::new("n/Esc", "Cancel"),
    ];

    draw_confirm_modal(
        f,
        area,
        " Confirm Extension Trust ",
        body_lines,
        &actions,
        theme,
    );
}

pub(super) fn draw_fix_confirm_modal(f: &mut Frame, area: Rect, model: &Model, theme: &Theme) {
    let body_lines = vec![
        Line::from(Span::styled(
            "Apply fixes across the project? (writes files)",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("Directory: ", Style::default().fg(theme.muted)),
            Span::styled(
                model.dir.display().to_string(),
                Style::default().fg(theme.secondary),
            ),
        ]),
    ];

    let actions = [
        KeyHint::new("y", "Yes, apply fixes"),
        KeyHint::new("n/Esc", "Cancel"),
    ];

    draw_confirm_modal(
        f,
        area,
        " Confirm Apply Fixes ",
        body_lines,
        &actions,
        theme,
    );
}

pub(super) fn draw_quit_confirm_modal(f: &mut Frame, area: Rect, theme: &Theme) {
    let body_lines = vec![Line::from(Span::styled(
        "Quit sisho-board?",
        Style::default().add_modifier(Modifier::BOLD),
    ))];

    let actions = [
        KeyHint::new("y/Enter", "Yes, quit"),
        KeyHint::new("n/Esc", "Cancel"),
    ];

    draw_confirm_modal(f, area, " Confirm Quit ", body_lines, &actions, theme);
}
