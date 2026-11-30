use std::collections::BTreeMap;
use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use sisho_board_core::LayoutEditorState;
use sisho_board_core::config::{BoardConfig, BoardView, PaneId, PaneSlot};
use sisho_board_core::model::{
    ExtensionItem, FocusedPane, Model, PendingTrustPrompt, PreviewSource, StepSlot, ToolStatus,
};
use sisho_board_core::tools::{Verdict, Version};
use sisho_board_core::trust::TrustState;
use sisho_board_health::{HealthReport, PillarMetric};
use sisho_board_run::{Outcome, Status};
use sisho_board_sdk::{BoardGauge, BoardItem, BoardPane, BoardStatus};
use sisho_sdk::{Capabilities, ExtensionInfo};

use crate::ui;

fn sample_pillar(key: &str, name: &str, percent: u8, detail: &str) -> PillarMetric {
    PillarMetric {
        key: key.to_string(),
        name: name.to_string(),
        passed: percent as usize,
        total: 100,
        percent,
        status: sisho_board_health::status_for_percent(percent),
        value_summary: format!("{percent}%"),
        detail: detail.to_string(),
    }
}

fn sample_health_report() -> HealthReport {
    HealthReport {
        overall_percent: 92,
        tomet_coverage: sample_pillar(
            "tomet_coverage",
            "Tomet Coverage",
            100,
            "All Markdown files are generated artifacts or migrated to Tomet (.tmt).",
        ),
        id_coverage: sample_pillar(
            "id_coverage",
            "::id Declaration",
            80,
            "Documents missing ::id(...):\n  - tmtroot/draft.tmt",
        ),
        kind_coverage: sample_pillar(
            "kind_coverage",
            "::kind & Blueprint",
            90,
            "Documents missing ::kind(...):\n  - tmtroot/draft.tmt",
        ),
        link_health: sample_pillar("link_health", "Link Health", 100, "No broken links found."),
        governance: sample_pillar(
            "governance",
            "Writ & Catasto Governance",
            100,
            "All 4 rules guarded.",
        ),
        cleanliness: sample_pillar(
            "cleanliness",
            "Cleanliness & Freshness",
            80,
            "Documents containing @draft (1):\n  - tmtroot/draft.tmt",
        ),
    }
}

fn create_mock_model() -> Model {
    let (sender, receiver) = std::sync::mpsc::channel();
    let outcomes = vec![
        Outcome {
            name: "tomet check".to_string(),
            command_line: "tomet check .".to_string(),
            status: Status::Passed,
            stdout: "all passed\nline 2\nline 3\nline 4\nline 5\n".to_string(),
            stderr: String::new(),
            duration: std::time::Duration::from_millis(15),
        },
        Outcome {
            name: "twrit check".to_string(),
            command_line: "twrit check .".to_string(),
            status: Status::Failed { code: 1 },
            stdout: String::new(),
            stderr: "rule error in spec\n".to_string(),
            duration: std::time::Duration::from_millis(90),
        },
    ];
    let check_slots = outcomes.iter().cloned().map(StepSlot::Done).collect();

    let mut desk = ExtensionItem::new("desk", PathBuf::from("/path/to/sisho-desk"), true, None);
    desk.trust = TrustState::Allowed;
    desk.info = Some(ExtensionInfo::new(
        "desk",
        "0.2.0",
        "Interactive desk for Tomet",
    ));

    let untrusted = ExtensionItem::new(
        "experimental",
        PathBuf::from("/path/to/sisho-experimental"),
        true,
        None,
    );

    Model {
        dir: PathBuf::from("."),
        sisho_program: PathBuf::from("sisho"),
        board_config_path: None,
        board_config: BoardConfig::new(),
        tools: vec![
            ToolStatus {
                name: "tomet",
                version: Some("0.5.0".to_string()),
                verdict: Verdict::Fine(Version::new(0, 5, 0)),
            },
            ToolStatus {
                name: "twrit",
                version: Some("0.4.0".to_string()),
                verdict: Verdict::Fine(Version::new(0, 4, 0)),
            },
            ToolStatus {
                name: "catasto",
                version: None,
                verdict: Verdict::Unreported {
                    needs: Version::new(0, 1, 0),
                },
            },
        ],
        extensions: vec![desk, untrusted],
        check_slots,
        check_outcomes: outcomes,
        links_report: None,
        health_report: Some(sample_health_report()),
        selected_extension: 0,
        selected_step: 0,
        selected_health_pillar: 0,
        selected_broken_link: 0,
        selected_ext_item: 0,
        selected_standalone_ext_items: BTreeMap::new(),
        preview_scroll: 0,
        focused_pane: FocusedPane::default(),
        pane_active: false,
        preview_source: PreviewSource::default(),
        confirm_fix: false,
        confirm_quit: false,
        pending_trust: None,
        is_launcher_open: false,
        launcher_selected: 0,
        layout_editor: LayoutEditorState::default(),
        message: None,
        is_checking: false,
        is_checking_links: false,
        is_checking_health: false,
        is_fixing: false,
        tick: 0,
        sender,
        receiver,
    }
}

