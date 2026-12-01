//! The proc panel: process table with sparklines, selection and scrollbar
//! (PROMT.md §8).

use ratatui::buffer::Buffer;
use ratatui::layout::Position;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;
use unicode_width::UnicodeWidthStr;

use super::panel;
use super::sparkline;
use super::theme;
use crate::data::history::ProcHistory;
use crate::data::meminfo::MemInfo;
use crate::data::process::Process;
use crate::app::ProcessRow;

/// The bottom-right panel: header, process rows colored per btop rules,
/// selected-row highlight, vertical scrollbar and the hints line.
pub struct ProcTable<'a> {
    /// Processes, already sorted the way they are displayed.
    pub rows: &'a [ProcessRow],
    pub sort: &'a str,
    pub reverse: bool,
    pub tree: bool,
    pub filter: &'a str,
    pub editing_filter: Option<&'a str>,
    /// Per-PID RSS histories for the sparkline column.
    pub history: &'a ProcHistory,
    /// Total RAM, for the Mem% column.
    pub mem: &'a MemInfo,
    /// Index of the selected row.
    pub selected: usize,
    pub focused: bool,
    pub compact: bool,
}

impl Widget for ProcTable<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = panel::panel(self.top_title(), self.focused)
            .title_bottom(self.bottom_title(area.width.saturating_sub(2) as usize));
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.is_empty() {
            return;
        }

        let processes: Vec<Process> = self.rows.iter().map(|r| r.process.clone()).collect();
        let columns = Columns::compute(inner, &processes, self.compact);
        let visible_rows = inner.height.saturating_sub(1 + u16::from(self.editing_filter.is_some())) as usize; // header row
        if visible_rows == 0 {
            return;
        }
        let total = self.rows.len();
        let offset = scroll_offset(self.selected, visible_rows, total);

        draw_header(buf, inner, &columns);
        for row in 0..visible_rows {
            let index = offset + row;
            if index >= total {
                break;
            }
            let y = inner.y + 1 + row as u16;
            let selected = index == self.selected;
            draw_row(buf, inner, y, &columns, &self.rows[index].process, &self.rows[index].prefix, self.mem, self.history, selected);
        }

        if let Some(input) = self.editing_filter {
            write_left(buf, inner.x, inner.bottom() - 1, &format!("filter: {input}_"), inner.width, inner.right(), Style::new().fg(theme::color(theme::TEXT)));
        }
        draw_scrollbar(buf, area, offset, visible_rows, total);
    }
}

impl ProcTable<'_> {
    /// `³proc  filter  reverse  tree  ← mem →`
    fn top_title(&self) -> Line<'static> {
        let label = Style::new().fg(theme::color(theme::LABEL));
        let text = Style::new().fg(theme::color(theme::TEXT));
        Line::from(vec![
            Span::styled("³", Style::new().fg(theme::color(theme::HOTKEY))),
            Span::styled("proc", text),
            Span::styled(format!("  filter{} reverse{} tree{}  ", if self.filter.is_empty() { String::new() } else { format!("[{}]", self.filter) }, if self.reverse { "*" } else { "" }, if self.tree { "*" } else { "" }), label),
            Span::styled("← ", label),
            Span::styled(self.sort.to_string(), text),
            Span::styled(" →", label),
        ])
    }

    /// Bottom border hints (keys red, words light) and the counter on the
    /// right. Hints are dropped one group at a time when the panel is too
    /// narrow; the `↑ select ↓` group and the counter stay last.
    fn bottom_title(&self, avail: usize) -> Line<'static> {
        let hotkey = Style::new().fg(theme::color(theme::HOTKEY));
        let text = Style::new().fg(theme::color(theme::TEXT));
        let counter = format!("  {}/{}", if self.rows.is_empty() { 0 } else { self.selected + 1 }, self.rows.len());
        // (hotkey char, label) groups in display order, drop order = last first.
        let groups: [(&str, &str); 4] = [
            ("↑", " select "),
            ("↓", ""),
            ("↵", " info "),
            ("k", " signals"),
        ];
        let group_w = |g: &(&str, &str)| g.0.width() + g.1.width();
        let mut kept: Vec<&(&str, &str)> = groups.iter().collect();
        while !kept.is_empty() {
            let width: usize = kept.iter().map(|g| group_w(g)).sum::<usize>() + counter.width();
            if width <= avail {
                break;
            }
            kept.pop();
        }
        if counter.width() > avail {
            return Line::from("");
        }
        let mut spans = Vec::new();
        for (key, label) in kept.iter() {
            if !key.is_empty() {
                spans.push(Span::styled((*key).to_string(), hotkey));
            }
            spans.push(Span::styled((*label).to_string(), text));
        }
        spans.push(Span::styled(counter, text));
        Line::from(spans).right_aligned()
    }
}

