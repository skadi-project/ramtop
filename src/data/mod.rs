//! Background collection of system and process data from `/proc`
//! (PROMT.md §2).
//!
//! A dedicated thread polls `/proc` on a fixed interval and sends snapshots
//! to the UI through an mpsc channel.

pub mod history;
pub mod meminfo;
pub mod process;

use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::data::meminfo::MemInfo;
use crate::data::process::Process;

/// Default update interval of the collector thread.
pub const DEFAULT_INTERVAL_MS: u64 = 1000;
/// Bounds for the on-the-fly interval change (`+` / `-`).
pub const MIN_INTERVAL_MS: u64 = 250;
pub const MAX_INTERVAL_MS: u64 = 5000;

/// One polling cycle of system and process data.
#[derive(Debug, Clone)]
#[allow(dead_code)] // fields are rendered by the panels stage
pub struct Snapshot {
    pub mem: MemInfo,
    /// Whole seconds from `/proc/uptime`.
    pub uptime_seconds: u64,
    pub processes: Vec<Process>,
}

impl Snapshot {
    /// Percent of `MemTotal` in use (0–100); 0 when the total is unknown.
    pub fn ram_pct(&self) -> f32 {
        pct(self.mem.used(), self.mem.total)
    }

    /// Percent of `SwapTotal` in use (0–100); 0 when the total is unknown.
    pub fn swap_pct(&self) -> f32 {
        pct(self.mem.swap_used(), self.mem.swap_total)
    }
}

fn pct(part: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (part as f32 / total as f32) * 100.0
    }
}

/// Reads `/proc/uptime` (`"12345.67 89012.34"`) → whole seconds.
pub fn parse_uptime(text: &str) -> Option<u64> {
    let seconds = text.split_whitespace().next()?;
    seconds.split('.').next()?.parse().ok()
}

/// Spawns the collector thread; returns the receiver of its snapshots.
///
/// The interval is read from `interval_ms` on every cycle, so the UI can
/// change it at runtime (`+` / `-` keys, 250–5000 ms).
pub fn spawn_collector(interval_ms: Arc<AtomicU64>) -> Receiver<Snapshot> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("collector".into())
        .spawn(move || collector_loop(tx, interval_ms))
        .expect("failed to spawn the collector thread");
    rx
}

fn collector_loop(tx: mpsc::Sender<Snapshot>, interval_ms: Arc<AtomicU64>) {
    // /etc/passwd is parsed once at startup and cached (PROMT.md §2).
    let users = process::Users::load();
    let page_size = page_size();
    loop {
        if tx.send(collect(page_size, &users)).is_err() {
            return; // the UI dropped its receiver — quit
        }
        let started = Instant::now();
        loop {
            let interval = interval_ms.load(Ordering::Relaxed).clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS);
            let remaining = Duration::from_millis(interval).saturating_sub(started.elapsed());
            if remaining.is_zero() { break; }
            thread::sleep(remaining.min(Duration::from_millis(50)));
        }
    }
}

/// Collects one snapshot from `/proc`.
fn collect(page_size: u64, users: &process::Users) -> Snapshot {
    let mem = fs::read_to_string("/proc/meminfo")
        .map(|text| meminfo::parse(&text))
        .unwrap_or_default();
    let uptime_seconds = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| parse_uptime(&text))
        .unwrap_or(0);
    let processes = list_processes(page_size, users);
    Snapshot {
        mem,
        uptime_seconds,
        processes,
    }
}

/// Lists all processes. Processes that vanish between listing and reading
/// are silently skipped (PROMT.md §2).
fn list_processes(page_size: u64, users: &process::Users) -> Vec<Process> {
    let mut processes = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return processes;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Ok(pid) = file_name.to_str().unwrap_or("").parse::<u32>() else {
            continue; // not a PID directory (/proc/acpi, /proc/cpuinfo, ...)
        };
        if let Some(process) = process::read_process(pid, &entry.path(), page_size, users) {
            processes.push(process);
        }
    }
    processes
}

/// Kernel page size in bytes, for the `statm` fallback.
fn page_size() -> u64 {
    // SAFETY: `sysconf` with `_SC_PAGESIZE` is a plain numeric query.
    let value = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if value > 0 {
        value as u64
    } else {
        4096
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_uptime() {
        assert_eq!(parse_uptime("12345.67 89012.34"), Some(12345));
        assert_eq!(parse_uptime("42 42"), Some(42));
        assert_eq!(parse_uptime(""), None);
        assert_eq!(parse_uptime("garbage"), None);
    }

    #[test]
    fn percentages_are_computed_from_meminfo() {
        let snapshot = Snapshot {
            mem: MemInfo {
                total: 200,
                available: 100,
                ..MemInfo::default()
            },
            uptime_seconds: 0,
            processes: Vec::new(),
        };
        assert!((snapshot.ram_pct() - 50.0).abs() < 1e-6);
        assert_eq!(snapshot.swap_pct(), 0.0); // no swap configured
    }

    #[test]
    fn percentage_guards_zero_total() {
        let snapshot = Snapshot {
            mem: MemInfo::default(),
            uptime_seconds: 0,
            processes: Vec::new(),
        };
        assert_eq!(snapshot.ram_pct(), 0.0);
    }

    /// Runs against the real `/proc` on any Linux machine: the collector
    /// must return plausible, self-consistent data.
    #[test]
    fn collect_reads_live_proc() {
        let snapshot = collect(4096, &process::Users::load());
        assert!(snapshot.mem.total > 0, "MemTotal must be positive");
        assert!(snapshot.mem.used() <= snapshot.mem.total);
        assert!(!snapshot.processes.is_empty(), "at least one process runs");
        assert!(
            snapshot.processes.iter().any(|p| !p.name.is_empty()),
            "processes must have names"
        );
    }
}
