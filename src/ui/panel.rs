//! Shared panel framing: a rounded border with the title built into the top
//! border line and the hotkey digit highlighted in red.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};

use super::theme;

/// Builds a standard panel: rounded border, the title embedded in the top
/// border line; the border is slightly lighter while the panel is focused.
pub fn panel(title: Line<'static>, focused: bool) -> Block<'static> {
    let border = if focused {
        theme::BORDER_FOCUSED
    } else {
        theme::BORDER
    };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme::color(border)))
        .title(title)
}

/// Title of the `¹mem` shape: a red superscript hotkey digit, then the name.
fn hotkey_title(digit: &'static str, name: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(digit, Style::new().fg(theme::color(theme::HOTKEY))),
        Span::styled(name, Style::new().fg(theme::color(theme::TEXT))),
    ])
}

/// Titles of the three panels (PROMT.md §4); the digit is the focus hotkey.
pub fn mem_title() -> Line<'static> {
    hotkey_title("¹", "mem")
}

pub fn usage_title() -> Line<'static> {
    hotkey_title("²", "usage")
}

pub fn proc_title() -> Line<'static> {
    hotkey_title("³", "proc")
}
