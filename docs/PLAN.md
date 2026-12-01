# Plan: ramtop — TUI memory/process monitor for Linux (btop++ style)

**Goal:** Build from scratch a console utility `ramtop` in Rust: a monitor of RAM, swap and processes (by memory consumption) for Linux. Visual style identical to btop++: black background, rounded borders with the title inside the border line, red hotkeys, smooth gradient colors, braille graphs, full-terminal UI. Source of requirements: `PROMT.md` (root).

**Project acceptance criteria:**
1. Visually matches the reference btop++: black background, rounded borders, red hotkeys, gradients, braille graphs.
2. Occupies the whole terminal, resizes correctly, no flickering or artifacts.
3. All keys and mouse actions from PROMT.md §9 work.
4. Terminal is always restored after exit and after panic.
5. Truecolor with fallback to 256 colors.
6. `cargo build --release`, `cargo clippy -- -D warnings`, `cargo test` pass cleanly.
7. CPU load at 1 s interval ≤ 1–2%.

**Assumptions and risks:**
- Stack: ratatui 0.29 + crossterm 0.28 (versions may be raised if API-compatible), `libc`, `anyhow`, `unicode-width`; `serde`/`toml` are optional behind the `config` feature.
- Linux only, data read from `/proc`; no external utilities (`free`, `ps`).
- No reference btop++ screenshot attached yet — working from the text layout in PROMT.md §4; **human will attach a screenshot later** for the final visual comparison (stage 8).
- Working language of files: English (per AGENTS.md); wiki and root README in Russian.

## Stages

### Stage 1. Skeleton: terminal, main loop, event stream, empty panels
- **Status:** ✅ confirmed
- **Goal:** Application starts, enters alternate screen, draws three empty rounded-border panels with titles, restores terminal on exit and panic.
- **Tasks:** (checklist)
  - [x] `cargo init`, dependencies in `Cargo.toml`
  - [x] `main.rs`: terminal setup (alternate screen, raw mode, hidden cursor), restore, panic hook
  - [x] `event.rs`: event thread — keys, mouse, resize, ticks; `crossterm::event::poll` loop, no idle frame pumping
  - [x] `app.rs`: minimal `AppState` (focus, quit flag), collector thread skeleton with `mpsc` (interval 1000 ms)
  - [x] `ui/mod.rs`: layout per PROMT.md §4 (mem-graph top ~30%, usage bottom-left ~40% width, proc bottom-right), min size 40×10 with "terminal too small" message
  - [x] `ui/panel.rs`: `panel(title_spans, focused) -> Block` helper (rounded, title spans, red hotkey digits ¹ ² ³)
- **Affected files:** `Cargo.toml`, `src/main.rs`, `src/app.rs`, `src/event.rs`, `src/data/mod.rs`, `src/ui/mod.rs`, `src/ui/panel.rs`
- **Wiki pages / README sections to create or update:** wiki skeleton + overview, getting-started (draft), root README draft
- **Acceptance criterion:** `cargo run` shows three framed panels with correct layout and titles; `q`/`Esc`/`Ctrl+C` exits cleanly; panic restores terminal; resize redraws.
- **Dependencies:** none

### Stage 2. Theme: palette, gradient, formatting
- **Status:** ✅ confirmed
- **Goal:** Full color scheme per PROMT.md §3, linear interpolation gradient, number/size formatting, truecolor fallback.
- **Tasks:** (checklist)
  - [ ] `ui/theme.rs`: all palette colors as `Color::Rgb`
  - [ ] `gradient(pct: f32) -> Color` with linear interpolation between anchor colors (0–40 / 40–70 / 70–100)
  - [ ] `COLORTERM` check → `Color::Indexed` (256) fallback; `--no-color` monochrome mode stub
  - [ ] Formatting helpers: sizes `54G`, `799M`, `6.0M`, GiB/MiB with one decimal, uptime clock
  - [ ] Unit tests: gradient, size formatting
- **Affected files:** `src/ui/theme.rs`, tests in same file
- **Wiki pages / README sections to create or update:** wiki theme page, overview palette reference
- **Acceptance criterion:** tests pass; panels render with theme colors (borders `#4a4f6a`, text `#d0d0d0`, red hotkeys) on explicitly black background.
- **Dependencies:** Stage 1

