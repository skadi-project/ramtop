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