/// Column layout computed from the panel width and the content.
///
/// Minimums are guaranteed first (`Command:` at least 8 cells), then the
/// content-driven columns grow to their caps in priority order
/// (MemB → Program → User → sparkline), and all the remaining space goes
/// to the command column.
struct Columns {
    pid: u16,
    program: u16,
    command: u16,
    user: u16,
    memb: u16,
    spark: u16,
    pct: u16,
}

impl Columns {
    fn compute(inner: Rect, processes: &[Process], compact: bool) -> Columns {
        let width = inner.width as usize;
        let spacing: usize = if compact { 4 } else { 6 };
        const PID_W: usize = 7;
        const PCT_W: usize = 5;
        const CMD_MIN: usize = 8;
        const SPARK_MAX: usize = 10;

        // Hard minimums: at least one character of content per column.
        let (memb_min, prog_min, user_min) = (4usize, 6usize, 4usize);
        let memb_max = processes
            .iter()
            .map(|p| theme::format_compact(p.rss_kib).width())
            .chain(["MemB".width()])
            .max()
            .unwrap_or(4)
            .clamp(memb_min, 7);
        let prog_max = processes
            .iter()
            .map(|p| p.name.width())
            .chain(["Program:".width()])
            .max()
            .unwrap_or(6)
            .clamp(prog_min, 20);
        let user_max = processes
            .iter()
            .map(|p| p.user.width())
            .chain(["User:".width()])
            .max()
            .unwrap_or(4)
            .clamp(user_min, 12);

        // Minimum part: pid, pct, spacing plus the hard minimums.
        let mut memb = memb_min;
        let mut prog = prog_min;
        let mut user = user_min;
        let mut spark = 0usize;
        let mut command = if compact { 0 } else { CMD_MIN };
        let mut leftover = width
            .saturating_sub(PID_W + PCT_W + spacing + memb + prog + user + spark + command);

        // Grow in priority order; everything left goes to the command text.
        let grow = |col: &mut usize, cap: usize, leftover: &mut usize| {
            let add = cap.saturating_sub(*col).min(*leftover);
            *col += add;
            *leftover -= add;
        };
        grow(&mut memb, memb_max, &mut leftover);
        grow(&mut prog, prog_max, &mut leftover);
        grow(&mut user, user_max, &mut leftover);
        if !compact {
            grow(&mut spark, SPARK_MAX, &mut leftover);
            command += leftover;
        }

        // Narrow panel: shrink below the minimums, command first, so the
        // columns never overflow the border; writers also hard-clip.
        while PID_W + PCT_W + spacing + memb + prog + user + spark + command > width {
            if command > 1 {
                command -= 1;
            } else if user > 1 {
                user -= 1;
            } else if memb > 1 {
                memb -= 1;
            } else if prog > 1 {
                prog -= 1;
            } else {
                break; // pathological width; clipped writers protect the border
            }
        }

        Columns {
            pid: PID_W as u16,
            program: prog as u16,
            command: command as u16,
            user: user as u16,
            memb: memb as u16,
            spark: spark as u16,
            pct: PCT_W as u16,
        }
    }
}

fn draw_header(buf: &mut Buffer, inner: Rect, columns: &Columns) {
    let style = Style::new().fg(theme::color(theme::TEXT)).add_modifier(Modifier::BOLD);
    let y = inner.y;
    let hard = inner.right();
    let mut cursor = inner.x;
    cursor = write_right(buf, cursor, y, "Pid:", columns.pid, hard, style) + 1;
    cursor = write_left(buf, cursor, y, "Program:", columns.program, hard, style) + 1;
    if columns.command > 0 { cursor = write_left(buf, cursor, y, "Command:", columns.command, hard, style) + 1; }
    cursor = write_left(buf, cursor, y, "User:", columns.user, hard, style) + 1;
    cursor = write_right(buf, cursor, y, "MemB", columns.memb, hard, style) + 1;
    if columns.spark > 0 { cursor += columns.spark + 1; } // no header over sparkline
    write_right(buf, cursor, y, "Mem%", columns.pct, hard, style);
}

