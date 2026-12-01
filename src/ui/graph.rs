//! The mem panel: mirrored RAM/swap braille graph (PROMT.md §6).

use ratatui::buffer::Buffer;
use ratatui::layout::Position;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Widget};
use unicode_width::UnicodeWidthStr;
use std::collections::VecDeque;

use super::panel;
use super::sparkline::{braille, ramp_bits};
use super::theme;
use crate::data::meminfo::MemInfo;
use crate::app::MemoryUnit;

/// The top panel: RAM usage graph on top, swap mirrored below, a center
/// line with the `ram ▲▼ swap` label, uptime at the bottom left and a
/// nested frame with the RAM used/total value at the right.
pub struct MemGraph<'a> {
    /// RAM usage percentages, oldest first.
    pub ram: &'a VecDeque<f32>,
    /// Swap usage percentages, oldest first.
    pub swap: &'a VecDeque<f32>,
    pub mem: &'a MemInfo,
    pub unit: MemoryUnit,
    pub uptime_seconds: u64,
    pub interval_ms: u64,
    /// Current wall-clock time, `HH:MM:SS` (rendered into the title).
    pub clock: &'a str,
    pub focused: bool,
}

impl Widget for MemGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = panel::panel(title(area.width, self.interval_ms, self.clock), self.focused);
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.is_empty() {
            return;
        }

        let height = inner.height as usize;
        let width = inner.width as usize;
        let center = height / 2; // row index of the center line
        let ram_rows = center; // rows above the center line
        let swap_rows = height - 1 - center; // rows below it

        draw_graph(
            buf,
            inner,
            self.ram,
            0..ram_rows,
            true,
            |x, samples| sample_at(samples, x, width),
        );
        draw_graph(
            buf,
            inner,
            self.swap,
            (center + 1)..(center + 1 + swap_rows),
            false,
            |x, samples| sample_at(samples, x, width),
        );

        draw_center_line(buf, inner, center);

        // Uptime at the bottom left, gray (drawn over the swap graph).
        let up = format!("up {}", theme::format_clock(self.uptime_seconds));
        write_str(
            buf,
            inner.x,
            inner.y + inner.height - 1,
            &up,
            Style::new().fg(theme::color(theme::LABEL)),
        );

        draw_value_box(buf, inner, self.mem, self.unit);
    }
}

