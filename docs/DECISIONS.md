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