#[allow(clippy::too_many_arguments)]
fn draw_row(
    buf: &mut Buffer,
    inner: Rect,
    y: u16,
    columns: &Columns,
    process: &Process,
    prefix: &str,
    mem: &MemInfo,
    history: &ProcHistory,
    selected: bool,
) {
    let base = if selected && theme::mode() == theme::ColorMode::Monochrome {
        Style::new().add_modifier(Modifier::REVERSED)
    } else if selected {
        Style::new()
            .fg(theme::color(theme::TEXT))
            .bg(theme::color(theme::SELECT_BG))
    } else {
        Style::new()
    };
    if selected {
        // Highlight the whole row width.
        for x in inner.x..inner.right() {
            put(buf, x, y, " ", base);
        }
    }

    let program_color = if process.uid == Some(0) {
        theme::MUTED
    } else {
        theme::BUFFERS
    };
    let memb_color = if process.rss_kib >= 1024 * 1024 {
        theme::USED // ≥ 1 GiB: red
    } else if process.rss_kib >= 100 * 1024 {
        theme::GRAD_MID // 100 MiB – 1 GiB: yellow
    } else {
        theme::TEXT
    };
    let pct = if mem.total == 0 {
        0.0
    } else {
        process.rss_kib as f32 / mem.total as f32 * 100.0
    };

    let mut cursor = inner.x;
    let hard = inner.right();
    cursor = write_right(buf, cursor, y, &process.pid.to_string(), columns.pid, hard, base) + 1;
    cursor = write_left(buf, cursor, y, &format!("{}{}", prefix, process.name), columns.program, hard, base.fg(theme::color(program_color))) + 1;
    if columns.command > 0 { cursor = write_left(buf, cursor, y, &process.command, columns.command, hard, base.fg(theme::color(theme::TEXT))) + 1; }
    cursor = write_left(buf, cursor, y, &process.user, columns.user, hard, base.fg(theme::color(theme::TEXT))) + 1;
    cursor = write_right(
        buf,
        cursor,
        y,
        &theme::format_compact(process.rss_kib),
        columns.memb,
        hard,
        base.fg(theme::color(memb_color)),
    ) + 1;
    let spark = match history.get(process.pid) {
        Some(samples) => sparkline::spark(samples, columns.spark as usize),
        None => " ".repeat(columns.spark as usize),
    };
    if columns.spark > 0 { cursor = write_left(buf, cursor, y, &spark, columns.spark, hard, base.fg(theme::color(program_color))) + 1; }
    write_right(
        buf,
        cursor,
        y,
        &format!("{pct:.1}"),
        columns.pct,
        hard,
        base.fg(theme::gradient(pct)),
    );
}

/// Vertical scrollbar on the right border with `↑`/`↓` in the corners.
fn draw_scrollbar(buf: &mut Buffer, area: Rect, offset: usize, visible: usize, total: usize) {
    if total <= visible || area.height < 3 {
        return;
    }
    let x = area.right() - 1;
    let track = area.height.saturating_sub(2) as usize; // between the corners
    let thumb_len = (track * visible / total).clamp(1, track);
    let thumb_start = offset.min(total - visible) * (track - thumb_len) / (total - visible).max(1);

    for (i, row) in (area.y + 1..area.bottom() - 1).enumerate() {
        let in_thumb = i >= thumb_start && i < thumb_start + thumb_len;
        if in_thumb {
            put(buf, x, row, "┃", Style::new().fg(theme::color(theme::TEXT)));
        }
    }
    put(buf, x, area.y, "↑", Style::new().fg(theme::color(theme::LABEL)));
    put(buf, x, area.bottom() - 1, "↓", Style::new().fg(theme::color(theme::LABEL)));
}

/// First visible row index so that the selected row stays on screen.
pub fn scroll_offset(selected: usize, visible: usize, total: usize) -> usize {
    let selected = selected.min(total.saturating_sub(1));
    let max_offset = total.saturating_sub(visible);
    if selected < visible {
        0
    } else {
        (selected - visible + 1).min(max_offset)
    }
}

/// Writes `text` truncated to `max_w` cells (Unicode width), never beyond
/// `hard` (the inner right edge); returns the position after the reserved
/// cell range (x + max_w).
fn write_left(buf: &mut Buffer, x: u16, y: u16, text: &str, max_w: u16, hard: u16, style: Style) -> u16 {
    let limit = (x + max_w).min(hard);
    let mut cursor = x;
    for ch in text.chars() {
        if cursor >= limit {
            break;
        }
        let Some(cw) = unicode_width::UnicodeWidthChar::width(ch) else {
            continue; // control characters are skipped
        };
        if cw == 0 {
            continue; // combining marks
        }
        if cursor + cw as u16 > limit {
            break;
        }
        put(buf, cursor, y, &ch.to_string(), style);
        for pad in 1..cw as u16 {
            put(buf, cursor + pad, y, "", style); // wide char continuation
        }
        cursor += cw as u16;
    }
    x + max_w
}

/// Writes `text` right-aligned within `max_w` cells (clipped to `hard`);
/// returns x + max_w.
fn write_right(buf: &mut Buffer, x: u16, y: u16, text: &str, max_w: u16, hard: u16, style: Style) -> u16 {
    let text_w = text.width() as u16;
    let pad = max_w.saturating_sub(text_w.min(max_w));
    write_left(buf, x + pad, y, text, max_w - pad, hard, style)
}

fn put(buf: &mut Buffer, x: u16, y: u16, sym: &str, style: Style) {
    if let Some(cell) = buf.cell_mut(Position { x, y }) {
        cell.set_symbol(sym).set_style(style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_hides_command_and_spark() {
        let c = Columns::compute(Rect::new(0,0,45,20), &[], true);
        assert_eq!((c.command, c.spark), (0,0));
        let c = Columns::compute(Rect::new(0,0,120,20), &[], false);
        assert!(c.command >= 8 && c.spark > 0);
    }
}
