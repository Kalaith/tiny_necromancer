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

## 2026-09-23 — edge placement and portrait recovery

- An attempted two-tile shed footprint on the bottom row was rejected with
  “BLOCKED · outside the cemetery”; resources were not spent. Moving the
  footprint inside the boundary accepted construction and charged its cost.
- Resized the live fullscreen canvas to exactly 360 × 640 CSS pixels, measured
  from the canvas DOM rectangle. Worker selection and commands reflowed into
  the bottom sheet. Pause remained reachable at the left edge of its button.
- The portrait pause sheet kept Resume, Save, and Load visible. Load restored
  the saved 62 bones, 49 mana, 12 wood, and paused state.
- Resizing that paused session to 1280 × 720 reflowed it into the centered
  desktop modal. Resume returned to the desktop inspector and command dock.

Browser-specific finding: the shared host's fixed “Support me” widget overlaps
the bottom of the 360 × 640 command sheet, covering the left portion of Repeat
priorities. The fullscreen “Done” control also overlaps Pause/Resume at the
top right. These are host-page overlays, outside the game's rendered canvas.
The minimum-size review cannot pass while required controls are obscured.

Evidence: [edge rejection](verification/browser-placement-edge.jpg),
[portrait commands](verification/browser-minimum.jpg), and
[portrait pause](verification/browser-paused-minimum.jpg).