#[test]
fn renders_normal_board_and_trust_badges() {
    let backend = TestBackend::new(110, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let model = create_mock_model();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("sisho-board · Project Status"), "{view}");
    assert!(view.contains("Tools & Extensions"), "{view}");
    assert!(view.contains("tomet: 0.5.0 (fine)"), "{view}");
    assert!(view.contains("✓ desk v0.2.0 [allowed]"), "{view}");
    assert!(view.contains("Interactive desk for Tomet"), "{view}");
    assert!(
        view.contains("? experimental [untrusted: a/Enter]"),
        "{view}"
    );
    assert!(view.contains("Integrity & Checks"), "{view}");
    assert!(view.contains("Vault Readiness & Health"), "{view}");
    assert!(
        view.contains("[█████████░]  92% Overall Readiness"),
        "{view}"
    );
    assert!(view.contains("✓ Tomet Coverage: 100%"), "{view}");
    assert!(view.contains("! ::id Declaration: 80%"), "{view}");
    assert!(view.contains("tomet check"), "{view}");
    assert!(view.contains("[←↑↓→] Select Pane"), "{view}");
    assert!(view.contains("[Enter] Explore"), "{view}");
    assert!(view.contains("[Tab] View"), "{view}");
    assert!(view.contains("[x] Launch"), "{view}");
    assert!(!view.contains("[d] Desk"), "{view}");
    assert!(
        view.contains("Readiness 92% · 2 extensions · 0 broken links"),
        "{view}"
    );
}

