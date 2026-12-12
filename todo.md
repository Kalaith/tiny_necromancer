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
