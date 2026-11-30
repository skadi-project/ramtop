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

fn main() -> Result<()> {
    install_panic_hook();
    ui::init_theme();

    let mut terminal = init_terminal().context("failed to initialize the terminal")?;
    let result = run(&mut terminal);

    // Restore the terminal no matter how `run` finished; report the primary
    // error, and if restoration itself failed report that instead.
    let restore_result = restore_terminal(&mut terminal);
    match (result, restore_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(err), _) => Err(err),
        (_, Err(err)) => Err(err),
    }
}

fn run(terminal: &mut Tui) -> Result<()> {
    let interval_ms = Arc::new(AtomicU64::new(data::DEFAULT_INTERVAL_MS));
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
