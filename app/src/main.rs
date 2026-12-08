use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use sisho_sdk::{Capabilities, ExtensionInfo};

/// The interactive operating dashboard and board for the Tomet ecosystem:
/// inspect core tool versions, vault readiness & health, extension status and
/// trust permissions, extension board panes, integrity checks, and broken links.
#[derive(Parser)]
#[command(
    name = "sisho-board",
    version,
    about = "Interactive operating dashboard and board for the Tomet ecosystem",
    styles = sisho_style::clap_styles()
)]
struct Cli {
    /// Disclose extension metadata for sisho.
    #[arg(long = "sisho-extension-info", hide = true)]
    sisho_extension_info: bool,

    /// Print the Vault Readiness & Health report to standard output and exit.
    #[arg(short = 'r', long = "report")]
    report: bool,

    /// Print the Vault Readiness & Health report as pretty JSON and exit.
    #[arg(long = "json")]
    json: bool,

    /// Project or vault directory to inspect (defaults to ".").
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.sisho_extension_info {
        let info = ExtensionInfo::new(
            "board",
            env!("CARGO_PKG_VERSION"),
            "Interactive operating dashboard and board for the Tomet ecosystem",
        )
        .with_capabilities(Capabilities::new().with_tui(true).with_interactive(true));
        if let Err(error) = info.print() {
            eprintln!("sisho-board: failed to write extension info: {error}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    // SAFETY: before any other descriptor is opened or any other thread is started.
    if let Err(err) = unsafe { jobserver_pool::init_from_env(None) } {
        eprintln!("sisho-board: no jobserver could be set up, so checks run one at a time: {err}");
    }

    if cli.report || cli.json {
        let links_report = sisho_board_health::links::check(&cli.path).ok();
        let health = sisho_board_health::health::analyze(&cli.path, links_report.as_ref());
        if cli.json {
            match serde_json::to_string_pretty(&health) {
                Ok(json) => {
                    println!("{json}");
                    return ExitCode::SUCCESS;
                }
                Err(error) => {
                    eprintln!("sisho-board: failed to serialize health report: {error}");
                    return ExitCode::from(1);
                }
            }
        } else {
            print!("{}", health.render_text_report());
            return ExitCode::SUCCESS;
        }
    }

    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("sisho-board: standard input and output must be a terminal");
        return ExitCode::from(1);
    }

    match sisho_board_tui::run(cli.path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sisho-board: {error:#}");
            ExitCode::from(1)
        }
    }
}
