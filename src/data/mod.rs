//! Background collection of system and process data from `/proc`.
//!
//! A dedicated thread polls `/proc` on a fixed interval and sends snapshots
//! to the UI through an mpsc channel.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Default update interval of the collector thread.
pub const DEFAULT_INTERVAL_MS: u64 = 1000;
/// Bounds for the on-the-fly interval change (`+` / `-`).
pub const MIN_INTERVAL_MS: u64 = 250;
pub const MAX_INTERVAL_MS: u64 = 5000;

/// One polling cycle of system and process data.
///
/// Fields appear as the data stage implements `/proc` parsing.
pub struct Snapshot;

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
    loop {
        if tx.send(collect()).is_err() {
            return; // the UI dropped its receiver — quit
        }
        let interval = interval_ms
            .load(Ordering::Relaxed)
            .clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS);
        thread::sleep(Duration::from_millis(interval));
    }
}

/// Collects one snapshot from `/proc`.
///
/// Real parsing (`/proc/meminfo`, `/proc/<pid>/`) arrives in the data stage.
fn collect() -> Snapshot {
    Snapshot
}
