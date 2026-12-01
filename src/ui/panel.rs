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

/// `²usage` — a red superscript hotkey digit, then the name.
pub fn usage_title() -> Line<'static> {
    Line::from(vec![
        Span::styled("²", Style::new().fg(theme::color(theme::HOTKEY))),
        Span::styled("usage", Style::new().fg(theme::color(theme::TEXT))),
    ])
}