### Stage 3. Data: parsers, collector thread, history
- **Status:** ✅ confirmed
- **Goal:** Correct system and process data from `/proc`, background collector thread, ring-buffer history, tested parsers.
- **Tasks:** (checklist)
  - [ ] `data/meminfo.rs`: parse `/proc/meminfo` fields (MemTotal, MemFree, MemAvailable, Buffers, Cached + SReclaimable, SwapTotal, SwapFree); `Used = MemTotal - MemAvailable`
  - [ ] `/proc/uptime` → uptime
  - [ ] `data/process.rs`: per-PID `comm`, `cmdline`, `status` (Uid, PPid, VmRSS), `statm` fallback; missing/permission-lost processes silently skipped; user names cached from `/etc/passwd`
  - [ ] `data/history.rs`: `VecDeque<f32>` ring buffers (RAM%, Swap%, ≥300 points), per-PID RSS history (last 10), cleanup of dead PIDs
  - [ ] `data/mod.rs`: collector thread → `mpsc::Sender<Snapshot>`, interval changeable on the fly (250–5000 ms)
  - [ ] Parsers as pure string functions; unit tests for meminfo/status parsing
- **Affected files:** `src/data/meminfo.rs`, `src/data/process.rs`, `src/data/history.rs`, `src/data/mod.rs`
- **Wiki pages / README sections to create or update:** wiki `data/` pages (meminfo, process), glossary entries
- **Acceptance criterion:** `cargo test` passes; app shows real numbers (real values, no stubs).
- **Dependencies:** Stage 1

### Stage 4. Panels: usage, mem-graph, proc table
- **Status:** ✅ confirmed
- **Goal:** All three panels render real data exactly per PROMT.md §6–§8.
- **Tasks:** (checklist)
  - [x] `ui/bars.rs`: horizontal braille bars (filled = category color, empty `#2a2a30`)
  - [x] `ui/sparkline.rs`: mini braille sparklines
  - [x] `ui/graph.rs`: mem-graph custom `Widget` — RAM on top / swap mirrored below, center line `ram ▲▼ swap`, braille 2×4, gradient column color, `up` uptime left-bottom, nested frame right with `14.6 GiB / 62.7 GiB` and %
  - [x] usage panel: Total/Used/Available/Cached/Buffers/Free/Swap blocks, value right-aligned, % + bar per block; hide order Buffers → Free → Swap when short
  - [x] `ui/proc_table.rs`: columns Pid|Program|Command|User|MemB|sparkline|Mem%, alignment, colors (user green / root muted; MemB size classes; Mem% gradient), sparkline per process, selection highlight `#2a2f4a`, vertical scrollbar, arrows in corners, bottom hints line, right-aligned numeric columns, Unicode-width truncation
  - [x] Clock and `- 1000ms +` in mem-graph title
- **Affected files:** `src/ui/bars.rs`, `src/ui/sparkline.rs`, `src/ui/graph.rs`, `src/ui/proc_table.rs`, `src/ui/mod.rs`
- **Wiki pages / README sections to create or update:** wiki `modules/` pages for the three panels, README capabilities
- **Acceptance criterion:** visual comparison with PROMT.md §4 layout: real graphs, real bars, real process list sorted by memory descending; no byte-based truncation artifacts.
- **Dependencies:** Stages 2, 3

### Stage 5. Controls: selection, sorting, filter, tree, mouse
- **Status:** ✅ confirmed
- **Goal:** Full keyboard and mouse control per PROMT.md §9.
- **Tasks:** (checklist)
  - [x] Selection: arrows, PgUp/PgDn, Home/End; mouse click on row; wheel scroll; scrollbar reflects position
  - [x] Sorting modes mem/pid/name/user via arrows, reverse via `r` (default mem desc)
  - [x] Filter `f`: input inside proc frame, `Esc` cancel, `Enter` apply; title shows filter state
  - [x] Tree mode `t`: by PPID with tree indents (works with sorting/filter sensibly)
  - [x] Focus `1 2 3`; `+`/`-` interval change (250–5000 ms), collector notified; clicks on `- 1000ms +` in title
- **Affected files:** `src/app.rs`, `src/event.rs`, `src/ui/proc_table.rs`, `src/ui/mod.rs`
- **Wiki pages / README sections to create or update:** wiki `guides/controls` (keybindings), proc_table module page update
- **Acceptance criterion:** all keys from §9 (except overlay-related) work; filter and tree verified against real processes; interval changes take effect.
- **Dependencies:** Stage 4

