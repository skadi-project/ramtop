//! Shared panel framing: a rounded border with the title built into the top
//! border line and the hotkey digit highlighted in red.

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};

// Placeholder palette — replaced by `ui/theme.rs` in the theme stage.
const BORDER: Color = Color::DarkGray;
const BORDER_FOCUSED: Color = Color::Gray;
const HOTKEY: Color = Color::Red;
const TITLE: Color = Color::Gray;

/// Builds a standard panel: rounded border, the title embedded in the top
/// border line; the border is slightly lighter while the panel is focused.
pub fn panel(title: Line<'static>, focused: bool) -> Block<'static> {
    let border = if focused { BORDER_FOCUSED } else { BORDER };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
        .title(title)
}

/// Title of the `¹mem` shape: a red superscript hotkey digit, then the name.
fn hotkey_title(digit: &'static str, name: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(digit, Style::new().fg(HOTKEY)),
        Span::styled(name, Style::new().fg(TITLE)),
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
