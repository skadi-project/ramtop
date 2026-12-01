# Progress journal

Append-only journal of work on ramtop.

## [2026-12-01 03:16] Planning
- **Type:** plan change
- **What was done:** studied `PROMT.md`; checked the environment (Rust 1.100.0 / cargo 1.100.0, Linux, git repo on `main` with no commits); asked the human three questions.
- **Human decisions:** (1) reference btop++ screenshot will be attached later — for now build from the text layout, screenshot used at final comparison (stage 8); (2) include the optional `config` feature (theme.toml) in stage 7; (3) plan approved.
- **Files:** `docs/PLAN.md`
- **Result / conclusion:** 8-stage plan approved.
- **Next step:** create wiki skeleton, draft README, working files; start stage 1.

## [2026-12-01 03:16] Project docs created
- **Type:** change
- **What was done:** created the wiki skeleton (`docs/wiki/README.md`, `overview.md`, `getting-started.md`, `architecture/overview.md`, `modules/core-app.md`, `glossary.md`, `changelog.md`), working files (`PROGRESS.md`, `DECISIONS.md`, `KNOWN_ISSUES.md`) and the draft root `README.md` (status 🚧).
- **Files:** listed above.
- **Result / conclusion:** documentation skeleton in place; pages about unimplemented parts are marked 🚧 and minimal.
- **Next step:** stage 1.

## [2026-12-01 03:16] Stage 1 — Skeleton
- **Type:** start
- **What was done:** `cargo init`; wrote `Cargo.toml` (ratatui 0.29, crossterm 0.28, optional serde/toml behind `config` feature); implemented terminal init/restore with panic hook (`main.rs`), event thread (`event.rs`), minimal `AppState` (`app.rs`), collector thread skeleton with mpsc (`data/mod.rs`), layout of three panels with min-size guard (`ui/mod.rs`), panel helper with rounded borders and hotkey titles (`ui/panel.rs`).
- **Files:** `Cargo.toml`, `src/main.rs`, `src/app.rs`, `src/event.rs`, `src/data/mod.rs`, `src/ui/mod.rs`, `src/ui/panel.rs`.
- **Result / conclusion:** implementation complete.
- **Next step:** self-check.

## [2026-12-01 03:30] Stage 1 — self-check
- **Type:** self-check
- **What was done:** fixed 3 clippy `-D warnings` errors (2 unused imports in `ui/mod.rs`; unread `MouseEvent` payload in `event.rs` allowed until the controls stage). Then ran: `cargo build` ✅, `cargo clippy -- -D warnings` ✅ clean, `cargo test` ✅ (0 tests yet — parsers arrive in stages 2–3). Headless pty tests (Python, /tmp/opencode): smoke test 11/11 PASS — exit code 0 on `q`, alt screen enter/leave, mouse capture enable/disable, titles `¹mem`/`²usage`/`³proc`, rounded borders, cursor hide/show; resize test PASS — redraws at 100→80 cols; panic test PASS — patched copy in /tmp/opencode/panic-test panics after first frame, terminal fully restored (alt screen leave, mouse off, cursor shown, exit code 101).
- **First pty test harness had two bugs of its own** (searched raw output with ANSI codes; misread EOF after quit as hang) — fixed the harness, not the app; documented here for honesty.
- **Files:** `src/ui/mod.rs`, `src/event.rs` (fixes); test harnesses in /tmp/opencode (not part of the repo).
- **Result / conclusion:** acceptance criterion met: app draws three framed panels with correct layout/titles, exits cleanly on `q`/`Esc`/`Ctrl+C`, restores terminal on panic, redraws on resize.
- **Next step:** submit stage 1 for human review.

## [2026-12-01 03:50] Stage 1 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 1. PLAN.md status → ✅; wiki updated: `modules/core-app.md` → ✅ with verified behavior, `getting-started.md` — verified build/run commands, `overview.md`, `architecture/overview.md`, `wiki/README.md` statuses, `changelog.md` entry; root README filled (capabilities, install, usage, structure).
- **Files:** `docs/PLAN.md`, `docs/wiki/*`, `README.md`
- **Result / conclusion:** stage 1 ✅ confirmed by human.
- **Next step:** stage commit, then stage 2 (theme).

