//! Application state shared between the event loop and the UI.

use std::collections::HashSet;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::data::history::{History, ProcHistory, GRAPH_CAPACITY, PROC_HISTORY_LEN};
use crate::data::Snapshot;
use crate::event::AppEvent;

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

/// Mutable state of the whole application.
pub struct AppState {
    /// Panel that receives keyboard input (selection etc.).
    pub focus: Panel,
    /// Set when the main loop should exit.
    pub quit: bool,
    /// Update interval of the collector thread; changed at runtime by
    /// `+`/`-` keys and title clicks (controls stage).
    #[allow(dead_code)] // consumed by the controls stage
    pub interval_ms: Arc<AtomicU64>,
    /// Latest snapshot received from the collector thread.
    pub data: Option<Snapshot>,
    /// Index of the selected process in the display order.
    #[allow(dead_code)] // consumed by the controls stage (keyboard/mouse)
    pub selected: usize,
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
            focus: Panel::Proc,
            quit: false,
            interval_ms,
            data: None,
            selected: 0,
            ram_history: History::new(GRAPH_CAPACITY),
            swap_history: History::new(GRAPH_CAPACITY),
            proc_history: ProcHistory::new(PROC_HISTORY_LEN),
        }
    }

    /// Applies a terminal event. The UI is redrawn after every event.
    pub fn on_event(&mut self, event: &AppEvent) {
        match event {
            AppEvent::Key(key) => self.on_key(*key),
            AppEvent::Mouse(_) => {} // mouse handling arrives with the process panel
            AppEvent::Resize => {}   // the frame is redrawn on every event anyway
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('1') => self.focus = Panel::Mem,
            KeyCode::Char('2') => self.focus = Panel::Usage,
            KeyCode::Char('3') => self.focus = Panel::Proc,
            _ => {}
        }
    }

    /// Stores the latest collector snapshot and maintains the histories.
    /// The process list is stored pre-sorted by memory descending — the
    /// default display order (PROMT.md §8), so the UI never re-sorts.
    pub fn apply_snapshot(&mut self, mut snapshot: Snapshot) {
        snapshot
            .processes
            .sort_by(|a, b| b.rss_kib.cmp(&a.rss_kib).then(a.pid.cmp(&b.pid)));

        let alive: HashSet<u32> = snapshot.processes.iter().map(|p| p.pid).collect();
        self.ram_history.push(snapshot.ram_pct());
        self.swap_history.push(snapshot.swap_pct());
        for process in &snapshot.processes {
            self.proc_history.update(process.pid, process.rss_kib);
        }
        self.proc_history.retain_pids(&alive);
        self.data = Some(snapshot);
    }

    /// Current collector interval (for the mem panel title).
    pub fn interval_ms(&self) -> u64 {
        self.interval_ms
            .load(std::sync::atomic::Ordering::Relaxed)
    }
}
