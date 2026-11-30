//! Parsing of `/proc/meminfo` into [`MemInfo`].
//!
//! Parsers are pure functions of the file text, so they can be tested
//! without `/proc` (PROMT.md §2).

/// Memory values from `/proc/meminfo`, in KiB as reported by the kernel.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[allow(dead_code)] // fields are rendered by the panels stage
pub struct MemInfo {
    pub total: u64,
    pub free: u64,
    pub available: u64,
    pub buffers: u64,
    /// `Cached + SReclaimable` (the reclaimable slab counts as cache).
    pub cached: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

impl MemInfo {
    /// `Used = MemTotal − MemAvailable` (PROMT.md §2).
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }

    /// Swap used according to `SwapTotal − SwapFree`.
    pub fn swap_used(&self) -> u64 {
        self.swap_total.saturating_sub(self.swap_free)
    }
}

/// Parses the content of `/proc/meminfo`. Unknown or malformed lines are
/// ignored; missing fields stay `0`.
pub fn parse(text: &str) -> MemInfo {
    let mut info = MemInfo::default();
    for line in text.lines() {
        let Some((key, value)) = split_field(line) else {
            continue;
        };
        match key {
            "MemTotal" => info.total = value,
            "MemFree" => info.free = value,
            "MemAvailable" => info.available = value,
            "Buffers" => info.buffers = value,
            "Cached" => info.cached = value,
            "SReclaimable" => info.cached += value,
            "SwapTotal" => info.swap_total = value,
            "SwapFree" => info.swap_free = value,
            _ => {}
        }
    }
    info
}

/// `MemTotal:       16384000 kB` → `("MemTotal", 16384000)`.
fn split_field(line: &str) -> Option<(&str, u64)> {
    let (key, rest) = line.split_once(':')?;
    let value = rest.split_whitespace().next()?;
    Some((key.trim(), value.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
MemTotal:       32882164 kB
MemFree:         3163044 kB
MemAvailable:   21856108 kB
Buffers:         1395316 kB
Cached:         15697964 kB
SwapCached:            0 kB
Active:         14124412 kB
Inactive:       10398464 kB
SwapTotal:       8388604 kB
SwapFree:        6288512 kB
HugePages_Total:       0
SReclaimable:     318732 kB
Shmem:            123456 kB
Malloced: garbage
line without colon
:
MemFreeAgain: 1 kB
";

    #[test]
    fn parses_all_needed_fields() {
        let info = parse(SAMPLE);
        assert_eq!(info.total, 32_882_164);
        assert_eq!(info.free, 3_163_044);
        assert_eq!(info.available, 21_856_108);
        assert_eq!(info.buffers, 1_395_316);
        assert_eq!(info.swap_total, 8_388_604);
        assert_eq!(info.swap_free, 6_288_512);
    }

    #[test]
    fn cached_includes_sreclaimable() {
        let info = parse(SAMPLE);
        assert_eq!(info.cached, 15_697_964 + 318_732);
    }

    #[test]
    fn used_is_total_minus_available() {
        let info = parse(SAMPLE);
        assert_eq!(info.used(), 32_882_164 - 21_856_108);
        assert_eq!(info.swap_used(), 8_388_604 - 6_288_512);
    }

    #[test]
    fn ignores_unknown_and_malformed_lines() {
        let info = parse(SAMPLE);
        // Only the specified fields were touched by the parser.
        assert_eq!(parse("MemTotal: 10 kB"), MemInfo { total: 10, ..MemInfo::default() });
        assert_eq!(parse(""), MemInfo::default());
        assert_eq!(parse("garbage"), MemInfo::default());
        // `MemFreeAgain` must not be mistaken for `MemFree`.
        let mixed = parse("MemFree: 5 kB\nMemFreeAgain: 9 kB\n");
        assert_eq!(mixed.free, 5);
    }

    #[test]
    fn saturating_used_when_available_missing() {
        let info = parse("MemTotal: 10 kB\n");
        assert_eq!(info.used(), 10);
    }
}