#[test]
fn renders_focused_health_card_and_pillar_detail_in_preview() {
    let backend = TestBackend::new(110, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.focused_pane = FocusedPane::Health;
    model.preview_source = PreviewSource::HealthPillar;
    model.selected_health_pillar = 1; // ::id Declaration

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Vault Readiness & Health"), "{view}");
    assert!(view.contains("> ! ::id Declaration: 80%"), "{view}");
    assert!(view.contains("Pillar: ::id Declaration — 80%"), "{view}");
    assert!(view.contains("Documents missing ::id(...):"), "{view}");
    assert!(view.contains("- tmtroot/draft.tmt"), "{view}");
    assert!(view.contains("[←↑↓→] Select Pane"), "{view}");
}

#[test]
fn renders_extension_board_pane_with_gauge_and_detail_preview() {
    let backend = TestBackend::new(110, 40);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.extensions[0].board_pane = Some(
        BoardPane::new("Readiness & Quality")
            .with_gauge(BoardGauge::new("Overall Score", 90))
            .add_item(
                BoardItem::new("Metadata Coverage", "95% (38/40)")
                    .with_status(BoardStatus::Pass)
                    .with_detail("Missing id in:\n- docs/draft1.tmt\n- docs/draft2.tmt"),
            )
            .add_item(BoardItem::new("Stale Drafts", "2 files").with_status(BoardStatus::Warn)),
    );
    model.focused_pane = FocusedPane::ExtensionPanes;
    model.preview_source = PreviewSource::ExtensionItem;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Readiness & Quality (sisho-desk)"), "{view}");
    assert!(view.contains("[█████████░]  90% Overall Score"), "{view}");
    assert!(
        view.contains("> ✓ Metadata Coverage: 95% (38/40)"),
        "{view}"
    );
    assert!(view.contains("! Stale Drafts: 2 files"), "{view}");
    assert!(view.contains("Missing id in:"), "{view}");
    assert!(view.contains("- docs/draft1.tmt"), "{view}");
    assert!(view.contains("[←↑↓→] Select Pane"), "{view}");
}

#[test]
fn renders_extensions_pane_focus_and_toggle_action_hint() {
    let backend = TestBackend::new(110, 32);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.focused_pane = FocusedPane::Extensions;
    model.pane_active = true;
    model.selected_extension = 1;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Tools & Extensions [ACTIVE]"), "{view}");
    assert!(view.contains("[Esc] Panes"), "{view}");
    assert!(view.contains("[a/Enter]"), "{view}");
    assert!(view.contains("Change Trust"), "{view}");
    assert!(
        view.contains("> ? experimental [untrusted: a/Enter]"),
        "{view}"
    );
}

#[test]
fn renders_pending_trust_confirmation_prompt() {
    let backend = TestBackend::new(110, 32);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.focused_pane = FocusedPane::Extensions;
    model.selected_extension = 1;
    model.pending_trust = Some(PendingTrustPrompt {
        word: "experimental".to_string(),
        canonical_path: PathBuf::from("/real/bin/sisho-experimental"),
        current_trust: TrustState::Untrusted,
    });

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Confirm Extension Trust"), "{view}");
    assert!(view.contains("Extension: sisho-experimental"), "{view}");
    assert!(view.contains("Current: Untrusted"), "{view}");
    assert!(
        view.contains("Trust for 'sisho-experimental' (/real/bin/sisho-experimental):"),
        "{view}"
    );
    assert!(
        view.contains("[y] Allow (execute) · [d] Deny (block) · [u] Untrusted · [n/Esc] Cancel"),
        "{view}"
    );
    assert!(view.contains("[y] Allow (execute)"), "{view}");
    assert!(view.contains("[d] Deny (block)"), "{view}");
    assert!(view.contains("[u] Untrusted"), "{view}");
    assert!(view.contains("[n/Esc] Cancel"), "{view}");
}

#[test]
fn renders_confirm_fix_prompt() {
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.confirm_fix = true;
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Confirm Apply Fixes"), "{view}");
    assert!(view.contains("Directory: ."), "{view}");
    assert!(
        view.contains("Apply fixes across the project? (writes files)"),
        "{view}"
    );
    assert!(view.contains("[y] Yes, apply fixes"), "{view}");
    assert!(view.contains("[n/Esc] Cancel"), "{view}");
}

#[test]
fn renders_confirm_quit_modal() {
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.confirm_quit = true;
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Confirm Quit"), "{view}");
    assert!(view.contains("Quit sisho-board?"), "{view}");
    assert!(
        view.contains("[y/Enter] Yes, quit · [n/Esc] Cancel"),
        "{view}"
    );
}

#[test]
fn renders_broken_links_list() {
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.links_report = Some(sisho_board_health::links::Report {
        files_scanned: 10,
        links_checked: 42,
        broken: vec![sisho_board_health::links::BrokenLink {
            source: PathBuf::from("docs/intro.tmt"),
            target: "missing.tmt".to_string(),
            at: Some(sisho_board_health::links::Position {
                line: 15,
                column: 1,
            }),
        }],
        unreadable: Vec::new(),
    });
    model.focused_pane = FocusedPane::BrokenLinks;
    model.pane_active = true;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("Broken Links (1/1) [ACTIVE]"), "{view}");
    assert!(view.contains("docs/intro.tmt:15 -> missing.tmt"), "{view}");
    assert!(view.contains("[Enter/e]"), "{view}");
    assert!(view.contains("Edit"), "{view}");
}

