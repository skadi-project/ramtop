//! Horizontal braille bars and the usage panel (PROMT.md §7).
//!
//! A bar of `width` cells has `width * 2` sub-columns (braille is a 2×4 dot
//! grid). Filled sub-columns are drawn with all four rows lit (⣿ per cell),
//! unfilled ones with the bottom row only (⣀), matching the btop look.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::panel;
use super::theme;
use crate::data::meminfo::MemInfo;
use crate::app::MemoryUnit;

/// Returns the bar split into (filled, empty) parts so the caller can color
/// them differently: `pct` is 0–100.
pub fn bar_parts(pct: f32, width: usize) -> (String, String) {
    let total = (width * 2) as f32;
    let filled_cols = (pct.clamp(0.0, 100.0) / 100.0 * total).round() as usize;

    let mut filled = String::new();
    let mut empty = String::new();
    for cell in 0..width {
        let left = cell * 2 < filled_cols;
        let right = cell * 2 + 1 < filled_cols;
        let bits: u8 = match (left, right) {
            (true, true) => 0xFF,         // both columns, all rows: ⣿
            (true, false) => 0x47 | 0x80, // left column full, right bottom: ⣧
            (false, _) => 0xC0,           // bottom dots only: ⣀
        };
        let ch = char::from_u32(0x2800 + u32::from(bits)).unwrap_or(' ');
        if left {
            filled.push(ch);
        } else {
            empty.push(ch);
        }
    }
    (filled, empty)
}

/// One row pair of the usage panel: label, right-aligned value, then the
/// percentage and the braille bar.
struct UsageBlock {
    label: &'static str,
    value: String,
    pct: f32,
    color: (u8, u8, u8),
    /// Hide priority: lower ranks are kept when the panel is short
    /// (hide order: Buffers → Free → Swap, PROMT.md §7).
    rank: u8,
}

/// The bottom-left panel: memory and swap summary with braille bars.
pub struct UsagePanel<'a> {
    pub mem: &'a MemInfo,
    pub unit: MemoryUnit,
    pub focused: bool,
}

impl Widget for UsagePanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = panel::panel(panel::usage_title(), self.focused);
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.is_empty() {
            return;
        }
        let width = inner.width as usize;
        let slots = inner.height as usize / 2; // two lines per block

        let mut blocks = usage_blocks(self.mem, self.unit);
        blocks.retain(|b| b.rank < slots as u8);

        let mut lines = Vec::with_capacity(blocks.len() * 2);
        for block in blocks {
            let available = width.saturating_sub(block.label.width());
            let value = if block.value.width() > available {
                let mut truncated = block.value.chars().take(available.saturating_sub(1)).collect::<String>();
                if available > 0 { truncated.push('…'); }
                truncated
            } else {
                block.value
            };
            let pad = width.saturating_sub(block.label.width() + value.width());
            lines.push(Line::from(vec![
                Span::styled(block.label.to_string(), Style::new().fg(theme::color(theme::TEXT))),
                Span::raw(" ".repeat(pad)),
                Span::styled(value, Style::new().fg(theme::color(theme::TEXT))),
            ]));
            let pct_str = format!("  {:.0}%  ", block.pct);
            let (filled, empty) = bar_parts(block.pct, width.saturating_sub(pct_str.width()));
            let color = Style::new().fg(theme::color(block.color));
            lines.push(Line::from(vec![
                Span::styled(pct_str, color),
                Span::styled(filled, color),
                Span::styled(empty, Style::new().fg(theme::color(theme::BAR_EMPTY))),
            ]));
        }
        Paragraph::new(lines).render(inner, buf);
    }
}

