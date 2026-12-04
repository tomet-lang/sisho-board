<!-- Generated from tmtroot/readme.tmt. Edit that, then `tomet-convert .`. -->

# Sisho Board

Interactive operating dashboard and board for the Tomet ecosystem: inspect core tool versions, vault readiness & health (`%`), extension status and trust permissions, extension board panes, integrity checks, and broken links.

## Overview

`sisho-board` is the interactive board dashboard for the Tomet ecosystem. It runs standalone as `sisho-board [path]`, or through the `sisho` orchestrator as `sisho board [path]`.

Keeping `sisho-board` and `sisho-board-sdk` in their own repository ensures that `sisho` itself remains a stateless orchestrator with zero TUI dependencies (`ratatui`, `crossterm`) and zero user configuration files.

The full CLI and Board Pane specification is at [tmtroot/spec/cli/board.tmt](tmtroot/spec/cli/board.tmt).

## Usage

```bash
sisho-board [path]           # open interactive board in path (defaults to ".")
sisho-board --report [path]  # print Vault Readiness & Health report and exit (-r)
sisho-board --json [path]    # print Vault Readiness & Health report as JSON and exit
sisho board [path]           # run through sisho as an extension
sisho board --report [path]  # run non-interactive readiness report through sisho
```

Exit codes:

- **\`0\`**: normal exit (e.g. quit with `q`, `--report`, `--json`, or `--sisho-extension-info`).
- **\`1\`**: could not do what was asked (e.g. standard input is not a terminal in interactive mode, or error during operation).
- **\`2\`**: usage error (invalid command-line arguments).

## Built-in Standard Cards & Vault Readiness (`%`)

`sisho-board` provides four built-in standard cards on the Board:
1. **Tools & Extensions**: Core tool versions (`tomet`, `tomet-convert`, `twrit`, `catasto`) and installed `sisho-<word>` extensions with interactive trust management.
2. **Integrity & Checks**: Real-time progress and outcomes of `tomet check`, `tomet format --check`, `tomet-convert --check`, `twrit check`, and `catasto check`.
3. **Vault Readiness & Health (`%`)**: Built-in six-pillar readiness card with an overall percentage gauge bar (`[█████████░]  92% Overall Readiness`) and per-pillar diagnostics in `Step Output Preview`:

- **Tomet Coverage**: `.tmt` source documents and generated `.md` artifacts vs unmigrated hand-written `.md` files.
- **`::id` Declaration**: share of author-owned `.tmt` documents declaring `::id(...)`.
- **`::kind` & Blueprint**: share of author-owned `.tmt` documents declaring `::kind(...)` or `::blueprint(...)`, enriched with `tomet stats --json` corpus breakdowns.
- **Link Health**: unbroken links vs total checked links from `tomet check-links --json`.
- **Writ & Catasto Governance**: presence of `.writ.tmt`, guarded `@rule(...)` blocks, and `catasto.lock` consistency.
- **Cleanliness & Freshness**: absence of `@draft` markers and validation warnings/errors, plus documentation vs code freshness.

4. **Broken Links**: Interactive list of broken links found by `tomet check-links --json`, with one-key editor jump (`Enter` / `e`).

## Extension Trust & Board Pane Protocol

In addition to the built-in standard cards, `sisho-board` discovers `sisho-<word>` extensions on `PATH` without executing them. By default, every discovered extension is `Untrusted`, and `sisho-board` never executes an untrusted or denied extension binary.

1. **Interactive Trust Management (`~/.local/share/sisho/trust.json` via `sisho`)**:

- Trust ownership belongs exclusively to `sisho` (`~/.local/share/sisho/trust.json`). `sisho-board` queries `sisho --list --json` to read extension trust states.
- Focus the `Tools & Extensions` pane (`Tab`) and press `a` or `Enter` on an extension to open the confirmation prompt (`[y] Allow / [d] Deny / [u] Untrusted / [n/Esc] Cancel`), which delegates to `sisho --allow`, `sisho --deny`, or `sisho --untrust`.

2. **Board UI Configuration (`~/.config/sisho/board/board.json`)**:

- Portable board UI preferences live at `$SISHO_CONFIG_DIR/board.json` or `$XDG_CONFIG_HOME/sisho/board/board.json` (fallback `$HOME/.config/sisho/board/board.json`), storing customizable `views`, `active_view`, and `hidden_extension_panes` (configurable interactively via `v`) with zero trust state or binary paths.

3. **External Extension Board Panes (`sisho-board-sdk`)**:

- Once an extension is marked `Allowed`, `sisho-board` queries `sisho-<word> --sisho-extension-info` and `sisho-<word> --sisho-board-pane <path>` (with per-extension `SISHO_CONFIG_DIR` and `SISHO_DATA_DIR`).
- If the extension prints a `BoardPane` JSON object (defined in `sisho-board-sdk`), `sisho-board` renders its custom pane alongside the built-in standard cards.

## Workspace Layout

- `app` (`sisho-board`) -- Main CLI binary (`sisho-board`). Layer 3.
- `crates/sisho-board-tui` (`sisho-board-tui`) -- Ratatui terminal UI, screen guard, and interactive event loop. Layer 2.
- `crates/sisho-board-core` (`sisho-board-core`) -- Pure board state machine, `sisho` trust delegation, extension discovery, editor resolution, and portable UI config (`board.json`). Layer 1.
- `crates/sisho-board-health` (`sisho-board-health`) -- Built-in `Vault Readiness & Health` (`%`) six-pillar analyzer and `tomet check-links` parser. Layer 1.
- `crates/sisho-board-config` (`sisho-board-config`) -- Portable UI configuration (`board.json`), board view presets, and pane IDs. Layer 0.
- `crates/sisho-board-run` (`sisho-board-run`) -- Jobserver-gated subprocess runner (`Step`, `Outcome`, `Status`). Layer 0.
- `crates/sisho-board-sdk` (`sisho-board-sdk`) -- Protocol types and helpers for `--sisho-board-pane` (`BoardPane`, `BoardGauge`, `BoardItem`, `BoardStatus`). Layer 0.

## Building and Testing

### Build workspace

```bash
cargo build
```

### Run tests

```bash
cargo test --workspace
```

