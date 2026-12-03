# Tiny Necromancer

Tiny Necromancer is a touch-first cemetery management vertical slice. Start
with one grave and one skeleton, then turn bones into labour, construction,
research, and a small hidden settlement while keeping suspicion below the
investigation threshold.

## How to play

Tap or click **NEW GAME**. In the cemetery, tap a grave, worker, building, or
ground tile to select it, then use the visible inspector and command-dock
buttons to give orders. Building placement includes a visible
**CANCEL PLACEMENT** button, and the **MENU** button (or Esc) opens Resume, Settings,
Save, Load, Exit to Menu and Exit Game. Desktop players may also right-drag to pan
and use the mouse wheel to zoom.

The authored loop is:

1. Assign a skeleton to dig graves and haul loose bones.
2. Raise more workers, including a Brute from a Notable corpse remnant.
3. Build the Work Shed and Grave Lantern, then expand the usable plots.
4. Select the completed Work Shed to study Binding Routines, then use the
   Research panel for Gravecraft, Ossuary Logistics, and Domain Stewardship.
   Each discovery costs bones and mana.
5. Raise an Ossuary Kiln, load it with bones and wood, and refine ward charges.
6. Establish the settlement before suspicion reaches the investigation limit.

## Screen and viewport contract

The game supports three verification targets: 1280 × 720 is the normal
desktop canvas, 800 × 600 is the compact landscape canvas, and 360 × 640 is
the minimum supported portrait canvas. These are logical browser-canvas sizes,
not just native window sizes; display scaling must preserve the same visible
controls and readable text.

| Phase | Current decision and focus | Primary action and constraints | Supporting / deferred information | Layout and touch feedback |
| --- | --- | --- | --- | --- |
| Early play | Decide which grave or worker needs attention; the cemetery is the focus. | Dig, haul, raise, or build from the selected object's visible action surface; costs and suspicion stay beside the action. | Orders, research, zones, and lifetime ledgers appear after they become relevant or through the utility surface. | The world occupies most of the canvas. Tap an actor or grave, then recognize the result in its changed state, motion, or field note. |
| Placement and zones | Choose a reachable tile without losing the cemetery context. | Place the previewed building or mark/clear the active zone; collision, cost, and a visible Cancel/Done control remain available. | Route policy and district summaries stay in their panels. | The world remains visible above or behind the action surface. Tap targets are highlighted and painting ends through a visible control. |
| Management | Resolve the current operational problem or choose the next reachable discovery. | Use the highlighted research, order, kiln, market, or district action with its full cost and blocker text. | Detailed history, ledgers, and secondary explanations are disclosed from the relevant panel. | A management sheet replaces the selected-object surface on compact screens and has visible close/collapse controls. |
| Modal and recovery | Respond to road pressure, pause safely, or recover a save. | Choose one event response, Resume, Save, Load, or Recover/New Game; background gameplay is inert. Settings (volume, fullscreen, reduced motion) is the shared settings page, opened from the title or the Esc menu. | Previous notes remain available through History after transient feedback fades. | Modal controls own input exclusively and are reachable by tap/click without keyboard shortcuts. |

Camera framing starts around the first grave, worker, and stockpile, then allows
the full 10 × 8 cemetery to be reached. Visible zoom and recenter controls and
single-finger pan / two-finger pinch work on both compact and wide touch
canvases; desktop right-drag and wheel zoom remain supplements.

## Development

This project uses Rust 2021, Macroquad 0.4, and the sibling
`macroquad-toolkit` path dependency. Game data is embedded from
`assets/data/` through the toolkit data loader; the runtime uses the toolkit
for asset management, persistence, camera transforms, virtual UI, pointer
input, notifications, event dispatch, deterministic RNG, and screenshot
capture.

Run the focused checks from this directory:

```powershell
cargo fmt -- --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
.\publish.ps1
```

Refresh the visual verification captures with:

```powershell
.\scripts\capture_ui.ps1
```

Captures belong directly in `docs/verification/`. The root
`catalog_thumbnail.png` is the title-screen capture used by the catalog.

## Project documentation

- [`gdd.md`](gdd.md) — implemented rules, scope, and future milestone intent.
- [`docs/visual-direction-and-ui-plan.md`](docs/visual-direction-and-ui-plan.md) — visual hierarchy and roadmap.
- `AGENTS.md`, `CODE_STANDARDS.md`, `GAME_DEVELOPMENT_GUIDE.md`, and
  `MACROQUAD_TOOLKIT.md` — managed RustGames standards copied from
  `rust_management/docs`; do not hand-edit these project copies.