#[test]
fn renders_footer_status_variants_and_theme_borders() {
    let theme = sisho_tui::Theme::sisho();

    let mut model = create_mock_model();
    model.message = Some("Trust change cancelled.".to_string());
    let backend = TestBackend::new(110, 32);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let buf = terminal.backend().buffer().clone();
    let view = terminal.backend().to_string();
    assert!(view.contains("ℹ Trust change cancelled."), "{view}");
    // Header border uses unfocused border style; top-left of left column (Tools & Extensions) is unfocused when Checks is focused.
    assert_eq!(buf[(0, 0)].fg, theme.border_unfocused);
    assert_eq!(buf[(0, 3)].fg, theme.border_unfocused);

    model.message = Some("Fixes applied. Run check to verify.".to_string());
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let view = terminal.backend().to_string();
    assert!(
        view.contains("✓ Fixes applied. Run check to verify."),
        "{view}"
    );

    model.message = Some("Checks completed.".to_string());
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let view = terminal.backend().to_string();
    // Mock model has a failed step ("twrit check"), so completion maps to error status.
    assert!(view.contains("! Checks completed."), "{view}");

    model.check_outcomes.pop();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let view = terminal.backend().to_string();
    assert!(view.contains("✓ Checks completed."), "{view}");
}

#[test]
fn renders_launcher_modal_with_tui_and_untrusted_extensions() {
    let backend = TestBackend::new(110, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.extensions[0].info = Some(
        ExtensionInfo::new("desk", "0.2.0", "Interactive desk for Tomet")
            .with_capabilities(Capabilities::new().with_tui(true)),
    );
    model.open_launcher();

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("TUI Extensions"), "{view}");
    assert!(view.contains("Directory: ."), "{view}");
    assert!(view.contains("> ✓ desk v0.2.0 [allowed]"), "{view}");
    assert!(view.contains("Interactive desk for Tomet"), "{view}");
    assert!(view.contains("/path/to/sisho-desk"), "{view}");
    assert!(view.contains("? experimental [untrusted]"), "{view}");
    assert!(view.contains("/path/to/sisho-experimental"), "{view}");
    assert!(
        view.contains("[j/k] Move · [Enter] Launch · [a] Change Trust · [Esc/x] Close"),
        "{view}"
    );

    // Trust confirmation prompt renders on top of the launcher and in the footer when triggered from the launcher.
    model.move_launcher_selection_down();
    model.request_launcher_trust_prompt();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let trust_view = terminal.backend().to_string();
    assert!(trust_view.contains("TUI Extensions"), "{trust_view}");
    assert!(
        trust_view.contains("Confirm Extension Trust"),
        "{trust_view}"
    );
    assert!(
        trust_view.contains("Trust for 'sisho-experimental'"),
        "{trust_view}"
    );
    assert!(
        trust_view.contains("[y] Allow (execute) · [d] Deny (block)"),
        "{trust_view}"
    );
}

#[test]
fn renders_launcher_modal_empty_state() {
    let backend = TestBackend::new(110, 32);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.extensions.clear();
    model.open_launcher();

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("TUI Extensions"), "{view}");
    assert!(
        view.contains("No launchable TUI extensions found."),
        "{view}"
    );
    assert!(view.contains("[Esc/x] Close"), "{view}");
}

#[test]
fn renders_header_view_tabs_and_switch_hint_when_multiple_views() {
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.board_config.views.push(BoardView {
        name: "Writing".to_string(),
        left_ratio: 50,
        left: vec![PaneSlot::new(PaneId::Health, 100)],
        right: vec![PaneSlot::new(PaneId::OutputPreview, 100)],
    });
    model.select_view(1);

    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let view = terminal.backend().to_string();
    assert!(view.contains("[1] Overview"), "{view}");
    assert!(view.contains("[2] Writing"), "{view}");
    assert!(view.contains("[v] Layout"), "{view}");
    assert!(view.contains("[Tab/1-9] View"), "{view}");
    // Writing view only shows Health and OutputPreview, not Tools & Extensions or Broken Links.
    assert!(view.contains("Vault Readiness & Health"), "{view}");
    assert!(view.contains("Step Output Preview"), "{view}");
    assert!(!view.contains("Tools & Extensions"), "{view}");
    assert!(!view.contains("Broken Links"), "{view}");
}