## [2026-12-01 03:52] Stage 1 — commit
- **Type:** commit
- **What was done:** stage commit `c6b56ba` — `feat(ui): add terminal skeleton with three-panel layout` (code + docs + wiki + README + founding documents). `git status` clean afterwards.
- **Files:** 23 files (see commit).
- **Result / conclusion:** stage 1 recorded in history.
- **Next step:** stage 2 — theme: palette, gradient, formatting, color modes.

## [2026-12-01 03:55] Stage 2 — Theme
- **Type:** start
- **What was done:** started stage 2 in PLAN.md (🔧). Planned: `ui/theme.rs` with the §3 palette, `ColorMode` (truecolor / 256-indexed / monochrome stub), `gradient()` with linear interpolation, nearest-256-color mapping, compact size formatting (`54G`/`799M`/`6.0M`), GiB/MiB one-decimal formatting, clock; apply theme to panels + explicit black background on the root area; unit tests for gradient and formatting.
- **Files:** `src/ui/theme.rs` (new), `src/ui/panel.rs`, `src/ui/mod.rs`, `src/main.rs`.
- **Result / conclusion:** implementation in progress.
- **Next step:** implement, run tests/clippy, headless color-mode checks.

## [2026-12-01 04:05] Stage 2 — self-check
- **Type:** self-check
- **What was done:** implemented `ui/theme.rs` (palette, ColorMode with truecolor/indexed/monochrome, `gradient()` linear interpolation, nearest-256 mapping, `format_compact`/`format_size`/`format_clock`); panels now use theme colors; explicit black background rendered on the root area; `init_theme()` called from `main`. Fixed one wrong test expectation (my arithmetic: 360061 s = "100:01:01", not "…:00") — code was correct. Runs: `cargo test` 7/7 ✅, `cargo clippy -- -D warnings` ✅, headless pty checks: truecolor SGR codes (`38;2;74;79;106` border, `38;2;224;64;64` hotkey) present with COLORTERM=truecolor ✅; indexed fallback uses `38;5;n` only (codes 103/167/240/252) without COLORTERM ✅; black background `48;2;0;0;0` present ✅; smoke test still 11/11 ✅.
- **Files:** `src/ui/theme.rs` (new), `src/ui/panel.rs`, `src/ui/mod.rs`, `src/main.rs`; docs: `docs/wiki/modules/theme.md`, `docs/wiki/README.md`.
- **Result / conclusion:** stage tasks complete, acceptance criterion (tests pass, theme colors render) met.
- **Next step:** update journal/wiki statuses, submit stage 2 for review.

## [2026-12-01 04:06] Stage 2 — submitted for review
- **Type:** submitted for review
- **What was done:** checkpoint issued to the human with verification steps (visual check in terminal, both color modes).
- **Files:** —
- **Result / conclusion:** awaiting human review.
- **Next step:** on confirmation — status ✅, changelog, commit, stage 3 (data).

## [2026-12-01 04:20] Stage 2 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 2. PLAN.md → ✅; wiki `modules/theme.md` → ✅; `wiki/README.md`, `overview.md` statuses; changelog entry; README capabilities extended (theme, gradient, truecolor fallback).
- **Files:** `docs/PLAN.md`, `docs/wiki/*`, `README.md`
- **Result / conclusion:** stage 2 ✅ confirmed by human.
- **Next step:** stage commit, then stage 3 (data).

