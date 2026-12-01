# Known issues and limitations

## Stage 4 — panels

- **KI-1. Value box hidden on small mem panels.** The nested `ram used/total` frame requires an inner height of at least 10 rows; the graph is hidden entirely below 24 terminal rows. The same data is visible in the usage panel. (wiki: [panels](wiki/modules/panels.md))
- **KI-2. Degraded proc-table columns on narrow panels.** Below 80 terminal columns, Command and sparklines are hidden; other columns can be clipped and bottom hints are shortened. The counter can itself be hidden if insufficient space remains. (wiki: [panels](wiki/modules/panels.md))
- **KI-3 resolved.** Filter, reverse, tree, sorting and interval controls were implemented in stage 5.

## Stage 6 — pidfd support

Signal delivery requires Linux pidfd support and permission to use `pidfd_open` and `pidfd_send_signal`; older kernels and restrictive sandboxes may reject them. The application reports the error and does not fall back to PID-only signaling.
