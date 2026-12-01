//! UI rendering: layout of the three panels and the too-small guard.

mod bars;
mod graph;
mod panel;
mod proc_table;
mod sparkline;
pub mod theme;

use std::time::{SystemTime, UNIX_EPOCH};

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::app::{AppState, Panel};
use crate::data::process::Process;

/// Minimum supported terminal size (PROMT.md §10); below this a message is
/// shown instead of the interface.
pub const MIN_WIDTH: u16 = 40;
pub const MIN_HEIGHT: u16 = 10;

/// Initializes the UI theme from the terminal capabilities; called once
/// from `main` before the first frame.
pub fn init_theme() {
    theme::init(theme::detect_color_mode());
}

/// Draws one frame.
///
/// The caller is the main loop: it invokes this only after an event or new
/// data, so there are no idle frames.
pub fn render(frame: &mut Frame, app: &AppState) {
    let area = frame.area();
    // Explicit black background on every cell of the root area (PROMT.md §3).
    frame.render_widget(Block::default().style(theme::root_style()), area);
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_too_small(frame, area);
        return;
    }

    // mem-graph on top: ~30% of the height, at least 8 rows (PROMT.md §4);
    // the remaining height goes to the usage + proc row.
    let mem_height = ((area.height as u32 * 30 / 100) as u16).clamp(8, area.height.saturating_sub(2));
    let [mem_area, bottom_area] = Layout::vertical([
        Constraint::Length(mem_height),
        Constraint::Min(0),
    ])
    .areas(area);
    let [usage_area, proc_area] = Layout::horizontal([
        Constraint::Percentage(40),
        Constraint::Min(0),
    ])
    .areas(bottom_area);

    let clock = wall_clock();
    let default_mem = crate::data::meminfo::MemInfo::default();

    // Data comes pre-sorted from `apply_snapshot` (memory descending).
    let (mem, uptime, processes): (&crate::data::meminfo::MemInfo, u64, &[Process]) = match &app.data {
        Some(snapshot) => (&snapshot.mem, snapshot.uptime_seconds, &snapshot.processes),
        None => (&default_mem, 0, &[]),
    };
    let (ram, swap, history) = (
        &app.ram_history,
        &app.swap_history,
        &app.proc_history,
    );
    let (ram, swap) = (ram.samples(), swap.samples());

    frame.render_widget(
        graph::MemGraph {
            ram,
            swap,
            mem,
            uptime_seconds: uptime,
            interval_ms: app.interval_ms(),
            clock: &clock,
            focused: app.focus == Panel::Mem,
        },
        mem_area,
    );
    frame.render_widget(
        bars::UsagePanel {
            mem,
            focused: app.focus == Panel::Usage,
        },
        usage_area,
    );
    frame.render_widget(
        proc_table::ProcTable {
            processes,
            history,
            mem,
            selected: app.selected.min(processes.len().saturating_sub(1)),
            focused: app.focus == Panel::Proc,
        },
        proc_area,
    );
}

/// Current wall-clock time as `HH:MM:SS` in the local timezone.
fn wall_clock() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `localtime_r` only fills the struct from the timestamp.
    unsafe { libc::localtime_r(&secs, &mut tm) };
    format!("{:02}:{:02}:{:02}", tm.tm_hour, tm.tm_min, tm.tm_sec)
}

/// Message shown when the terminal is below the minimum size.
fn render_too_small(frame: &mut Frame, area: Rect) {
    let text = format!(
        "terminal too small: minimum {MIN_WIDTH}x{MIN_HEIGHT}, got {}x{}",
        area.width, area.height
    );
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(Line::from(text)).alignment(Alignment::Center),
        middle,
    );
}