## [2026-12-01 04:25] Stage 2 — commit
- **Type:** commit
- **What was done:** stage commit created. Issue found and fixed: an unrelated file `RePKG.exe` (3.9 MB Windows binary, not created by me, appeared in the repo root during stage 2) got included via `git add -A`. Per human decision: `git commit --amend` rewrote the commit without the file; `RePKG.exe` added to `.gitignore` (file kept on disk). Verified: `git show --stat HEAD` — 12 files, no `RePKG.exe`; `git status` — only the ignored binary remains untracked. **Final commit hash after amend: `96d0579`.**
- **Files:** commit = code + docs of stage 2 (12 files).
- **Result / conclusion:** stage 2 recorded in history cleanly; the unrelated binary stays untracked/ignored.
- **Next step:** stage 3 — data: `/proc` parsers, collector thread, history, tests.

## [2026-12-01 04:30] Stage 3 — Data
- **Type:** start
- **What was done:** started stage 3 in PLAN.md (🔧). Planned: `data/meminfo.rs` (parser, pure functions + tests), `data/process.rs` (per-PID readers, /etc/passwd cache), `data/history.rs` (ring buffers, per-PID RSS history with dead-PID cleanup), `data/mod.rs` (Snapshot struct, collector thread wiring).
- **Files:** `src/data/*`.
- **Result / conclusion:** implementation in progress.
- **Next step:** implement, unit-test parsers, verify snapshots flow to AppState.

## [2026-12-01 04:55] Stage 3 — self-check
- **Type:** self-check
- **What was done:** implemented `data/meminfo.rs` (MemInfo with `Cached + SReclaimable`, `used = total − available`), `data/process.rs` (Process, pure parsers for status/statm/cmdline, `Users` cache from /etc/passwd, graceful handling of vanished/inaccessible processes), `data/history.rs` (ring buffers: graph capacity 1024, per-PID RSS history of 10 with dead-PID cleanup), rewrote `data/mod.rs` (real `Snapshot` {mem, uptime, processes}, percentage methods, collector with page_size and users cache, PID-directory listing). `apply_snapshot` in `app.rs` now maintains histories. Fixed 3 clippy errors (redundant `trim()` before `split_whitespace`; unused history readers allowed until panels stage). Runs: `cargo test` 28/28 ✅ (includes live `/proc` test `collect_reads_live_proc` — real MemTotal > 0, non-empty process list), `cargo clippy -- -D warnings` ✅, pty smoke test 11/11 ✅.
- **Files:** `src/data/meminfo.rs`, `src/data/process.rs`, `src/data/history.rs`, `src/data/mod.rs`, `src/app.rs`; docs: `docs/wiki/data/{meminfo,processes,history}.md`, `docs/wiki/README.md`, `docs/wiki/glossary.md`, `docs/wiki/modules/core-app.md`.
- **Result / conclusion:** stage tasks complete; parsers tested without `/proc` and collector verified against the real one.
- **Next step:** submit stage 3 for review.

## [2026-12-01 04:57] Stage 3 — submitted for review
- **Type:** submitted for review
- **What was done:** checkpoint issued to the human.
- **Result / conclusion:** awaiting human review.
- **Next step:** on confirmation — commit, stage 4 (panels).

## [2026-12-01 05:05] Stage 3 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 3. PLAN.md → ✅; wiki data pages → ✅; `wiki/README.md`, `overview.md` statuses; changelog entry; README capabilities extended (data collection).
- **Files:** `docs/PLAN.md`, `docs/wiki/*`, `README.md`
- **Result / conclusion:** stage 3 ✅ confirmed by human.
- **Next step:** stage commit, then stage 4 (panels).

## [2026-12-01 05:10] Stage 3 — commit
- **Type:** commit
- **What was done:** stage commit `c95b4dd` — `feat(data): collect memory and process data from /proc` (code + docs). `git add` with explicit paths (lesson from the RePKG.exe incident); `git status` clean afterwards.
- **Files:** 16 files (see commit).
- **Result / conclusion:** stage 3 recorded in history.
- **Next step:** stage 4 — panels: usage, mem-graph, proc table.

## [2026-12-01 04:35] Stage 4 — start
- **Type:** start
- **What was done:** set stage 4 status to 🔧 in PLAN.md.
- **Result / conclusion:** implementation in progress.
- **Next step:** braille primitives, mem graph, usage panel, proc table.

