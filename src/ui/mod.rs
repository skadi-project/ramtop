//! UI rendering: layout of the three panels and the too-small guard.

mod bars;
mod graph;
mod panel;
mod overlay;
mod proc_table;
mod sparkline;
pub mod theme;

use std::time::{SystemTime, UNIX_EPOCH};

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::app::{AppState, Panel};
pub use proc_table::scroll_offset;

/// Computes panel rectangles for the currently focused panel.
///
/// At heights below 24 rows, the focused panel occupies the whole terminal.
/// This keeps the memory-consumption view visible by default while allowing
/// `2` and `3` to replace it with usage or process details.
pub fn panel_areas_for(area: Rect, focus: Panel) -> Option<(Rect, Rect, Rect)> {
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT { return None; }
    if area.height < 24 {
        return Some(match focus {
            Panel::Mem => (area, Rect::default(), Rect::default()),
            Panel::Usage => (Rect::default(), area, Rect::default()),
            Panel::Proc => (Rect::default(), Rect::default(), area),
        });
    }
    let h = ((area.height as u32 * 30 / 100) as u16).clamp(8, area.height.saturating_sub(2));
    let [mem, bottom] = Layout::vertical([Constraint::Length(h), Constraint::Min(0)]).areas(area);
    let [usage, proc] = Layout::horizontal([Constraint::Percentage(40), Constraint::Min(0)]).areas(bottom);
    Some((mem, usage, proc))
}

pub fn interval_positions(area: Rect, interval: u64) -> Option<(u16, u16)> {
    let right_w = 6 + format!("{interval}ms").len();
    let avail = area.width.saturating_sub(2) as usize;
    if avail < 4 + 8 + right_w + 2 { return None; }
    Some((area.right() - right_w as u16, area.right() - 3))
}

/// Minimum supported terminal size (PROMT.md §10); below this a message is
/// shown instead of the interface.
pub const MIN_WIDTH: u16 = 40;
pub const MIN_HEIGHT: u16 = 10;

/// Initializes the UI theme from the terminal capabilities; called once
/// from `main` before the first frame.
pub fn init_theme(no_color: bool) -> anyhow::Result<()> {
    theme::load_config()?;
    theme::init(if no_color { theme::ColorMode::Monochrome } else { theme::detect_color_mode() });
    Ok(())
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

    // At small heights, the focused panel occupies the whole terminal;
    // otherwise use the normal mem/usage/proc layout.
    let (mem_area, usage_area, proc_area) = panel_areas_for(area, app.focus).unwrap();

    let clock = wall_clock();
    let default_mem = crate::data::meminfo::MemInfo::default();

    let (mem, uptime) = match &app.data {
        Some(snapshot) => (&snapshot.mem, snapshot.uptime_seconds),
        None => (&default_mem, 0),
    };
    let (ram, swap, history) = (
        &app.ram_history,
        &app.swap_history,
        &app.proc_history,
    );
    let (ram, swap) = (ram.samples(), swap.samples());

    if !mem_area.is_empty() { frame.render_widget(
        graph::MemGraph {
            ram,
            swap,
            mem,
            unit: app.memory_unit,
            uptime_seconds: uptime,
            interval_ms: app.interval_ms(),
            clock: &clock,
            focused: app.focus == Panel::Mem,
        },
        mem_area,
    ); }
    frame.render_widget(
        bars::UsagePanel {
            mem,
            unit: app.memory_unit,
            focused: app.focus == Panel::Usage,
        },
        usage_area,
    );
    frame.render_widget(
        proc_table::ProcTable {
            rows: &app.rows,
            sort: app.sort.name(), reverse: app.reverse, tree: app.tree,
            filter: &app.filter, editing_filter: app.editing_filter.as_deref(),
            history,
            mem,
            selected: app.selected.min(app.rows.len().saturating_sub(1)),
            focused: app.focus == Panel::Proc,
            compact: area.width < 80,
        },
        proc_area,
    );
    if let Some(overlay) = &app.overlay { overlay::render(frame, area, overlay); }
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

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn small_terminal_keeps_memory_visible_by_default() {
        for h in 10..24 {
            let (mem, usage, proc) = panel_areas_for(Rect::new(0, 0, 80, h), Panel::Mem).unwrap();
            assert_eq!(mem.height, h);
            assert!(usage.is_empty());
            assert!(proc.is_empty());
        }
        assert!(panel_areas_for(Rect::new(0, 0, 80, 24), Panel::Mem).unwrap().0.height > 0);
        assert!(panel_areas_for(Rect::new(0, 0, 39, 24), Panel::Mem).is_none());
    }

    #[test]
    fn small_terminal_focus_replaces_visible_panel() {
        let area = Rect::new(0, 0, 80, 20);
        let (mem, usage, proc) = panel_areas_for(area, Panel::Usage).unwrap();
        assert!(mem.is_empty());
        assert_eq!(usage, area);
        assert!(proc.is_empty());

        let (mem, usage, proc) = panel_areas_for(area, Panel::Proc).unwrap();
        assert!(mem.is_empty());
        assert!(usage.is_empty());
        assert_eq!(proc, area);
    }
}
