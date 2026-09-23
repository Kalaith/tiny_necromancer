# Browser verification

## 2026-09-23 — persistence

Reviewed the published preview at `http://127.0.0.1/games/tiny_necromancer/`
in Chrome. The embedded canvas measured 1200 × 675 CSS pixels.

- Pause opened from the Build panel and exposed Resume, Save, and Load.
- Before the first save, Load was disabled and the explanation was visible.
- Save enabled Load and changed the explanation to confirm recovery availability.
- Resume allowed mana to advance from 49 to 51. Loading restored 49 mana,
  62 bones, 12 wood, one worker, and the paused phase.
- Reloading the page enabled Continue on the title screen. Continue restored
  the same paused cemetery and displayed “Loaded the cemetery.”

Evidence: [paused browser](verification/browser-paused.jpg).

Ordinary automated clicks were unreliable; sustained pointer presses with a
one-pixel drag activated the visible controls. These checks establish mouse
operation, not physical touchscreen or multitouch behavior. No game defect is
inferred from the automation discrepancy. Exact-size dense-state review and
failure-state recovery remain outstanding.
