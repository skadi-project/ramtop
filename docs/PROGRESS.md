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

## [2026-12-01 05:20] Stage 4 — commit
- **Type:** commit
- **What was done:** stage commit `f3857f3` — `feat(ui): render panels with real data` (code + tests + wiki + README + working docs). `git add` with explicit paths; `git status` clean afterwards.
- **Files:** 18 files (see commit).
- **Result / conclusion:** stage 4 recorded in history. Session paused by the human.
- **Next step:** (on resume) stage 5 — controls: selection, sorting, filter, tree, mouse (PROMT §9).

## [2026-12-01] Stage 5 — start
- **Type:** start
- **What was done:** resumed the approved controls stage after stage 4 confirmation.
- **Result / conclusion:** implementation in progress; existing working-tree changes preserved.
- **Next step:** implement controls and verify.

## [2026-12-01] Stage 5 — implementation and self-check
- **Type:** self-check
- **What was done:** implemented selection, sorting, filter editing, PPID tree, keyboard/mouse handling and collector interval changes. Added tests for process views, live /proc filtering, selection, mouse, bounds and a live shortened collector interval. Updated README and wiki.
- **Files:** `src/app.rs`, `src/event.rs`, `src/main.rs`, `src/data/mod.rs`, `src/ui/mod.rs`, `src/ui/proc_table.rs`, `README.md`, `docs/wiki/README.md`, `docs/wiki/overview.md`, `docs/wiki/modules/panels.md`, `docs/wiki/modules/core-app.md`, `docs/wiki/guides/controls.md`, `docs/PLAN.md`.
- **Result / conclusion:** `cargo test` passed 49 tests, with a pre-existing unused-variable warning in `src/data/meminfo.rs:112`; `cargo clippy -- -D warnings`, `cargo build`, and `git diff --check` passed. Interactive terminal and actual mouse use have not been verified. Initial compilation failed due to conversion of terminal Size to Rect; corrected before checks.
- **Next step:** human review of stage 5; no commit.

## [2026-12-01] Stage 5 — awaiting review
- **Type:** submitted for review
- **What was done:** marked stage 5 awaiting human review; documentation remains marked unconfirmed.
- **Result / conclusion:** automated checks passed; no human confirmation claimed.
- **Next step:** present checkpoint and await review.

## [2026-12-01] Stage 5 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 5; plan, README and wiki updated.
- **Result / conclusion:** stage 5 confirmed; no commit made because commit was not explicitly requested. Existing .gitignore changes preserved.
- **Next step:** stage 6.

## [2026-12-01] Stage 6 — start
- **Type:** start
- **What was done:** started approved overlays stage.
- **Files:** docs/PLAN.md, docs/PROGRESS.md
- **Result / conclusion:** implementation in progress.
- **Next step:** implement and verify overlays.

## [2026-12-01 14:20] Stage 6 — implementation and self-check
- **Type:** self-check
- **What was done:** added modal help, process info including VmSize, signal selection and explicit y confirmation; checked process identity via pidfd and start time. Updated controls, process data and panel docs.
- **Files:** src/app.rs, src/data/process.rs, src/ui/mod.rs, src/ui/overlay.rs, src/ui/proc_table.rs, README.md, docs/PLAN.md, docs/DECISIONS.md, docs/KNOWN_ISSUES.md, docs/wiki/README.md, docs/wiki/guides/controls.md, docs/wiki/data/processes.md, docs/wiki/modules/panels.md, docs/wiki/modules/overlays.md.
- **Result / conclusion:** cargo test passed 53 tests (pre-existing unused test variable warning); release build and strict clippy passed; child received SIGTERM, stale identity was rejected. PTY emulator verified help, info, selection, confirmation and cancellation. First PTY assertion incorrectly searched differential terminal bytes; rerun with terminal emulator passed. Real EPERM not verified. Direct kill replaced by pidfd for PID-reuse safety; see DECISIONS.md.
- **Next step:** human review; no commit.

## [2026-12-01 14:20] Stage 6 — awaiting review
- **Type:** submitted for review
- **What was done:** marked stage 6 awaiting human review.
- **Result / conclusion:** automated checks passed; no human confirmation claimed.
- **Next step:** present checkpoint and await review.

## [2026-12-01] Stage 6 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 6 and accepted the pidfd change and its compatibility limitations. Updated plan, README, wiki and changelog.
- **Result / conclusion:** stage 6 confirmed; no commit without explicit request. Existing changes, including .gitignore, preserved.
- **Next step:** stage 7.

