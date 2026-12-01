//! Application state shared between the event loop and the UI.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use crate::data::process::Process;

use crate::data::history::{History, ProcHistory, GRAPH_CAPACITY, PROC_HISTORY_LEN};
use crate::data::Snapshot;
use crate::event::AppEvent;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MemoryUnit {
    #[default]
    GiB,
    MiB,
}

impl MemoryUnit {
    pub fn format(self, kib: u64) -> String {
        let (divisor, suffix) = match self {
            Self::GiB => (1024.0 * 1024.0, "GiB"),
            Self::MiB => (1024.0, "MiB"),
        };
        format!("{:.1} {suffix}", kib as f64 / divisor)
    }

    fn toggle(self) -> Self {
        match self { Self::GiB => Self::MiB, Self::MiB => Self::GiB }
    }
}

/// Which of the three panels currently has keyboard focus.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    /// Memory graph panel (top).
    Mem,
    /// Memory usage panel (bottom left).
    Usage,
    /// Process table panel (bottom right).
    Proc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort { Mem, Pid, Name, User }
impl Sort {
    pub fn name(self) -> &'static str { match self { Self::Mem => "mem", Self::Pid => "pid", Self::Name => "name", Self::User => "user" } }
    fn step(self, delta: i32) -> Self {
        let modes = [Self::Mem, Self::Pid, Self::Name, Self::User];
        let index = modes.iter().position(|&s| s == self).unwrap_or(0) as i32;
        modes[(index + delta).rem_euclid(modes.len() as i32) as usize]
    }
}

/// One row in the derived process view.
#[derive(Clone)]
pub struct ProcessRow { pub process: Process, pub prefix: String }

/// Mutable state of the whole application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal { Term, Kill, Int, Hup }
impl Signal {
    pub const ALL: [Self; 4] = [Self::Term, Self::Kill, Self::Int, Self::Hup];
    pub fn name(self) -> &'static str { match self { Self::Term => "SIGTERM", Self::Kill => "SIGKILL", Self::Int => "SIGINT", Self::Hup => "SIGHUP" } }
    fn number(self) -> i32 { match self { Self::Term => libc::SIGTERM, Self::Kill => libc::SIGKILL, Self::Int => libc::SIGINT, Self::Hup => libc::SIGHUP } }
}
pub enum Overlay {
    Help { scroll: u16 }, Info { process: Process, scroll: u16 },
    Signals { process: Process, selected: usize },
    Confirm { process: Process, signal: Signal },
    Message(String),
}

pub struct AppState {
    pub memory_unit: MemoryUnit,
    /// Panel that receives keyboard input (selection etc.).
    pub focus: Panel,
    /// Set when the main loop should exit.
    pub quit: bool,
    /// Update interval of the collector thread; changed at runtime by
    /// `+`/`-` keys and title clicks (controls stage).
    pub interval_ms: Arc<AtomicU64>,
    /// Latest snapshot received from the collector thread.
    pub data: Option<Snapshot>,
    /// Index of the selected process in the display order.
    pub selected: usize,
    pub sort: Sort,
    pub reverse: bool,
    pub tree: bool,
    pub filter: String,
    pub editing_filter: Option<String>,
    pub rows: Vec<ProcessRow>,
    pub area: Rect,
    pub overlay: Option<Overlay>,
    /// Ring history of RAM usage percentages for the mem-graph.
    #[allow(dead_code)] // rendered by the panels stage
    pub ram_history: History,
    /// Ring history of swap usage percentages for the mem-graph.
    #[allow(dead_code)] // rendered by the panels stage
    pub swap_history: History,
    /// Last RSS measurements per PID for the table sparklines.
    #[allow(dead_code)] // rendered by the panels stage
    pub proc_history: ProcHistory,
}

