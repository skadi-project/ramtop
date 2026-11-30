//! Ring-buffer histories for the graphs (PROMT.md §2).

use std::collections::{HashMap, HashSet, VecDeque};

/// Capacity of the RAM/swap ring buffers: comfortably above any realistic
/// terminal width (the spec requires at least 300 points).
pub const GRAPH_CAPACITY: usize = 1024;
/// History depth per process (spec: last 10 measurements).
pub const PROC_HISTORY_LEN: usize = 10;

/// Ring buffer of percentage samples for the RAM/swap graphs.
pub struct History {
    samples: VecDeque<f32>,
    capacity: usize,
}

// Readers are consumed by the panels stage (PROMT.md §6).
#[allow(dead_code)]
impl History {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Appends a sample, dropping the oldest one when the buffer is full.
    pub fn push(&mut self, value: f32) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }

    /// Samples from oldest to newest; the graph area is filled on the right.
    pub fn samples(&self) -> &VecDeque<f32> {
        &self.samples
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

/// Last `max_len` RSS values per PID; entries of finished processes are
/// removed by [`ProcHistory::retain_pids`].
pub struct ProcHistory {
    rss: HashMap<u32, VecDeque<u64>>,
    max_len: usize,
}

impl ProcHistory {
    pub fn new(max_len: usize) -> Self {
        Self {
            rss: HashMap::new(),
            max_len,
        }
    }

    /// Appends one RSS measurement for the process.
    pub fn update(&mut self, pid: u32, rss_kib: u64) {
        let history = self
            .rss
            .entry(pid)
            .or_insert_with(|| VecDeque::with_capacity(self.max_len));
        if history.len() == self.max_len {
            history.pop_front();
        }
        history.push_back(rss_kib);
    }

    /// Drops histories of processes that are no longer alive.
    pub fn retain_pids(&mut self, alive: &HashSet<u32>) {
        self.rss.retain(|pid, _| alive.contains(pid));
    }

    /// Samples of one PID for its sparkline (panels stage).
    #[allow(dead_code)]
    pub fn get(&self, pid: u32) -> Option<&VecDeque<u64>> {
        self.rss.get(&pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_is_a_ring_buffer() {
        let mut history = History::new(3);
        for v in [10.0, 20.0, 30.0, 40.0, 50.0] {
            history.push(v);
        }
        assert_eq!(history.len(), 3);
        let samples: Vec<f32> = history.samples().iter().copied().collect();
        assert_eq!(samples, vec![30.0, 40.0, 50.0]); // oldest dropped
    }

    #[test]
    fn empty_history() {
        let history = History::new(4);
        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
    }

    #[test]
    fn proc_history_keeps_last_n() {
        let mut history = ProcHistory::new(3);
        for v in [100, 200, 300, 400, 500] {
            history.update(7, v);
        }
        let samples: Vec<u64> = history.get(7).unwrap().iter().copied().collect();
        assert_eq!(samples, vec![300, 400, 500]);
    }

    #[test]
    fn proc_history_tracks_pids_independently() {
        let mut history = ProcHistory::new(10);
        history.update(1, 10);
        history.update(2, 20);
        history.update(1, 11);
        assert_eq!(history.get(1).unwrap().len(), 2);
        assert_eq!(history.get(2).unwrap().len(), 1);
    }

    #[test]
    fn proc_history_drops_dead_pids() {
        let mut history = ProcHistory::new(10);
        history.update(1, 10);
        history.update(2, 20);
        let alive: HashSet<u32> = [2u32].into_iter().collect();
        history.retain_pids(&alive);
        assert!(history.get(1).is_none());
        assert!(history.get(2).is_some());
    }
}