/// Blocks in display order (PROMT.md §7): Total, Used, Available, Cached,
/// Buffers, Free, Swap. Ranks implement the hide order.
fn usage_blocks(mem: &MemInfo, unit: MemoryUnit) -> Vec<UsageBlock> {
    let total = mem.total;
    let pct_of = |part: u64| {
        if total == 0 {
            0.0
        } else {
            part as f32 / total as f32 * 100.0
        }
    };
    let swap_pct = if mem.swap_total == 0 {
        0.0
    } else {
        mem.swap_used() as f32 / mem.swap_total as f32 * 100.0
    };
    vec![
        UsageBlock {
            label: "Total:",
            value: unit.format(total),
            pct: pct_of(mem.used()),
            color: theme::TEXT,
            rank: 0,
        },
        UsageBlock {
            label: "Used:",
            value: unit.format(mem.used()),
            pct: pct_of(mem.used()),
            color: theme::USED,
            rank: 1,
        },
        UsageBlock {
            label: "Available:",
            value: unit.format(mem.available),
            pct: pct_of(mem.available),
            color: theme::AVAILABLE,
            rank: 2,
        },
        UsageBlock {
            label: "Cached:",
            value: unit.format(mem.cached),
            pct: pct_of(mem.cached),
            color: theme::CACHED,
            rank: 3,
        },
        UsageBlock {
            label: "Swap:",
            value: format!(
                "{} / {}",
                unit.format(mem.swap_used()),
                unit.format(mem.swap_total)
            ),
            pct: swap_pct,
            color: theme::FREE,
            rank: 4,
        },
        UsageBlock {
            label: "Free:",
            value: unit.format(mem.free),
            pct: pct_of(mem.free),
            color: theme::FREE,
            rank: 5,
        },
        UsageBlock {
            label: "Buffers:",
            value: unit.format(mem.buffers),
            pct: pct_of(mem.buffers),
            color: theme::BUFFERS,
            rank: 6,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_apply_to_all_values_without_changing_percentages() {
        let mem = MemInfo { total: 2 * 1024 * 1024, available: 1024 * 1024,
            swap_total: 1024 * 1024, swap_free: 512 * 1024, ..Default::default() };
        let gib = usage_blocks(&mem, MemoryUnit::GiB);
        let mib = usage_blocks(&mem, MemoryUnit::MiB);
        assert_eq!(gib[0].value, "2.0 GiB");
        assert_eq!(mib[0].value, "2048.0 MiB");
        assert_eq!(mib[4].value, "512.0 MiB / 1024.0 MiB");
        for (a, b) in gib.iter().zip(&mib) {
            assert_eq!(a.pct, b.pct);
            assert!(a.value.contains("GiB"));
            assert!(b.value.contains("MiB"));
        }
    }

    #[test]
    fn narrow_usage_panel_keeps_borders_intact() {
        let mem = MemInfo { total: 1024 * 1024 * 64, ..Default::default() };
        let area = Rect::new(0, 0, 16, 20);
        let mut buf = Buffer::empty(area);
        UsagePanel { mem: &mem, unit: MemoryUnit::MiB, focused: false }.render(area, &mut buf);
        assert!((1..area.width - 1).any(|x| buf[(x, 1)].symbol() == "…"));
        for y in 1..area.height - 1 {
            assert_eq!(buf[(area.width - 1, y)].symbol(), "│");
        }
    }

    #[test]
    fn full_bar_is_all_filled_cells() {
        let (filled, empty) = bar_parts(100.0, 4);
        assert_eq!(filled, "⣿⣿⣿⣿");
        assert_eq!(empty, "");
    }

    #[test]
    fn empty_bar_is_bottom_dots() {
        let (filled, empty) = bar_parts(0.0, 4);
        assert_eq!(filled, "");
        assert_eq!(empty, "⣀⣀⣀⣀");
    }

    #[test]
    fn half_bar_splits_in_the_middle() {
        let (filled, empty) = bar_parts(50.0, 4);
        assert_eq!(filled, "⣿⣿");
        assert_eq!(empty, "⣀⣀");
    }

    #[test]
    fn sub_column_precision() {
        // 12.5% of 4 cells = 1 of 8 sub-columns: left half of the first cell
        // full, the "empty" right half shows the bottom dot (⣀ style).
        let (filled, empty) = bar_parts(12.5, 4);
        assert_eq!(filled, "⣇");
        assert_eq!(empty, "⣀⣀⣀");
        assert_eq!(filled.chars().count() + empty.chars().count(), 4);
    }

    #[test]
    fn pct_is_clamped() {
        let (filled, _) = bar_parts(150.0, 2);
        assert_eq!(filled, "⣿⣿");
        let (filled2, _) = bar_parts(-10.0, 2);
        assert_eq!(filled2, "");
    }
}