## [2026-12-01] Stage 7 — start
- **Type:** start
- **What was done:** started approved responsive layout, CLI and optional theme config stage.
- **Files:** docs/PLAN.md, docs/PROGRESS.md
- **Result / conclusion:** implementation in progress.
- **Next step:** implement and verify.

## [2026-12-01] Stage 7 — implementation and self-check
- **Type:** self-check
- **What was done:** implemented responsive layout, CLI parsing, optional validated theme overrides, monochrome selection and tests; updated README, wiki, decisions and known issues. Corrected an existing broken wiki-to-root README link.
- **Files:** src/main.rs, src/ui/mod.rs, src/ui/proc_table.rs, src/ui/theme.rs, README.md, docs/PLAN.md, docs/DECISIONS.md, docs/KNOWN_ISSUES.md, docs/wiki/README.md, docs/wiki/overview.md, docs/wiki/getting-started.md, docs/wiki/modules/core-app.md, docs/wiki/modules/panels.md, docs/wiki/modules/theme.md.
- **Result / conclusion:** cargo test all features: 57 passed; no-default-features: 56 passed; both emit existing unused-variable warning in meminfo test. Strict clippy with all features and no default features passed; no-default build and config build passed. CLI help/version/error checked on binary. PTY checked configured RGB background, border and gradient, interval, monochrome and invalid config; layouts at 140x40, 79x24, 80x23, 39x9, plus resize 140x40→79x23→80x24→40x10→140x40. Git diff --check passed. Human visual review and real mouse interaction not performed.
- **Next step:** submit stage 7 for review; do not commit.

## [2026-12-01] Stage 7 — awaiting review
- **Type:** submitted for review
- **What was done:** marked stage 7 awaiting human review; new features remain marked unconfirmed in README and wiki.
- **Result / conclusion:** automated checks passed with the pre-existing test warning; stage not confirmed.
- **Next step:** await human review.

## [2026-12-01] Stage 7 — layout correction
- **Type:** change
- **What was done:** incorporated human feedback: below 24 rows the `mem` panel remains visible by default, while keys `2` and `3` replace it with full-screen `usage` or `proc`; key `1` restores `mem`. The initial focus changed from proc to mem for this behavior.
- **Files:** src/app.rs, src/ui/mod.rs, docs/PLAN.md, docs/DECISIONS.md, README.md, docs/wiki/getting-started.md, docs/wiki/modules/panels.md.
- **Result / conclusion:** implementation and documentation updated; verification is in progress.
- **Next step:** run tests, clippy and responsive terminal checks, then resubmit stage 7.

## [2026-12-01] Stage 7 — correction self-check
- **Type:** self-check
- **What was done:** changed small-terminal layout according to human feedback: `mem` fills the terminal by default; `2` and `3` replace it with full-screen `usage` and `proc`; `1` returns to `mem`. Changed initial focus to `mem`, updated layout tests and documentation, and superseded D-004 with D-006.
- **Files:** src/app.rs, src/ui/mod.rs, docs/PLAN.md, docs/DECISIONS.md, README.md, docs/wiki/getting-started.md, docs/wiki/modules/panels.md.
- **Result / conclusion:** all-features tests passed 58/58; strict all-features Clippy passed; no-default-features build passed; diff check passed. Existing unused-variable warning in meminfo test remains. Small-terminal layout has unit coverage for default mem and focused usage/proc replacement.
- **Next step:** resubmit stage 7 for human review; do not start stage 8.

## [2026-12-01] Stage 7 — resubmitted for review
- **Type:** submitted for review
- **What was done:** resubmitted stage 7 after the small-terminal layout correction.
- **Result / conclusion:** automated verification passed; stage 7 remains unconfirmed until human review.
- **Next step:** await human review.

## [2026-12-01] Stage 7 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed stage 7, including the corrected small-terminal behavior: `mem` remains visible by default and keys `2`/`3` replace it with `usage`/`proc`.
- **Files:** src/main.rs, src/ui/mod.rs, src/ui/proc_table.rs, src/ui/theme.rs, Cargo.toml, README.md, docs/wiki/getting-started.md, docs/wiki/modules/theme.md, docs/wiki/modules/panels.md, docs/wiki/modules/core-app.md, docs/wiki/overview.md, docs/PLAN.md.
- **Result / conclusion:** stage 7 confirmed; no 🚧 marker remains for its CLI, adaptive layout or theme configuration features.
- **Next step:** update changelog and commit confirmed stages 5–7, then begin stage 8.