#[test]
fn renders_single_column_collapse_and_empty_view_message() {
    let backend = TestBackend::new(100, 24);
    let mut terminal = Terminal::new(backend).unwrap();

    // Only left column populated -> takes 100% width, right column omitted
    let mut model = create_mock_model();
    model.board_config.views = vec![BoardView {
        name: "Checks Only".to_string(),
        left_ratio: 30,
        left: vec![PaneSlot::new(PaneId::Checks, 100)],
        right: Vec::new(),
    }];
    model.ensure_focus_visible();

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let single_col = terminal.backend().to_string();
    assert!(single_col.contains("Integrity & Checks"), "{single_col}");
    assert!(!single_col.contains("Tools & Extensions"), "{single_col}");
    // Full width border reaches column 99
    let buf = terminal.backend().buffer().clone();
    assert_eq!(buf[(99, 3)].symbol(), "┐");

    // Empty view -> helpful prompt
    model.board_config.views = vec![BoardView {
        name: "Blank".to_string(),
        left_ratio: 45,
        left: Vec::new(),
        right: Vec::new(),
    }];
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let empty_view = terminal.backend().to_string();
    assert!(
        empty_view.contains("This view has no panes. Press [v] to customize layout."),
        "{empty_view}"
    );
}

#[test]
fn renders_standalone_extension_pane_and_fallback_states() {
    let backend = TestBackend::new(120, 32);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    let mut history =
        ExtensionItem::new("history", PathBuf::from("/bin/sisho-history"), true, None);
    history.trust = TrustState::Allowed;
    history.board_pane = Some(
        BoardPane::new("Recent Activity")
            .with_gauge(BoardGauge::new("Freshness", 80))
            .with_summary("Last 7 days")
            .add_item(
                BoardItem::new("Today", "4 commits")
                    .with_status(BoardStatus::Pass)
                    .with_detail("Detailed today log"),
            )
            .add_item(BoardItem::new("Yesterday", "2 commits").with_status(BoardStatus::Info)),
    );
    model.extensions.push(history);

    model.board_config.views = vec![BoardView {
        name: "Extensions".to_string(),
        left_ratio: 50,
        left: vec![
            PaneSlot::new(PaneId::Extension("history".to_string()), 50),
            PaneSlot::new(PaneId::Extension("experimental".to_string()), 25),
            PaneSlot::new(PaneId::Extension("missing".to_string()), 25),
        ],
        right: vec![PaneSlot::new(PaneId::OutputPreview, 100)],
    }];
    model.ensure_focus_visible();

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let view = terminal.backend().to_string();

    assert!(view.contains("Recent Activity (sisho-history)"), "{view}");
    assert!(view.contains("[████████░░]  80% Freshness"), "{view}");
    assert!(view.contains("Last 7 days"), "{view}");
    assert!(view.contains("> ✓ Today: 4 commits"), "{view}");
    assert!(view.contains("• Yesterday: 2 commits"), "{view}");
    assert!(view.contains("Detailed today log"), "{view}");
    assert!(view.contains("[←↑↓→] Select Pane"), "{view}");

    // Fallback states for untrusted & missing extension panes
    assert!(view.contains("Ext: experimental [untrusted]"), "{view}");
    assert!(view.contains("sisho-experimental is untrusted"), "{view}");
    assert!(view.contains("Ext: missing"), "{view}");
    assert!(
        view.contains("Extension 'sisho-missing' not found on PATH."),
        "{view}"
    );
}