## [2026-12-01 04:50] Stage 4 — implementation notes
- **Type:** change
- **What was done:** implemented `ui/bars.rs` (braille `bar_parts` + `UsagePanel` with hide-priority), `ui/sparkline.rs` (braille ramp `ramp_bits` up/down, `spark` windowed sparkline), `ui/graph.rs` (`MemGraph`: mirrored RAM/swap braille graph with per-cell gradient fill, center `ram ▲▼ swap` line, nested rounded `ram` value box, uptime, title with local clock and interval), `ui/proc_table.rs` (`ProcTable`: adaptive columns with hard minimums and shrink loop, right-edge hard clipping in writers, btop row coloring rules, selection highlight, scrollbar, adaptive bottom hints), rewrote `ui/mod.rs` (three-panel render wiring real Snapshot data, `wall_clock` via `libc::localtime_r`, too-small guard kept). Sorting moved into `apply_snapshot` (once per snapshot, PROMT §12). Removed temporary `#![allow(dead_code)]` from `ui/theme.rs`.
- **Files:** `src/ui/{bars,sparkline,graph,proc_table,panel,mod}.rs`, `src/app.rs`.
- **Result / conclusion:** fixes during self-check: `sample_at` index bug (graph was empty), multi-char `put()` truncation (value box text, uptime), UTC clock → local time, column squeeze on narrow panels (border corruption at 46×12), center-line label spacing.
- **Next step:** self-check results and submission.

## [2026-12-01 05:00] Stage 4 — self-check
- **Type:** self-check
- **What was done:** `cargo test` 43/43 ✅ (new: bar_parts, ramp/spark, sample_at), `cargo clippy -- -D warnings` ✅, release build ✅. Headless pty verification with pyte terminal emulation (new harnesses in /tmp/opencode): full 120×40 screen — 17/17 structural checks PASS (titles, clock local, interval, center label, value box centered `5.7 GiB / 62.7 GiB` + `9.1%`, uptime, usage blocks+bars, proc header alignment `Pid/Program/Command/User/MemB/Mem%`, column alignment script 3/3, sparklines live, scrollbar, hints+counter); resize 100→80 — 2/2 PASS (mem border 80, usage 40% = 32); narrow 46×12 — 6/6 PASS (graceful degradation, no border corruption, hints truncated); 39×9 — too-small guard message, app alive.
- **Files:** docs: `docs/wiki/modules/panels.md` (new), `docs/wiki/README.md`, `docs/wiki/modules/core-app.md`, `docs/wiki/glossary.md`, `docs/KNOWN_ISSUES.md` (KI-1..KI-3), `docs/PLAN.md`.
- **Result / conclusion:** stage tasks complete; all spec §6–§8 visual elements present with real data.
- **Next step:** submit stage 4 for review.

## [2026-12-01 05:10] Stage 4 — submitted for review
- **Type:** submitted for review
- **What was done:** checkpoint issued to the human. README capabilities updated (panel contents, still 🚧 until confirmation), wiki overview status updated.
- **Result / conclusion:** awaiting human review.
- **Next step:** on confirmation — commit, stage 5 (controls).

## [2026-12-01 05:15] Stage 4 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 4 and paused the project ("на этом пока закончим"). PLAN.md → ✅; `wiki/modules/panels.md` → ✅; `wiki/README.md`, `wiki/overview.md` statuses (next: stage 5); changelog entry; README capabilities already reflect the panels (no 🚧 markers remained).
- **Files:** `docs/PLAN.md`, `docs/PROGRESS.md`, `docs/wiki/modules/panels.md`, `docs/wiki/README.md`, `docs/wiki/overview.md`, `docs/wiki/changelog.md`
- **Result / conclusion:** stage 4 ✅ confirmed by human; session paused.
- **Next step:** stage commit; work resumes later with stage 5 (controls: selection, sorting, filter, tree, mouse).