## [2026-12-01] Stages 5–7 — commit
- **Type:** commit
- **What was done:** committed confirmed controls, overlays, adaptive layout, CLI options and theme configuration.
- **Files:** confirmed implementation and documentation for stages 5–7; `.gitignore` remained unstaged as a pre-existing unrelated change.
- **Result / conclusion:** commit `eed68a3` (`feat(app): complete controls overlays and adaptive CLI`).
- **Next step:** begin stage 8 final polish and acceptance checks.

## [2026-12-01] Stage 8 — start
- **Type:** start
- **What was done:** started final build, performance, terminal-restore, color-fallback, visual and documentation audit.
- **Files:** docs/PLAN.md, docs/PROGRESS.md
- **Result / conclusion:** final stage in progress; human reference screenshot is still required for the visual comparison.
- **Next step:** run the complete acceptance checklist and record any necessary fixes.

## [2026-12-01] Stage 8 — self-check
- **Type:** self-check
- **What was done:** ran the release build, strict Clippy, the default/all-features/no-default-features test matrix, CLI checks, headless PTY checks, panic restoration check, color-mode checks, CPU measurement and documentation audit. Removed one unused local in `src/data/meminfo.rs` that caused a test warning.
- **Commands and results:** `cargo build --release` passed; `cargo clippy -- -D warnings` passed; `cargo clippy --all-features -- -D warnings` passed; `cargo test` passed after the cleanup; `cargo test --all-features` passed 58/58; `cargo test --no-default-features` passed 57/57; CLI `--help`/`--version` exited 0 and invalid options exited 1; PTY normal exit restored alternate screen, mouse capture and cursor; isolated panic harness exited 101 after restoring the terminal; truecolor emitted RGB SGR, unset `COLORTERM` emitted indexed SGR without RGB, and `--no-color` emitted no color SGR; CPU was approximately 1.4% over 5 seconds at a 1000 ms interval; 72 Markdown links had zero broken targets and 14 wiki pages had zero orphans.
- **Warnings and limitations:** `cargo fmt --check` still reports pre-existing formatting differences in the codebase; no broad formatting change was made because formatting is outside this stage's requested scope. The reference btop++ screenshot remains unavailable, so visual equivalence was not claimed. CPU results are environment-specific.
- **Files:** `src/data/meminfo.rs`, `README.md`, `docs/PLAN.md`, `docs/KNOWN_ISSUES.md`, `docs/PROGRESS.md`, `docs/wiki/README.md`, `docs/wiki/overview.md`, `docs/wiki/getting-started.md`.
- **Result / conclusion:** all executable acceptance checks passed; active README/wiki/PLAN markers and statuses are consistent, with historical `🚧` text retained only in append-only journal entries.
- **Next step:** submit stage 8 for human review; do not commit.

## [2026-12-01] Stage 8 — submitted for review
- **Type:** submitted for review
- **What was done:** marked stage 8 as awaiting human review and documented the unavailable visual reference as a known limitation.
- **Files:** `docs/PLAN.md`, `README.md`, `docs/KNOWN_ISSUES.md`, `docs/PROGRESS.md`, `docs/wiki/README.md`, `docs/wiki/overview.md`, `docs/wiki/getting-started.md`.
- **Result / conclusion:** executable checks are green; visual comparison remains pending and is not claimed.
- **Next step:** human review and confirmation or correction report; no commit.

## [2026-12-01] Stage 8 — visual reference received
- **Type:** change
- **What was done:** received the btop++ reference screenshot and compared it with a live 180×50 terminal text capture of ramtop. Compared framing, memory/process presentation, title controls and process table; documented that CPU, disk and network panels in the reference are intentionally outside ramtop scope.
- **Files:** docs/PLAN.md, docs/KNOWN_ISSUES.md, docs/PROGRESS.md, README.md, docs/wiki/README.md, docs/wiki/overview.md.
- **Result / conclusion:** visual comparison is complete at the approved scope; pixel-level font/color equivalence is not claimed. Human visual review remains the final gate.
- **Next step:** submit stage 8 for human visual review.

## [2026-12-01] Stage 8 — confirmed
- **Type:** confirmed
- **What was done:** human confirmed the final stage after reviewing the supplied btop++ reference comparison and the completed acceptance checks.
- **Files:** final code, README, wiki, PLAN.md, PROGRESS.md, KNOWN_ISSUES.md.
- **Result / conclusion:** all planned stages are confirmed; the project is ready for finalization. The only retained limitation is environment-dependent CPU measurement and Linux pidfd availability.
- **Next step:** finalize project documentation and create the final stage commit.

