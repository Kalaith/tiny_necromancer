# Tiny Necromancer TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Reproduce and remove host controls covering the cemetery.** Follow
  `docs/browser-verification.md`: the shared Support widget and fullscreen Done control obscured
  command/Pause/Resume areas. Check the current generated host locally, fix the owning shared-shell
  safe-area/overlay behaviour, and verify Notes paging at 1920x1080.

- [ ] **P1 — Complete kiln, market, and populated-district interactions.** Use agent browser input
  for kiln supply/queues, trades/contracts, Storage/Patrol districts, and ledgers at 1920x1080.
  Fix reproduced inaccessible actions or state/quote mismatches.

- [ ] **P1 — Exercise storage and failure recovery.** Check Save/Load, failed writes, invalid saves,
  paused reload, construction rejection, and insufficient resources without replacing the user's
  existing saves. Preserve state and show a visible retry/back action when an operation fails.

- [ ] **P2 — Verify multi-pointer input with agent tooling.** Use emulated touch to exercise
  selection, placement/cancel, pan/pinch, and picking after resize. Diagnose the historical
  click/drag discrepancy before altering input semantics; keep rendering-only captures separate from
  interaction evidence.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1920x1061. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Cemetery** (`src/ui/hud.rs`, `src/ui/responsive/selection.rs`, `src/ui/responsive.rs`, `src/ui/world.rs`).
  The resource cells, inspector and bottom commands box in the graves. Remove idle
  ground plates and coordinate text. Keep bone supply, free workers and selected
  grave action together. Expand stock on demand. Check first worker and minimum
  browser.

- [ ] **Orders and placement** (`src/ui/hud/grave.rs`, `src/ui/orders.rs`, `src/ui/responsive/panels/zones.rs`, `src/ui/world/structures.rs`).
  Drop repeated tile instructions and inactive zone borders. Pair the selected
  structure with footprint, cost, blocker and Cancel. Show job detail only for the
  chosen worker. Test blocked tile and patrol assignment.

### P2

- [ ] **Domain, research, production and market** (`src/ui/domain.rs`, `src/ui/research.rs`, `src/ui/production.rs`, `src/ui/market.rs`).
  Replace nested button banks with one active category and selected rule, project
  or exchange. Defer production math. Keep shortage and effect beside commitment.
  Check locked research and empty stock.

- [ ] **Notes, alerts and help** (`src/ui/panels.rs`, `src/ui/responsive/status.rs`, `src/ui/world_feedback.rs`).
  Retire duplicate warning bands and move old notices into History. Keep the
  current threat and affected location above a reachable Help route. Check
  concurrent warnings and dense notes.

### P3

- [ ] **Pause and milestones** (`src/ui/responsive/panels.rs`, `src/ui.rs`).
  Hide command emphasis and redundant panel trim during settlement
  acknowledgement. Keep the milestone and next action clear. Defer prior progress.
  Check pause over inspection and return.
