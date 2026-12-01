//! Modal dialogs rendered above the process panels.
use ratatui::{Frame, layout::Rect, widgets::{Block, Borders, BorderType, Clear, Paragraph, Wrap}};
use crate::app::{Overlay, Signal};

pub fn render(frame: &mut Frame, area: Rect, overlay: &Overlay) {
    let width = area.width.min(76);
    let height = area.height.min(22);
    let rect = Rect::new(area.x + (area.width - width) / 2, area.y + (area.height - height) / 2, width, height);
    let (title, text, scroll) = match overlay {
        Overlay::Help { scroll } => (" Help ", "1/2/3: focus panel\nUp/Down, PgUp/PgDn, Home/End: select\nLeft/Right: sort; r: reverse\nf: filter (Enter apply, Esc cancel)\nt: tree; +/-: update interval\nm: toggle GiB/MiB (memory panels)\nEnter: process info; k: signals\nh: help; q/Esc: close or quit\nCtrl+C: quit\nMouse: select, scroll, +/- interval\nUp/Down: scroll this dialog".to_string(), *scroll),
        Overlay::Info { process, scroll } => (" Process info ", format!("PID: {}\nPPID: {}\nUser: {}\nRSS: {}\nVmSize: {}\nCommand: {}\n\nUp/Down: scroll; Esc: close", process.pid, process.ppid, if process.user.is_empty() { "unavailable" } else { &process.user }, crate::ui::theme::format_size(process.rss_kib), process.vmsize_kib.map(crate::ui::theme::format_size).unwrap_or_else(|| "unavailable".into()), if process.command.is_empty() { "unavailable" } else { &process.command }), *scroll),
        Overlay::Signals { process, selected } => (" Select signal ", format!("PID: {} ({})\n\n{}\n\nUp/Down: choose; Enter: continue; Esc: cancel", process.pid, process.name, Signal::ALL.iter().enumerate().map(|(i, s)| format!("{} {}", if i == *selected { ">" } else { " " }, s.name())).collect::<Vec<_>>().join("\n")), 0),
        Overlay::Confirm { process, signal } => (" Confirm signal ", format!("Send {} to PID {} ({})?\n\nPress y to confirm; n/Esc to cancel.", signal.name(), process.pid, process.name), 0),
        Overlay::Message(message) => (" Signal result ", message.clone(), 0),
    };
    frame.render_widget(Clear, rect);
    frame.render_widget(Paragraph::new(text).style(crate::ui::theme::root_style()).block(Block::default().title(title).borders(Borders::ALL).border_type(BorderType::Rounded)).wrap(Wrap { trim: false }).scroll((scroll, 0)), rect);
}