## [2026-12-01] Project finalization — correction
- **Type:** project finalization
- **What was done:** corrected premature ready-for-use status and the promise of a commit. The human confirmed stage 8, not final project approval, and has not requested a commit.
- **Result / conclusion:** all original stages are confirmed; final project approval and a separate explicit commit request remain outstanding. Existing changes remain uncommitted.
- **Next step:** request final approval and propose a separate plan for the requested unit-switch feature.

## [2026-12-01] Project finalization — approved
- **Type:** project finalization
- **What was done:** Human explicitly approved the original project and separately approved the memory unit toggle enhancement.
- **Result / conclusion:** Original project approved; enhancement requires its own review.
- **Next step:** Implement stage 9 without committing existing changes.

## [2026-12-01] Stage 9 — start
- **Type:** start
- **What was done:** Recorded the separately approved memory unit toggle stage.
- **Files:** docs/PLAN.md, docs/PROGRESS.md.
- **Result / conclusion:** Stage 9 in progress.
- **Next step:** Implement and verify the toggle.

## [2026-12-01] Stage 9 — self-check and documentation
- **Type:** self-check
- **What was done:** Implemented session-only GiB/MiB switching with GiB default, modal/filter isolation and narrow display handling. Added conversion, focus, isolation, percentage and narrow-rendering tests. Updated README and wiki.
- **Files:** src/app.rs, src/ui/bars.rs, src/ui/graph.rs, src/ui/mod.rs, src/ui/overlay.rs, README.md, docs/wiki/README.md, docs/wiki/overview.md, docs/wiki/guides/controls.md, docs/wiki/modules/panels.md.
- **Result / conclusion:** cargo test (62 tests), cargo clippy --all-features -- -D warnings, and cargo build --release passed. Live tmux interaction confirmed GiB to MiB in mem and usage including swap; narrow panels may truncate values with an ellipsis and hide the nested frame.
- **Next step:** Await human review; no commit.

## [2026-12-01] Stage 9 — submitted for review
- **Type:** submitted for review
- **What was done:** Marked stage 9 awaiting human review.
- **Files:** docs/PLAN.md, docs/PROGRESS.md.
- **Result / conclusion:** Enhancement is not yet confirmed.
- **Next step:** Await explicit human review.

## [2026-12-01] Stage 9 — confirmed
- **Type:** confirmed
- **What was done:** Human confirmed the GiB/MiB unit toggle enhancement.
- **Files:** src/app.rs, src/ui/bars.rs, src/ui/graph.rs, src/ui/mod.rs, src/ui/overlay.rs, README.md, docs/wiki, docs/PLAN.md.
- **Result / conclusion:** `m` unit switching is confirmed; create the requested local commit.
- **Next step:** inspect the staged scope and commit the enhancement.

## [2026-12-01] Stage 9 — commit
- **Type:** commit
- **What was done:** committed the confirmed GiB/MiB unit toggle and final documentation updates.
- **Files:** stage 9 implementation, finalization docs and the stage 8 warning cleanup; `.gitignore` remained unstaged as a pre-existing unrelated change.
- **Result / conclusion:** commit `08af247` (`feat(ui): add memory unit toggle`).
- **Next step:** project work is complete; future enhancements require a new plan.

## [2026-12-01] Release 1.0.0 — documentation and checks
- **Type:** self-check
- **What was done:** rewrote the Russian README with navigation to the wiki, preserving the human-provided author and MIT license; inspected the human's version and edition changes and license file.
- **Files:** README.md, Cargo.toml, Cargo.lock, LICENSE, docs/wiki/changelog.md, PROMT.md.
- **Result / conclusion:** release build and CLI version/help passed; default tests passed 62/62, all-features tests 63/63; 14 README links have existing targets and git diff --check passed. Strict all-features Clippy fails with four collapsible_if diagnostics in src/data/process.rs and src/ui/theme.rs after the Rust 2024 edition change. LICENSE retains the human-provided [year] and [fullname] placeholders. The pre-existing .gitignore modification was left untouched.
- **Next step:** ask the human about correcting Clippy diagnostics and permission to switch to a release branch before committing.

## [2026-12-01] Release 1.0.0 — preparation
- **Type:** change
- **What was done:** with human permission, corrected Rust 2024 Clippy diagnostics without changing behavior; added README badges and AI attribution; created release/1.0.0 for the requested local release.
- **Files:** src/data/process.rs, src/ui/theme.rs, README.md, docs/PROGRESS.md.
- **Result / conclusion:** release build, 63 all-features tests and strict all-features Clippy passed. The human requested staging all files, including the existing .gitignore change. LICENSE still contains the original copyright placeholders.
- **Next step:** commit all changes and create local tag v1.0.0; no remote publication.
