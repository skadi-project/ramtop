//! ramtop — TUI monitor of RAM, swap and processes for Linux.
//!
//! Entry point: terminal setup, main event loop, terminal restoration.

mod app;
mod data;
mod event;
mod ui;

use std::io::{self, Stdout};
use std::sync::atomic::AtomicU64;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::app::AppState;

/// The terminal used by the whole UI.
pub type Tui = Terminal<CrosstermBackend<Stdout>>;

/// Upper bound for waiting on terminal events between redraws; also serves
/// as the timer tick for periodic UI updates (clock etc.). Redraws happen
/// only when an event arrives or new data is available — never idle.
const POLL_TIMEOUT: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq)]
struct Options { interval: u64, no_color: bool }
#[derive(Debug, PartialEq)]
enum Command { Run(Options), Help, Version }

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command> {
    let mut args = args.into_iter();
    let mut options = Options { interval: data::DEFAULT_INTERVAL_MS, no_color: false };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => return Ok(Command::Help),
            "--version" => return Ok(Command::Version),
            "--no-color" => options.no_color = true,
            "--interval" => {
                let value = args.next().context("--interval requires a value in milliseconds")?;
                let interval: u64 = value.parse().context("invalid --interval value")?;
                anyhow::ensure!((data::MIN_INTERVAL_MS..=data::MAX_INTERVAL_MS).contains(&interval), "--interval must be between 250 and 5000 milliseconds");
                options.interval = interval;
            }
            _ => anyhow::bail!("unknown argument: {arg}"),
        }
    }
    Ok(Command::Run(options))
}

#[cfg(test)]
mod cli_tests {
    use super::*;
    fn parse(args: &[&str]) -> Result<Command> { parse_args(args.iter().map(|s| s.to_string())) }
    #[test]
    fn parses_options_and_rejects_invalid_values() {
        assert_eq!(parse(&["--interval", "250", "--no-color"]).unwrap(), Command::Run(Options { interval: 250, no_color: true }));
        assert_eq!(parse(&["--version"]).unwrap(), Command::Version);
        assert_eq!(parse(&["--help"]).unwrap(), Command::Help);
        for args in [&["--interval"][..], &["--interval", "0"], &["--interval", "5001"], &["--interval", "abc"], &["--wat"]] { assert!(parse(args).is_err()); }
    }
}

fn main() -> Result<()> {
    let options = match parse_args(std::env::args().skip(1))? {
        Command::Run(options) => options,
        Command::Help => { println!("ramtop {}\n\nUsage: ramtop [--interval <ms>] [--no-color] [--help] [--version]\n\n  --interval <ms>  Sampling interval in milliseconds (250–5000; default 1000)\n  --no-color       Use terminal default colors\n  --help           Show this help\n  --version        Show version", env!("CARGO_PKG_VERSION")); return Ok(()); }
        Command::Version => { println!("ramtop {}", env!("CARGO_PKG_VERSION")); return Ok(()); }
    };
    ui::init_theme(options.no_color)?;
    install_panic_hook();

    let mut terminal = init_terminal().context("failed to initialize the terminal")?;
    let result = run(&mut terminal, options.interval);

    // Restore the terminal no matter how `run` finished; report the primary
    // error, and if restoration itself failed report that instead.
    let restore_result = restore_terminal(&mut terminal);
    match (result, restore_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(err), _) => Err(err),
        (_, Err(err)) => Err(err),
    }
}

fn run(terminal: &mut Tui, interval: u64) -> Result<()> {
    let interval_ms = Arc::new(AtomicU64::new(interval));
    let snapshot_rx = data::spawn_collector(Arc::clone(&interval_ms));
    let event_rx = event::spawn_event_thread().context("failed to spawn the event thread")?;

    let mut app = AppState::new(interval_ms);

    loop {
        // Wait for terminal events up to the poll deadline, coalescing
        // bursts of events into a single redraw.
        let mut redraw = false;
        let deadline = Instant::now() + POLL_TIMEOUT;
        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            match event_rx.recv_timeout(deadline - now) {
                Ok(event) => {
                    let size = terminal.size()?;
                    app.area = ratatui::layout::Rect::new(0, 0, size.width, size.height);
                    app.on_event(&event);
                    redraw = true;
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => {
                    anyhow::bail!("event thread terminated unexpectedly");
                }
            }
        }

        // Drain all pending snapshots, keep only the latest.
        loop {
            match snapshot_rx.try_recv() {
                Ok(snapshot) => {
                    app.apply_snapshot(snapshot);
                    redraw = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    anyhow::bail!("collector thread terminated unexpectedly");
                }
            }
        }

        if redraw {
            terminal.draw(|frame| ui::render(frame, &app))?;
        }
        if app.quit {
            return Ok(());
        }
    }
}

fn init_terminal() -> Result<Tui> {
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(
        stdout,
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture,
    )?;
    let terminal = Terminal::new(CrosstermBackend::new(stdout));
    match terminal {
        Ok(mut terminal) => {
            terminal.hide_cursor()?;
            Ok(terminal)
        }
        Err(err) => {
            // Terminal setup failed midway — undo the raw mode / screen swap.
            let _ = restore_terminal_raw();
            Err(err.into())
        }
    }
}

/// Restores the terminal on normal exit: leaves the alternate screen,
/// disables mouse capture and raw mode, shows the cursor.
fn restore_terminal(terminal: &mut Tui) -> Result<()> {
    restore_terminal_raw()?;
    terminal.show_cursor()?;
    Ok(())
}

/// Terminal restoration without access to the `Terminal` instance; used by
/// the panic hook and on partially failed setup.
fn restore_terminal_raw() -> Result<()> {
    let mut stdout = io::stdout();
    crossterm::execute!(
        stdout,
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture,
        crossterm::cursor::Show,
    )?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}

/// Installs a panic hook that restores the terminal before the panic message
/// is printed, so the terminal is never left broken.
fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal_raw();
        original_hook(info);
    }));
}