/// Sample shown in column `x`: the newest sample is in the last column; if
/// the history is shorter than the width, the leading columns stay empty.
fn sample_at(samples: &VecDeque<f32>, x: usize, width: usize) -> Option<f32> {
    let offset = width as isize - samples.len() as isize;
    let idx = x as isize - offset;
    if idx < 0 {
        None
    } else {
        samples.get(idx as usize).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deque(values: &[f32]) -> VecDeque<f32> {
        values.iter().copied().collect()
    }

    #[test]
    fn narrow_memory_box_does_not_overflow_or_panic() {
        let mem = MemInfo { total: 1024 * 1024 * 16, ..Default::default() };
        let area = Rect::new(0, 0, 15, 12);
        let mut buf = Buffer::empty(area);
        draw_value_box(&mut buf, area, &mem, MemoryUnit::MiB);
        assert_eq!(buf, Buffer::empty(area));
    }

    #[test]
    fn newest_sample_is_in_the_last_column() {
        let samples = deque(&[10.0, 20.0, 30.0]);
        assert_eq!(sample_at(&samples, 9, 10), Some(30.0));
        assert_eq!(sample_at(&samples, 8, 10), Some(20.0));
        assert_eq!(sample_at(&samples, 7, 10), Some(10.0));
    }

    #[test]
    fn leading_columns_are_empty_until_history_fills() {
        let samples = deque(&[10.0, 20.0, 30.0]);
        assert_eq!(sample_at(&samples, 6, 10), None);
        assert_eq!(sample_at(&samples, 0, 10), None);
    }

    #[test]
    fn full_history_covers_all_columns() {
        let samples = deque(&[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(sample_at(&samples, 0, 4), Some(1.0));
        assert_eq!(sample_at(&samples, 3, 4), Some(4.0));
    }

    #[test]
    fn empty_history_is_empty_everywhere() {
        let samples = deque(&[]);
        assert_eq!(sample_at(&samples, 9, 10), None);
    }
}

/// Draws one zone of the graph: `rows` are the text rows of the zone
/// (relative to the inner area), `upward` selects the fill direction.
fn draw_graph(
    buf: &mut Buffer,
    inner: Rect,
    samples: &VecDeque<f32>,
    rows: std::ops::Range<usize>,
    upward: bool,
    sample: impl Fn(usize, &VecDeque<f32>) -> Option<f32>,
) {
    let zone_rows = rows.end.saturating_sub(rows.start);
    if zone_rows == 0 {
        return;
    }
    for x in 0..inner.width as usize {
        let Some(pct) = sample(x, samples) else {
            continue;
        };
        let value_sub_rows = pct.clamp(0.0, 100.0) / 100.0 * (zone_rows * 4) as f32;
        let fg = theme::gradient(pct);
        for row in rows.clone() {
            // Sub-rows of this cell measured from the fill origin.
            let from_origin = if upward {
                (zone_rows - 1 - (row - rows.start)) * 4
            } else {
                (row - rows.start) * 4
            };
            let frac = (value_sub_rows - from_origin as f32) / 4.0;
            if frac <= 0.0 {
                continue;
            }
            let bits = ramp_bits(frac, upward);
            if bits == 0 {
                continue; // nothing to show in this cell
            }
            put(
                buf,
                inner.x + x as u16,
                inner.y + row as u16,
                &braille(bits).to_string(),
                Style::new().fg(fg),
            );
        }
    }
}

/// The horizontal line between the RAM and swap zones with the centered
/// `ram ▲▼ swap` label.
fn draw_center_line(buf: &mut Buffer, inner: Rect, center: usize) {
    let y = inner.y + center as u16;
    let style = Style::new().fg(theme::color(theme::LABEL));
    for x in inner.x..inner.right() {
        put(buf, x, y, "─", style);
    }
    let label = "ram ▲▼ swap";
    let label_w = label.width() as u16;
    if label_w < inner.width {
        let x = inner.x + (inner.width - label_w) / 2;
        let text_style = Style::new().fg(theme::color(theme::TEXT));
        // The spaces belong to the label: they overwrite the drawn line.
        write_str(buf, x, y, label, text_style);
    }
}

/// The nested frame on the right: `used / total` and the usage percentage.
fn draw_value_box(buf: &mut Buffer, inner: Rect, mem: &MemInfo, unit: MemoryUnit) {
    let used_text = format!("{} / {}", unit.format(mem.used()), unit.format(mem.total));
    let pct = if mem.total == 0 {
        0.0
    } else {
        mem.used() as f32 / mem.total as f32 * 100.0
    };
    let pct_text = format!("{pct:.1}%");

    let box_w = used_text.width().max(pct_text.width()).saturating_add(2) as u16;
    let box_h = 4_u16;
    // The nested frame lives fully inside the RAM zone (rows 1..4 of the
    // inner area) and must not cover the center line: it needs an inner
    // height of at least 10 rows (center at index 5).
    if box_w < 5 || inner.height < 10 || inner.width < box_w + 1 {
        return; // not enough space for the nested frame
    }
    let area = Rect {
        x: inner.x + inner.width - 1 - box_w,
        y: inner.y + 1,
        width: box_w,
        height: box_h,
    };

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme::color(theme::BORDER)))
        .title(Line::from(Span::styled("ram", Style::new().fg(theme::color(theme::TEXT)))));
    block.render(area, buf);

    let text_style = Style::new().fg(theme::color(theme::TEXT));
    let pct_style = Style::new().fg(theme::gradient(pct));
    let text_x = area.x + (area.width - used_text.width() as u16) / 2;
    let pct_x = area.x + (area.width - pct_text.width() as u16) / 2;
    write_str(buf, text_x, area.y + 1, &used_text, text_style);
    write_str(buf, pct_x, area.y + 2, &pct_text, pct_style);
}

/// Title `¹mem ───── 00:49:00 ───── - 1000ms +` with the clock centered and
/// the interval on the right (`-`/`+` are hotkeys).
fn title(panel_width: u16, interval_ms: u64, clock: &str) -> Line<'static> {
    let hotkey = Style::new().fg(theme::color(theme::HOTKEY));
    let text = Style::new().fg(theme::color(theme::TEXT));
    let label = Style::new().fg(theme::color(theme::LABEL));

    let interval = format!("{}ms", interval_ms);
    // Right part: " - 1000ms +" (the '-' and '+' keys are red).
    let right_w = 6 + interval.width();
    // Left part: superscript digit + name.
    let content_w = 1 + "mem".width() + clock.width() + right_w;
    // Usable width between the border corners.
    let avail = panel_width.saturating_sub(2) as usize;

    let mut spans = vec![
        Span::styled("¹", hotkey),
        Span::styled("mem", text),
    ];
    if avail >= content_w + 2 {
        let dash_total = avail - content_w;
        let dl = (dash_total / 2).max(1);
        let dr = dash_total.saturating_sub(dl).max(1);
        spans.push(Span::styled("─".repeat(dl), label));
        spans.push(Span::styled(clock.to_string(), text));
        spans.push(Span::styled("─".repeat(dr), label));
        spans.push(Span::styled(" ", label));
        spans.push(Span::styled("-", hotkey));
        spans.push(Span::styled(" ", text));
        spans.push(Span::styled(interval, text));
        spans.push(Span::styled(" ", text));
        spans.push(Span::styled("+", hotkey));
    } else {
        // Not enough width for the full title: clock only.
        spans.push(Span::styled(" ", label));
        spans.push(Span::styled(clock.to_string(), text));
    }
    Line::from(spans)
}

/// Writes `text` character by character starting at (x, y); wide characters
/// occupy their full width.
fn write_str(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) {
    let mut cursor = x;
    for ch in text.chars() {
        let width = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if let Some(cell) = buf.cell_mut(Position { x: cursor, y }) {
            cell.set_symbol(&ch.to_string()).set_style(style);
        }
        for pad in 1..width as u16 {
            if let Some(cell) = buf.cell_mut(Position { x: cursor + pad, y }) {
                cell.set_symbol("").set_style(style);
            }
        }
        cursor += width as u16;
    }
}

fn put(buf: &mut Buffer, x: u16, y: u16, sym: &str, style: Style) {
    if let Some(cell) = buf.cell_mut(Position { x, y }) {
        cell.set_symbol(sym).set_style(style);
    }
}