### Stage 6. Overlays: info, signals/kill, help
- **Status:** ✅ confirmed
- **Goal:** Modal overlays per PROMT.md §9, including signal sending.
- **Tasks:** (checklist)
  - [x] `ui/overlay.rs`: overlay base — `Clear` + rounded frame + black background, centered
  - [x] `Enter` → info overlay: PID, PPID, user, RSS, VmSize, full command line
  - [x] `k` → signal selection (SIGTERM, SIGKILL, SIGINT, SIGHUP) + explicit confirmation; send via pidfd syscall to prevent PID reuse; errors shown in overlay
  - [x] `h` → help overlay with all keybindings
- **Affected files:** `src/ui/overlay.rs`, `src/app.rs`, `src/ui/mod.rs`
- **Wiki pages / README sections to create or update:** wiki overlays page, controls guide update
- **Acceptance criterion:** overlays open/close correctly over the UI; killing a test process (e.g. `sleep`) works; permission error is displayed without crash.
- **Dependencies:** Stage 5

### Stage 7. Adaptivity, CLI args, theme config
- **Status:** ✅ confirmed
- **Goal:** Responsive behavior, manual CLI parsing, optional theme config.
- **Tasks:** (checklist)
  - [x] Width < 80: hide Command column and sparklines; height < 24: show one focused panel full-screen (mem by default, usage/proc via 2/3); dynamic column widths, Command takes the rest
  - [x] CLI args without external crates: `--interval <ms>`, `--no-color`, `--help`, `--version`
  - [x] Feature `config`: `~/.config/ramtop/theme.toml` overrides theme colors (serde + toml optional deps), defaults from §3
- **Affected files:** `src/main.rs`, `src/ui/theme.rs`, `Cargo.toml`
- **Wiki pages / README sections to create or update:** getting-started (installation, CLI usage), README Configuration section, config guide
- **Acceptance criterion:** all sizes degrade gracefully (no panic/overlap); `--help`/`--version` correct; theme.toml overrides verified; `cargo build --no-default-features` works.
- **Dependencies:** Stage 6

### Stage 8. Final polish: visual check, clippy, tests, docs
- **Status:** ✅ confirmed
- **Goal:** Meet all acceptance criteria of PROMT.md §13.
- **Tasks:** (checklist)
  - [x] `cargo build --release`, strict Clippy, default/all-features/no-default-features tests — clean
  - [x] CPU load measurement at 1 s interval (measured approximately 1.4% over 5 seconds in the current environment)
  - [x] Compare supplied btop++ reference against a live 180×50 terminal capture; document deliberate scope differences and request human visual review
  - [x] Terminal restore check including the panic path
  - [x] Truecolor / 256-color fallback check (`COLORTERM` unset) and monochrome `--no-color` check
  - [x] Finalize README consistency and audit wiki links, orphan pages and unfinished status markers
- **Affected files:** docs, README, minor code fixes
- **Wiki pages / README sections to create or update:** all — final audit
- **Acceptance criterion:** PROMT.md §13 criteria 1–7 satisfied and demonstrated, including visual comparison with the reference.
- **Dependencies:** Stages 1–7

### Stage 9. Memory display unit toggle
- **Status:** ✅ confirmed
- **Goal:** Switch memory and swap display between GiB and MiB with the global `m` key.
- **Tasks:**
  - [x] Add session-only display mode without changing collected data or percentages.
  - [x] Handle all panel focuses, filter editing and modal input correctly.
  - [x] Test conversion, keyboard routing and narrow rendering; run checks and exercise the TUI.
  - [x] Update controls and panel documentation.
- **Affected files:** `src/app.rs`, `src/ui/`, README and relevant wiki and working documents.
- **Wiki pages / README sections to update:** controls, panels, project status and usage.
- **Acceptance criterion:** `m` switches memory and swap values in both panels, with no change to percentages; text input and modals do not toggle; selection resets on restart.
- **Dependencies:** Stages 1–8, final project approval.

## Out of scope
- Non-Linux platforms; external monitoring utilities; CPU/network graphs (btop has them, ramtop — memory only per PROMT.md).
