# Technical decisions

Log of non-trivial decisions: context → options → choice → reason. Append-only.

## D-001: Pin ratatui 0.29 + crossterm 0.28

**Date:** 2026-12-01
**Context:** PROMT.md specifies ratatui 0.29 + crossterm 0.28 and allows raising versions if the API is compatible. Newer releases exist, but their API differences were not verified against this spec.
**Options:** (1) pin the specified versions; (2) take the latest releases and adapt.
**Choice:** pin ratatui = "0.29", crossterm = "0.28".
**Reason:** the spec's examples match these versions; avoiding unverified API drift reduces risk. Revisit only if a needed feature is missing.

## D-002: No dedicated Tick event; recv deadline doubles as the timer

**Date:** 2026-12-01
**Context:** PROMT.md lists "tick" among event sources but forbids idle frame pumping (§10, §12: redraw only on event or new data).
**Options:** (1) the event thread emits periodic Tick events; (2) the main loop waits for terminal events with a recv_timeout deadline (200 ms) that acts as the timer, and drains snapshot channel via try_recv.
**Choice:** option 2.
**Reason:** the deadline wake-up covers all periodic needs (clock updates later); no redundant events or redraws; a redraw happens only when something actually changed.

## D-003: Collector interval shared via Arc&lt;AtomicU64&gt;

**Date:** 2026-12-01
**Context:** the update interval must change on the fly (250–5000 ms, `+`/`-` keys) while the collector thread sleeps between cycles.
**Options:** (1) a command channel to the collector thread; (2) shared `Arc<AtomicU64>` read once per cycle.
**Choice:** option 2.
**Reason:** one-way data flow, no extra wakeup machinery; the new value applies from the next cycle.

## D-004: Default focus = proc panel

**Date:** 2026-12-01
**Context:** panels are focused via keys 1/2/3; the initial focus is not specified.
**Choice:** start with the proc panel focused (slightly lighter border).
**Reason:** most interaction (selection, sorting, filter) happens there.

## D-005: No reference screenshot yet

**Date:** 2026-12-01
**Context:** PROMT.md mentions an attached btop++ screenshot; none was attached.
**Choice:** implement from the text layout (§4–§8); the human attaches the screenshot for the final visual comparison in stage 8.
**Reason:** human decision made when approving the plan.

## D-006: Small-terminal default view = mem panel

**Date:** 2026-12-01
**Context:** below 24 rows only one panel fits. Hiding the memory graph would hide the current memory-consumption view, while the user needs that information available without an extra key press.
**Choice:** show `mem` full-screen by default; keys `2` and `3` replace it with `usage` or `proc`, and `1` returns to `mem`. The initial focus is therefore `mem`; this supersedes D-004 for the initial focus.
**Reason:** preserves the primary memory-monitoring purpose on small terminals while keeping every panel accessible.

## Stage 5 — process view and interval updates

- **Context:** sorting, filtering and parent trees must compose without losing selection when snapshots arrive.
- **Choice:** maintain a derived view, preserve selection by PID where possible, sort siblings in tree mode, and treat filtered-out parents as absent. Break malformed cycles by visiting unvisited nodes as roots.
- **Reason:** filtering is predictable and tree rendering remains finite even with incomplete data. The collector checks the shared interval during waits at most every 50 ms so shortening it takes effect without waiting for the old deadline.

## Stage 6 — race-safe process signaling

- Context: a PID can be reused between selection, confirmation and delivery; ordinary `kill(pid, signal)` can signal the wrong process.
- Choice: acquire a Linux pidfd, verify `/proc/<pid>/stat` start time against the snapshot, then use `pidfd_send_signal`; never fall back to PID-only `kill`.
- Trade-off: requires kernel pidfd support and permitted syscalls; unavailable identity, unsupported kernels, sandbox restrictions and permission errors are reported instead of sending. This replaces the plan’s direct `libc::kill` for safety.

- Human explicitly accepted the pidfd approach and its compatibility limitations when confirming stage 6.

## Stage 7 — theme configuration

- Context: optional overrides must preserve the default palette and fail safely on mistakes.
- Choice: flat TOML color names with #RRGGBB values; missing file and unspecified keys use defaults; invalid files and unknown keys stop before terminal initialization. The feature is disabled by default; no-color uses terminal defaults.
- Reason: explicit validation prevents silently ignored typos and preserves existing default builds.