#[test]
fn renders_layout_editor_modal_columns_ratio_weights_and_footer_hints() {
    let backend = TestBackend::new(140, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    let mut history =
        ExtensionItem::new("history", PathBuf::from("/bin/sisho-history"), true, None);
    history.trust = TrustState::Allowed;
    history.board_pane = Some(BoardPane::new("History"));
    model.extensions.push(history);

    model.open_layout_editor();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let left_view = terminal.backend().to_string();
    assert!(left_view.contains("Board Layout Editor"), "{left_view}");
    assert!(left_view.contains("View 1/1: Overview"), "{left_view}");
    assert!(left_view.contains("Left 45% | Right 55%"), "{left_view}");
    assert!(left_view.contains("Left Column"), "{left_view}");
    assert!(left_view.contains("Right Column"), "{left_view}");
    assert!(left_view.contains("Available"), "{left_view}");
    assert!(left_view.contains("> Tools & Extensions"), "{left_view}");
    assert!(left_view.contains("w:55 (55%)"), "{left_view}");
    assert!(left_view.contains("Ext: history [ext]"), "{left_view}");
    assert!(left_view.contains("[←↑↓→] Cursor"), "{left_view}");
    assert!(left_view.contains("[Space/Enter] Grab"), "{left_view}");
    assert!(left_view.contains("[+/-] Size"), "{left_view}");
    assert!(left_view.contains("[Del] Hide"), "{left_view}");
    assert!(left_view.contains("[Esc/v] Close"), "{left_view}");
    assert!(
        left_view.contains("Layout Editor: Overview (Left)"),
        "{left_view}"
    );

    // Grabbing highlights the pane with » and [MOVING] and updates footer hints
    model.toggle_grab();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let grabbed_view = terminal.backend().to_string();
    assert!(
        grabbed_view.contains("» [MOVING] Tools & Extensions"),
        "{grabbed_view}"
    );
    assert!(grabbed_view.contains("[←↑↓→] Move Pane"), "{grabbed_view}");
    assert!(
        grabbed_view.contains("[Space/Enter] Drop"),
        "{grabbed_view}"
    );
    assert!(grabbed_view.contains("[Esc] Release"), "{grabbed_view}");
    assert!(
        grabbed_view.contains("Moving pane: use arrow keys to position, Space/Enter to drop."),
        "{grabbed_view}"
    );

    // Drop and move to Available column -> footer hints adapt
    model.cancel_grab();
    model.move_column_right();
    model.move_column_right();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();

    let avail_view = terminal.backend().to_string();
    assert!(avail_view.contains("> Ext: history [ext]"), "{avail_view}");
    assert!(avail_view.contains("[←↑↓→] Cursor"), "{avail_view}");
    assert!(
        avail_view.contains("[Space/Enter] Add & Grab"),
        "{avail_view}"
    );
    assert!(
        avail_view.contains("Layout Editor: Overview (Available)"),
        "{avail_view}"
    );
}

#[test]
fn renders_layout_editor_rename_input_and_confirm_banners() {
    let backend = TestBackend::new(130, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.add_view();
    model.open_layout_editor();

    // Rename mode
    model.start_rename_view();
    model.layout_editor.rename_buffer = Some("Writing".to_string());
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let rename_view = terminal.backend().to_string();
    assert!(
        rename_view.contains("Rename view: Writing_"),
        "{rename_view}"
    );
    assert!(rename_view.contains("[Type] Name"), "{rename_view}");
    assert!(rename_view.contains("[Enter] Save"), "{rename_view}");
    assert!(
        rename_view.contains("Renaming active board view..."),
        "{rename_view}"
    );
    model.cancel_rename_view();

    // Delete view confirmation banner
    model.request_delete_view();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let delete_view = terminal.backend().to_string();
    assert!(
        delete_view.contains("Delete view 'View 2'? [y] Yes · [n/Esc] Cancel"),
        "{delete_view}"
    );
    assert!(delete_view.contains("[y] Confirm"), "{delete_view}");
    model.cancel_editor_action();

    // Reset default confirmation banner
    model.request_reset_default();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let reset_view = terminal.backend().to_string();
    assert!(
        reset_view.contains("Reset layout to default? [y] Yes · [n/Esc] Cancel"),
        "{reset_view}"
    );
    assert!(
        reset_view.contains("Reset layout to default?"),
        "{reset_view}"
    );
}

#[test]
fn renders_active_pane_title_badge_and_active_footer_hints() {
    let theme = sisho_tui::Theme::sisho();
    let backend = TestBackend::new(120, 36);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut model = create_mock_model();
    model.board_config.views = vec![BoardView {
        name: "Checks".to_string(),
        left_ratio: 50,
        left: vec![PaneSlot::new(PaneId::Checks, 100)],
        right: Vec::new(),
    }];
    model.ensure_focus_visible();
    assert_eq!(model.focused_pane, PaneId::Checks);
    assert!(!model.pane_active);

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let pane_select_buf = terminal.backend().buffer().clone();
    let pane_select_view = terminal.backend().to_string();
    assert!(!pane_select_view.contains("[ACTIVE]"), "{pane_select_view}");
    assert_eq!(pane_select_buf[(0, 3)].symbol(), "┌");
    assert_eq!(pane_select_buf[(118, 3)].symbol(), "─");
    assert_eq!(pane_select_buf[(0, 4)].symbol(), "│");
    assert_eq!(pane_select_buf[(0, 3)].fg, theme.border_focused);
    assert!(
        pane_select_view.contains("[←↑↓→] Select Pane · [Enter] Explore"),
        "{pane_select_view}"
    );

    model.enter_pane();
    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let active_buf = terminal.backend().buffer().clone();
    let active_view = terminal.backend().to_string();
    assert!(
        active_view.contains("Integrity & Checks [ACTIVE]"),
        "{active_view}"
    );
    assert_eq!(active_buf[(0, 3)].symbol(), "╔");
    assert_eq!(active_buf[(118, 3)].symbol(), "═");
    assert_eq!(active_buf[(0, 4)].symbol(), "║");
    assert_eq!(active_buf[(0, 3)].fg, theme.warning);
    assert!(
        active_view.contains("[Esc] Panes · [j/k] Move"),
        "{active_view}"
    );
    assert!(active_view.contains("[c] Check"), "{active_view}");
    assert!(active_view.contains("[q] Quit"), "{active_view}");
}

#[test]
fn scrolls_pane_lists_to_keep_selected_item_visible() {
    let backend = TestBackend::new(100, 14);
    let mut terminal = Terminal::new(backend).unwrap();

    // 1. Checks pane with many steps
    let mut model = create_mock_model();
    model.board_config.views = vec![BoardView {
        name: "Checks".to_string(),
        left_ratio: 50,
        left: vec![PaneSlot::new(PaneId::Checks, 100)],
        right: Vec::new(),
    }];
    model.check_slots = (0..12)
        .map(|i| {
            StepSlot::Done(Outcome {
                name: format!("check-step-{i:02}"),
                command_line: format!("cmd {i}"),
                status: Status::Passed,
                stdout: String::new(),
                stderr: String::new(),
                duration: std::time::Duration::from_millis(10),
            })
        })
        .collect();
    model.focused_pane = FocusedPane::Checks;
    model.selected_step = 10;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let checks_view = terminal.backend().to_string();
    assert!(checks_view.contains("check-step-10"), "{checks_view}");
    assert!(!checks_view.contains("check-step-00"), "{checks_view}");

    // 2. Health pane in split column (short pane height)
    model.board_config.views = vec![BoardView {
        name: "Health".to_string(),
        left_ratio: 50,
        left: vec![
            PaneSlot::new(PaneId::Health, 50),
            PaneSlot::new(PaneId::Checks, 50),
        ],
        right: Vec::new(),
    }];
    model.focused_pane = FocusedPane::Health;
    model.selected_health_pillar = 5;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let health_view = terminal.backend().to_string();
    assert!(
        health_view.contains("Cleanliness & Freshness"),
        "{health_view}"
    );
    assert!(!health_view.contains("Overall Readiness"), "{health_view}");

    // 3. Extensions pane with multi-line entries
    model.board_config.views = vec![BoardView {
        name: "Tools".to_string(),
        left_ratio: 50,
        left: vec![PaneSlot::new(PaneId::Extensions, 100)],
        right: Vec::new(),
    }];
    model.extensions = (0..6)
        .map(|i| {
            let mut ext = ExtensionItem::new(
                format!("ext-{i:02}"),
                PathBuf::from(format!("/usr/local/bin/sisho-ext-{i:02}")),
                true,
                None,
            );
            ext.trust = TrustState::Allowed;
            ext
        })
        .collect();
    model.focused_pane = FocusedPane::Extensions;
    model.selected_extension = 5;

    terminal.draw(|f| ui::draw(f, &model)).unwrap();
    let ext_view = terminal.backend().to_string();
    assert!(ext_view.contains("ext-05"), "{ext_view}");
    assert!(
        ext_view.contains("/usr/local/bin/sisho-ext-05"),
        "{ext_view}"
    );
    assert!(!ext_view.contains("Core Tools:"), "{ext_view}");
}
