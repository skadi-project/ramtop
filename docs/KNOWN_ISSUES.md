# Known issues and limitations

## Stage 4 — panels

- **KI-1. Value box hidden on small mem panels.** The nested `ram used/total` frame in the mem panel is drawn only when the panel's inner height is ≥ 10 rows; below that it would overlap the `ram ▲▼ swap` center line, so it is skipped. The same data is always visible in the usage panel. Affected: terminals under ~12 rows. (wiki: [panels](wiki/modules/panels.md))
- **KI-2. Degraded proc-table columns on narrow panels.** When the proc panel is narrower than the columns' hard minimums, columns compress below their minimums (command first) and the bottom hints are truncated group by group; only `↑ select ↓` and the counter are guaranteed. Verified no border corruption at 46×12. (wiki: [panels](wiki/modules/panels.md))
- **KI-3. Placeholders in titles.** The proc panel title shows `filter  reverse  tree` and the mem title shows `-`/`+` although those controls are not wired yet (stage 5); the sort mode is fixed to `mem`. Intentional placeholders matching the btop look. (wiki: [panels](wiki/modules/panels.md))