impl AppState {
    pub fn new(interval_ms: Arc<AtomicU64>) -> Self {
        Self {
            // Keep the memory-consumption view visible when a small terminal
            // can show only one panel; keys 2/3 can replace it explicitly.
            memory_unit: MemoryUnit::default(),
            focus: Panel::Mem,
            quit: false,
            interval_ms,
            data: None,
            selected: 0,
            sort: Sort::Mem, reverse: false, tree: false, filter: String::new(),
            editing_filter: None, rows: Vec::new(), area: Rect::default(), overlay: None,
            ram_history: History::new(GRAPH_CAPACITY),
            swap_history: History::new(GRAPH_CAPACITY),
            proc_history: ProcHistory::new(PROC_HISTORY_LEN),
        }
    }

    pub fn on_event(&mut self, event: &AppEvent) {
        match event {
            AppEvent::Key(key) if key.kind != KeyEventKind::Release => self.on_key(*key),
            AppEvent::Mouse(mouse) => self.on_mouse(*mouse),
            _ => {}
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) { self.quit = true; return; }
        if self.overlay.is_some() { self.overlay_key(key.code); return; }
        if let Some(input) = &mut self.editing_filter {
            match key.code {
                KeyCode::Esc => self.editing_filter = None,
                KeyCode::Enter => { self.filter = self.editing_filter.take().unwrap_or_default(); self.rebuild(); },
                KeyCode::Backspace => { input.pop(); },
                KeyCode::Char(c) if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => input.push(c),
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('m') if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => self.memory_unit = self.memory_unit.toggle(),
            KeyCode::Char('h') => self.overlay = Some(Overlay::Help { scroll: 0 }),
            KeyCode::Char('1') => self.focus = Panel::Mem,
            KeyCode::Char('2') => self.focus = Panel::Usage,
            KeyCode::Char('3') => self.focus = Panel::Proc,
            KeyCode::Char('+') | KeyCode::Char('=') => self.change_interval(true),
            KeyCode::Char('-') => self.change_interval(false),
            _ if self.focus != Panel::Proc => {},
            KeyCode::Enter => { if let Some(row) = self.rows.get(self.selected) { self.overlay = Some(Overlay::Info { process: row.process.clone(), scroll: 0 }); } },
            KeyCode::Char('k') => { if let Some(row) = self.rows.get(self.selected) { self.overlay = Some(Overlay::Signals { process: row.process.clone(), selected: 0 }); } },
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.select(self.selected.saturating_add(1)),
            KeyCode::PageUp => self.selected = self.selected.saturating_sub(self.visible_rows().max(1)),
            KeyCode::PageDown => self.select(self.selected.saturating_add(self.visible_rows().max(1))),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.select(usize::MAX),
            KeyCode::Left => { self.sort = self.sort.step(-1); self.rebuild(); },
            KeyCode::Right => { self.sort = self.sort.step(1); self.rebuild(); },
            KeyCode::Char('r') => { self.reverse = !self.reverse; self.rebuild(); },
            KeyCode::Char('t') => { self.tree = !self.tree; self.rebuild(); },
            KeyCode::Char('f') => self.editing_filter = Some(self.filter.clone()),
            _ => {}
        }
    }

    fn overlay_key(&mut self, key: KeyCode) {
        let Some(overlay) = self.overlay.take() else { return; };
        self.overlay = match (overlay, key) {
            (_, KeyCode::Esc | KeyCode::Char('q')) => None,
            (Overlay::Help { scroll }, KeyCode::Down) => Some(Overlay::Help { scroll: scroll.saturating_add(1) }),
            (Overlay::Help { scroll }, KeyCode::Up) => Some(Overlay::Help { scroll: scroll.saturating_sub(1) }),
            (Overlay::Info { process, scroll }, KeyCode::Down) => Some(Overlay::Info { process, scroll: scroll.saturating_add(1) }),
            (Overlay::Info { process, scroll }, KeyCode::Up) => Some(Overlay::Info { process, scroll: scroll.saturating_sub(1) }),
            (Overlay::Signals { process, selected }, KeyCode::Down) => Some(Overlay::Signals { process, selected: (selected + 1).min(Signal::ALL.len() - 1) }),
            (Overlay::Signals { process, selected }, KeyCode::Up) => Some(Overlay::Signals { process, selected: selected.saturating_sub(1) }),
            (Overlay::Signals { process, selected }, KeyCode::Enter) => Some(Overlay::Confirm { process, signal: Signal::ALL[selected] }),
            (Overlay::Confirm { process, signal }, KeyCode::Char('y' | 'Y')) => Some(Overlay::Message(match send_signal(&process, signal) {
                Ok(()) => format!("{} sent to PID {}.\nEsc: close", signal.name(), process.pid),
                Err(e) => format!("Could not send {} to PID {}: {}\nEsc: close", signal.name(), process.pid, e),
            })),
            (Overlay::Confirm { process, .. }, KeyCode::Char('n' | 'N')) => Some(Overlay::Signals { process, selected: 0 }),
            (overlay, _) => Some(overlay),
        };
    }

    fn select(&mut self, index: usize) { self.selected = index.min(self.rows.len().saturating_sub(1)); }
    fn visible_rows(&self) -> usize { crate::ui::panel_areas_for(self.area, self.focus).map_or(0, |(_, _, p)| p.height.saturating_sub(3 + u16::from(self.editing_filter.is_some())) as usize) }
    fn change_interval(&self, increase: bool) {
        use std::sync::atomic::Ordering;
        let old = self.interval_ms();
        let new = if increase { old.saturating_add(250) } else { old.saturating_sub(250) };
        self.interval_ms.store(new.clamp(crate::data::MIN_INTERVAL_MS, crate::data::MAX_INTERVAL_MS), Ordering::Relaxed);
    }
    fn on_mouse(&mut self, mouse: MouseEvent) {
        let Some((mem, _, proc)) = crate::ui::panel_areas_for(self.area, self.focus) else { return; };
        if self.editing_filter.is_some() || self.overlay.is_some() { return; }
        let inside = |r: Rect| mouse.column >= r.x && mouse.column < r.right() && mouse.row >= r.y && mouse.row < r.bottom();
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) if mouse.row == mem.y => {
                if let Some((minus, plus)) = crate::ui::interval_positions(mem, self.interval_ms()) {
                    if mouse.column == minus { self.change_interval(false); }
                    if mouse.column == plus { self.change_interval(true); }
                }
            },
            MouseEventKind::Down(MouseButton::Left) if inside(proc) => {
                self.focus = Panel::Proc;
                let first = proc.y.saturating_add(2);
                if mouse.column > proc.x && mouse.column < proc.right().saturating_sub(1) && mouse.row >= first && mouse.row < proc.bottom().saturating_sub(1) {
                    let offset = crate::ui::scroll_offset(self.selected, self.visible_rows(), self.rows.len());
                    let index = offset + (mouse.row - first) as usize;
                    if index < self.rows.len() { self.selected = index; }
                }
            },
            MouseEventKind::ScrollUp if inside(proc) => { self.focus = Panel::Proc; self.selected = self.selected.saturating_sub(3); },
            MouseEventKind::ScrollDown if inside(proc) => { self.focus = Panel::Proc; self.select(self.selected.saturating_add(3)); },
            _ => {}
        }
    }

    fn rebuild(&mut self) {
        let selected_pid = self.rows.get(self.selected).map(|r| r.process.pid);
        let Some(data) = &self.data else { self.rows.clear(); self.selected = 0; return; };
        let mut processes: Vec<Process> = data.processes.iter().filter(|p| p.name.to_lowercase().contains(&self.filter.to_lowercase())).cloned().collect();
        processes.sort_by(|a, b| {
            let order = match self.sort { Sort::Mem => b.rss_kib.cmp(&a.rss_kib), Sort::Pid => a.pid.cmp(&b.pid), Sort::Name => a.name.cmp(&b.name), Sort::User => a.user.cmp(&b.user) };
            (if self.reverse { order.reverse() } else { order }).then(a.pid.cmp(&b.pid))
        });
        self.rows = if self.tree { tree_rows(processes) } else { processes.into_iter().map(|process| ProcessRow { process, prefix: String::new() }).collect() };
        self.selected = selected_pid.and_then(|pid| self.rows.iter().position(|r| r.process.pid == pid)).unwrap_or(self.selected).min(self.rows.len().saturating_sub(1));
    }

    /// Stores the latest collector snapshot and maintains the histories.
    pub fn apply_snapshot(&mut self, snapshot: Snapshot) {

        let alive: HashSet<u32> = snapshot.processes.iter().map(|p| p.pid).collect();
        self.ram_history.push(snapshot.ram_pct());
        self.swap_history.push(snapshot.swap_pct());
        for process in &snapshot.processes {
            self.proc_history.update(process.pid, process.rss_kib);
        }
        self.proc_history.retain_pids(&alive);
        self.data = Some(snapshot);
        self.rebuild();
    }

    /// Current collector interval (for the mem panel title).
    pub fn interval_ms(&self) -> u64 {
        self.interval_ms
            .load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// Bind the target to a kernel process handle before verifying its start time.
fn send_signal(process: &Process, signal: Signal) -> std::io::Result<()> {
    use std::os::fd::{FromRawFd, OwnedFd, AsRawFd};
    let start = process.start_time.ok_or_else(|| std::io::Error::other("process identity unavailable"))?;
    let pid = i32::try_from(process.pid).ok().filter(|p| *p > 0).ok_or_else(|| std::io::Error::other("invalid PID"))?;
    // SAFETY: pidfd_open takes a positive PID and zero flags.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if fd < 0 { return Err(std::io::Error::last_os_error()); }
    // SAFETY: successful pidfd_open returned a new owned descriptor.
    let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
    if crate::data::process::read_start_time(std::path::Path::new(&format!("/proc/{pid}"))) != Some(start) {
        return Err(std::io::Error::other("process exited or PID was reused"));
    }
    // SAFETY: valid pidfd, supported signal, null siginfo and zero flags.
    let result = unsafe { libc::syscall(libc::SYS_pidfd_send_signal, fd.as_raw_fd(), signal.number(), std::ptr::null::<libc::siginfo_t>(), 0) };
    if result < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

/// Traverse sorted sibling groups iteratively; missing parents and cycles become roots.
fn tree_rows(processes: Vec<Process>) -> Vec<ProcessRow> {
    let indices: HashMap<u32, usize> = processes.iter().enumerate().map(|(i, p)| (p.pid, i)).collect();
    let mut children: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (i, p) in processes.iter().enumerate() {
        if p.pid != p.ppid && indices.contains_key(&p.ppid) { children.entry(p.ppid).or_default().push(i); } else { roots.push(i); }
    }
    let mut visited = HashSet::new();
    let mut rows = Vec::new();
    // A disconnected cycle has no root; visit its first member afterwards.
    let starts = roots.into_iter().chain(0..processes.len());
    for root in starts {
        if visited.contains(&root) { continue; }
        let mut stack = vec![(root, String::new(), false, true)];
        while let Some((idx, indent, last, is_root)) = stack.pop() {
            if !visited.insert(idx) { continue; }
            let prefix = if is_root { String::new() } else { format!("{}{}", indent, if last { "└─" } else { "├─" }) };
            let next_indent = if is_root { String::new() } else { format!("{}{}", indent, if last { "  " } else { "│ " }) };
            let p = &processes[idx];
            rows.push(ProcessRow { process: p.clone(), prefix });
            if let Some(kids) = children.get(&p.pid) {
                for (n, &child) in kids.iter().enumerate().rev() { stack.push((child, next_indent.clone(), n + 1 == kids.len(), false)); }
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyModifiers, MouseEventKind};
    use crate::data::meminfo::MemInfo;
    fn process(pid: u32, ppid: u32, name: &str, rss: u64) -> Process {
        Process { pid, ppid, name: name.into(), command: String::new(), user: format!("u{pid}"), uid: None, rss_kib: rss, vmsize_kib: None, start_time: None }
    }
    fn app() -> AppState {
        let mut a = AppState::new(Arc::new(AtomicU64::new(1000)));
        a.focus = Panel::Proc;
        a.area = Rect::new(0, 0, 120, 40);
        a.apply_snapshot(Snapshot { mem: MemInfo::default(), uptime_seconds: 0, processes: vec![process(1, 0, "root", 10), process(2, 1, "child", 30), process(3, 1, "other", 20)] });
        a
    }
    fn key(a: &mut AppState, k: KeyCode) { a.on_key(KeyEvent::new(k, KeyModifiers::NONE)); }
    fn ids(a: &AppState) -> Vec<u32> { a.rows.iter().map(|r| r.process.pid).collect() }
    #[test]
    fn memory_units_switch_globally_but_not_in_input_or_modals() {
        let mut a = app();
        assert_eq!(a.memory_unit, MemoryUnit::GiB);
        for focus in [Panel::Mem, Panel::Usage, Panel::Proc] {
            a.focus = focus;
            let before = a.memory_unit;
            key(&mut a, KeyCode::Char('m'));
            assert_ne!(a.memory_unit, before);
        }
        a.focus = Panel::Proc;
        key(&mut a, KeyCode::Char('f'));
        key(&mut a, KeyCode::Char('m'));
        assert_eq!(a.editing_filter.as_deref(), Some("m"));
        assert_eq!(a.memory_unit, MemoryUnit::MiB);
        key(&mut a, KeyCode::Esc);
        key(&mut a, KeyCode::Char('h'));
        key(&mut a, KeyCode::Char('m'));
        assert_eq!(a.memory_unit, MemoryUnit::MiB);
        assert_eq!(AppState::new(Arc::new(AtomicU64::new(1000))).memory_unit, MemoryUnit::GiB);
    }

    #[test]
    fn memory_unit_conversion() {
        assert_eq!(MemoryUnit::GiB.format(1024 * 1024), "1.0 GiB");
        assert_eq!(MemoryUnit::MiB.format(1024 * 1024), "1024.0 MiB");
        assert_eq!(MemoryUnit::MiB.format(512 * 1024), "512.0 MiB");
        assert_eq!(MemoryUnit::GiB.format(0), "0.0 GiB");
    }

    #[test]
    fn overlays_are_modal_and_require_confirmation() {
        let mut a = app();
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.overlay, Some(Overlay::Info { .. })));
        key(&mut a, KeyCode::Down);
        assert_eq!(a.selected, 0);
        key(&mut a, KeyCode::Esc);
        key(&mut a, KeyCode::Char('k'));
        key(&mut a, KeyCode::Down);
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.overlay, Some(Overlay::Confirm { signal: Signal::Kill, .. })));
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.overlay, Some(Overlay::Confirm { .. })));
        key(&mut a, KeyCode::Char('n'));
        assert!(matches!(a.overlay, Some(Overlay::Signals { .. })));
        key(&mut a, KeyCode::Esc);
        key(&mut a, KeyCode::Char('h'));
        assert!(matches!(a.overlay, Some(Overlay::Help { .. })));
    }
    #[test]
    fn signal_failure_is_shown_without_exiting() {
        let mut a = app();
        key(&mut a, KeyCode::Char('k'));
        key(&mut a, KeyCode::Enter);
        key(&mut a, KeyCode::Char('y'));
        assert!(matches!(&a.overlay, Some(Overlay::Message(message)) if message.contains("identity unavailable")));
        assert!(!a.quit);
        key(&mut a, KeyCode::Esc);
        assert!(a.overlay.is_none());
    }
    #[test]
    fn signal_child_and_reject_stale_identity() {
        use std::os::unix::process::ExitStatusExt;
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id();
        let dir = std::path::PathBuf::from(format!("/proc/{pid}"));
        let mut process = crate::data::process::read_process(pid, &dir, 4096, &crate::data::process::Users::load()).unwrap();
        process.start_time = process.start_time.map(|n| n + 1);
        assert!(send_signal(&process, Signal::Term).is_err());
        assert!(child.try_wait().unwrap().is_none());
        process.start_time = crate::data::process::read_start_time(&dir);
        let result = send_signal(&process, Signal::Term);
        if result.is_err() { let _ = child.kill(); }
        let status = child.wait().unwrap();
        result.unwrap();
        assert_eq!(status.signal(), Some(libc::SIGTERM));
        assert!(send_signal(&process, Signal::Term).is_err());
    }
    #[test]
    fn sorting_selection_and_reverse() {
        let mut a = app(); assert_eq!(ids(&a), [2,3,1]);
        key(&mut a, KeyCode::Down); key(&mut a, KeyCode::Right);
        assert_eq!(ids(&a), [1,2,3]); assert_eq!(a.rows[a.selected].process.pid, 3);
        key(&mut a, KeyCode::Char('r')); assert_eq!(ids(&a), [3,2,1]);
        key(&mut a, KeyCode::End); assert_eq!(a.selected, 2);
        key(&mut a, KeyCode::PageUp); assert_eq!(a.selected, 0);
        key(&mut a, KeyCode::PageDown); assert_eq!(a.selected, 2);
        key(&mut a, KeyCode::Home); assert_eq!(a.selected, 0);
    }
    #[test]
    fn filter_cancel_apply_empty_and_tree() {
        let mut a = app(); key(&mut a, KeyCode::Char('f')); key(&mut a, KeyCode::Char('x')); key(&mut a, KeyCode::Esc);
        assert!(a.filter.is_empty()); assert!(!a.quit);
        key(&mut a, KeyCode::Char('t')); assert_eq!(ids(&a), [1,2,3]); assert_eq!(a.rows[1].prefix, "├─"); assert_eq!(a.rows[2].prefix, "└─");
        key(&mut a, KeyCode::Char('f')); for c in "CHILD".chars() { key(&mut a, KeyCode::Char(c)); } key(&mut a, KeyCode::Enter);
        assert_eq!(ids(&a), [2]); assert_eq!(a.rows[0].prefix, "");
        key(&mut a, KeyCode::Char('f')); key(&mut a, KeyCode::Char('x')); key(&mut a, KeyCode::Enter); assert!(a.rows.is_empty()); assert_eq!(a.selected, 0);
    }
    #[test]
    fn mouse_and_interval_limits() {
        let mut a = app();
        let (_, _, proc) = crate::ui::panel_areas_for(a.area, a.focus).unwrap();
        let mouse = |kind, column, row| MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE };
        a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), proc.x + 2, proc.y + 3)); assert_eq!(a.selected, 1);
        a.on_mouse(mouse(MouseEventKind::ScrollDown, proc.x + 2, proc.y + 2)); assert_eq!(a.selected, 2);
        let (mem, _, _) = crate::ui::panel_areas_for(a.area, a.focus).unwrap();
        let (minus, plus) = crate::ui::interval_positions(mem, 1000).unwrap();
        a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), plus, mem.y)); assert_eq!(a.interval_ms(), 1250);
        a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), minus, mem.y)); assert_eq!(a.interval_ms(), 1000);
        for _ in 0..30 { key(&mut a, KeyCode::Char('-')); } assert_eq!(a.interval_ms(), 250);
        for _ in 0..30 { key(&mut a, KeyCode::Char('+')); } assert_eq!(a.interval_ms(), 5000);
    }
    #[test]
    fn collector_observes_shortened_interval() {
        let interval = Arc::new(AtomicU64::new(5000));
        let rx = crate::data::spawn_collector(Arc::clone(&interval));
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        interval.store(250, std::sync::atomic::Ordering::Relaxed);
        assert!(rx.recv_timeout(std::time::Duration::from_secs(2)).is_ok());
    }
    #[test]
    fn live_process_filter_and_tree() {
        let interval = Arc::new(AtomicU64::new(250));
        let rx = crate::data::spawn_collector(Arc::clone(&interval));
        let snapshot = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let current = snapshot.processes.iter().find(|p| p.pid == std::process::id()).unwrap();
        let name = current.name.clone();
        let mut a = AppState::new(interval);
        a.apply_snapshot(snapshot);
        a.filter = name;
        a.tree = true;
        a.rebuild();
        assert!(a.rows.iter().any(|r| r.process.pid == std::process::id()));
        assert!(a.rows.iter().all(|r| r.process.name.to_lowercase().contains(&a.filter.to_lowercase())));
    }
    #[test]
    fn cyclic_tree_is_finite() {
        let rows = tree_rows(vec![process(1, 2, "a", 0), process(2, 1, "b", 0)]);
        assert_eq!(rows.len(), 2);
    }
}
