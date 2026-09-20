# Tiny Necromancer TODO

## UI_STYLE review — 2026-09-20

The initial audit was planning-only; the first verified UI slice is recorded
below. The previous file contained only “No outstanding AI-agent tasks.” There
were no existing task checkboxes or completion records to merge or remove.

### Evidence and implementation order

Read `AGENTS.md`, `UI_STYLE.md`, `CODE_STANDARDS.md`,
`GAME_DEVELOPMENT_GUIDE.md`, `README.md`, `gdd.md`, and
`docs/visual-direction-and-ui-plan.md`. No applicable `PROJECT_AGENTS.md` was
found in this project or its workspace parent. Inspected the UI renderers,
runtime input/action dispatch, camera/layout helpers, authored costs and text,
capture harness, and existing layout tests.

Visually inspected existing captures in `docs/verification/`:

- 1280 × 720: `ui_gameplay.png`, `ui_colony.png`, `ui_domain.png`,
  `ui_notes.png`, `ui_research.png`, `ui_paused.png`, `ui_event.png`.
- 800 × 600: `ui_gameplay-compact.png`,
  `ui_kiln-supply-inspector-compact.png`, `ui_market-contract-compact.png`.

These were the audit baseline. The current implementation now has fresh native
captures at 1280 × 720, 800 × 600, and 360 × 640 in `docs/verification/`, plus
focused layout, responsive, and input-ownership tests. A second pass added
selection-aware framing, compact operational warnings, and specific resource
blockers. Live embedded-browser touch and display-scaling coverage remains
explicitly tracked by UI-11.

Implement in order: establish the screen contract, recompose the surfaces and
camera, secure input ownership/recovery, then simplify information and feedback.
Tasks reference dependent tasks by ID. Keep changes cohesive, use toolkit
layout/camera/input helpers, preserve simulation rules and saves, and keep Rust
files within the 800-line limit. Do not interpret the tasks as permission to
remove costs, meaningful warnings, access to help, or recovery controls.

### Verified findings and implementation tasks

- [x] **UI-01 — Record a screen brief and an explicit viewport support contract.**
  - **Screen/files:** All phases; `README.md`, `gdd.md`,
    `docs/visual-direction-and-ui-plan.md`, `src/ui/layout.rs`.
  - **Evidence/problem:** The visual plan describes a 1280 × 720 baseline,
    800 × 600 captures and a 360 × 640 navigation stress check, but README/GDD
    do not declare an unambiguous minimum supported canvas. The plan still
    lists touch gestures as future work in one table while recording them as
    implemented elsewhere. It does not give the complete current §1 screen
    brief for each materially different decision.
  - **Change:** Record current decision, dominant focus, primary action and
    constraints, supporting/deferred information, camera, and touch feedback
    for early play, placement/zones, management, and modal/recovery states.
    Adopt 1280 × 720 normal, 800 × 600 compact landscape, and 360 × 640 minimum
    portrait as the implementation verification targets, or explicitly revise
    the support contract with evidence before changing layouts. Reconcile
    obsolete claims without erasing the existing implementation history.
  - **Acceptance:** An agent can tell what earns screen space in each phase and
    what “minimum supported” means for the actual browser canvas.
  - **Verify:** Completed in `README.md`; visible controls and the 1280 × 720,
    800 × 600, and 360 × 640 native capture matrix are now the shared review
    contract. Embedded-browser verification remains in UI-11.

- [x] **UI-02 — Recompose ordinary play around the cemetery and one dismissible action surface.**
  - **Depends on:** UI-01; establish this geometry before typography work.
  - **Screen/files:** Desktop and compact playing/selection/management;
    `src/ui.rs::draw_game_ui`, `src/ui/hud.rs::draw_inspector` and
    `draw_command_dock`, `src/ui/layout.rs::UiLayout::for_dimensions`,
    `src/ui/responsive.rs::draw_compact_sheet`, `src/ui/panels.rs::draw_minimap`.
  - **Evidence/problem:** Gameplay captures show status cards, bordered notes,
    a command dock, and a large inspector competing with the map. Colony,
    Domain, Notes and Research retain the inspector alongside the management
    panel; the ground inspector often contains almost no actionable content.
    The minimap is drawn after the inspector and overlaps its lower portion.
    There is no inspector-dismiss intent. Compact layout permanently assigns
    54% of height to the sheet (62% for management), even with no selection;
    at 800 × 600 ordinary play leaves only 276 pixels of world height.
  - **Change:** Introduce visible inspector close/collapse and compact-sheet
    expand/collapse actions. Remove the empty ground inspector and redundant
    INSPECTOR/COMMANDS/COMMAND SHEET headings. Let management replace the
    selected-object surface, with a clear return to selection. Make the
    minimap optional and hide it while the inspector needs the same space.
    Use a compact contextual action strip when the sheet is collapsed.
    Keep navigation utilities visually separate from gameplay commands.
  - **Acceptance:** Normal play has at most 2–3 strongly emphasized regions:
    the world, the current decision, and restrained status/urgent feedback.
    Meet the existing desktop plan's 75% unobscured-world target when collapsed
    and 60% with an inspector; compact ordinary play gives the world most of
    the canvas. Planning screens may prioritize their comparison explicitly.
  - **Verify:** Fresh gameplay, placement, Research, Domain, and Pause captures
    cover all target sizes; layout tests cover collapsed/expanded sheets and
    touch-sized dismissal. Empty-ground suppression and panel replacement are
    code-covered. Live tap sequencing remains in UI-11.

- [ ] **UI-03 — Frame the active cemetery at a useful selection scale.**
  - **Depends on:** UI-02's available world area.
  - **Screen/files:** Early/colony play, placement and resize;
    `src/ui/components.rs::GridView`, `src/game.rs::update_camera`,
    `src/game/actions.rs` camera actions, `src/ui/layout.rs`.
  - **Evidence/problem:** `GridView::new` fits the entire 10 × 8 grid to the
    remaining height. At 800 × 600 this produces approximately 34.5-pixel
    tiles in ordinary play and 28.5-pixel tiles with management open, before
    zoom. Captures show small actors centered in a narrow map with large dark
    side areas; the documented close early-game view is not achieved there.
    Camera bounds are fixed offsets rather than derived from reachable map
    extents. Touch camera controls and gestures are compact-only.
  - **Change:** Choose default framing around the starting grave, worker and
    stockpile; grow to useful colony framing as needed. Derive pan limits and
    recenter from map bounds and unobscured world area. Preserve player zoom
    and focus across sheet changes/resizes. Provide visible zoom/recenter and
    a touch pan path on wide touch canvases too, using toolkit transforms.
  - **Acceptance:** Actors, graves and placement targets are distinguishable
    and selectable; every usable tile is reachable without a mouse. Opening
    a sheet does not unexpectedly lose the selected object or force a new zoom.
  - **Verify:** At all target sizes, tap adjacent graves/workers, pan to each
    map edge, zoom to both limits, recenter, open/close an inspector, resize,
    and place/cancel near edges. Check picking at browser/display scaling.
    This pass verified selection-aware default focus, derived bounds, visible
    controls, and native captures, not live pan limits. **Remaining:** complete
    edge/resize/touch verification in the browser.

- [x] **UI-04 — Make drawn surfaces own input and make modals exclusive.**
  - **Depends on:** Share the geometry introduced by UI-02; prioritize before
    accepting any changed interaction surface.
  - **Screen/files:** Desktop HUD, zones, alerts, inspectors, events/pause;
    `src/ui.rs::ui_occludes`/`draw_game_ui`, `src/ui/research.rs`,
    `src/ui/panels.rs`, `src/ui/responsive.rs`, `src/game.rs::update_camera`,
    `src/game/actions.rs::apply_action`, `tests/ui_layout.rs`, `tests/ui.rs`.
  - **Evidence/problem (code-confirmed, not live reproduced):** The inspector
    draws 516 pixels high but blocks only 454. Zones draw from y=410 while
    occlusion starts at y=460. Feed, minimap and much of the status strip are
    absent from desktop occlusion. HUD buttons process the pointer before
    event/pause overlays are drawn; some underlying commands remain enabled.
    Camera handling checks the world rectangle rather than active UI ownership.
    These paths can emit world or background intents from a UI interaction.
  - **Change:** Derive drawing and hit/gesture exclusion from the same layout
    rectangles; consume each interaction at the topmost eligible surface.
    Render background UI inert while a modal owns input and gate incompatible
    actions at dispatch. Suppress camera gestures that start on UI or modals.
  - **Acceptance:** One release produces only the intended action. Reading or
    closing a panel never selects/moves/paints/places behind it; event choices
    and pause controls cannot also activate obscured gameplay controls.
  - **Verify:** Completed with shared occlusion geometry, modal short-circuiting,
    touch gesture ownership, and focused UI regression tests. Native captures
    cover placement, management, and Pause; live mouse/touch edge checks remain
    in UI-11.

- [x] **UI-05 — Restore compact save/recovery access and an explicit exit from zone painting.**
  - **Depends on:** UI-02/UI-04 surface ownership.
  - **Screen/files:** Compact Pause and both zone editors;
    `src/ui/responsive.rs::draw_compact_sheet`,
    `src/ui/components.rs::draw_paused_overlay`,
    `src/ui/research.rs::draw_zones_panel`,
    `src/ui/responsive/panels/zones.rs`, `src/game/actions.rs::toggle_panel`,
    `toggle_zone` and `cancel_placement`.
  - **Evidence/problem (code):** Compact Pause returns after drawing a Resume
    instruction; it offers neither Save nor Load, although desktop Pause does.
    Desktop disables the active zone tool, so it cannot toggle itself off.
    Closing/switching panels does not clear `zone_mode`; the visible placement
    cancel appears only for building placement. A keyboard Escape path exists.
  - **Change:** Give compact Pause a utility-only surface with Resume, Save and
    Load, save availability/recovery feedback, and an understandable return.
    Add a visible Done/Cancel painting control in both layouts; leave painting
    on close or keep its active mode and exit control explicit after closing.
    Preserve the useful separation of desktop save management from job actions.
  - **Acceptance:** A keyboard-free player can save, reload and resume, and
    leave every editing mode without accidentally painting instead of selecting.
  - **Verify:** Fresh compact Pause captures show Resume/Save/Load and recovery
    feedback; placement captures show the visible cancel path. Action dispatch
    tests and explicit Done/close handling cover zone exit. Full live save/load,
    load-error, and touch painting paths remain in UI-11.

- [ ] **UI-06 — Reveal advanced tools gradually and foreground the selected object's next action.**
  - **Depends on:** UI-02; coordinate explanations with UI-10.
  - **Screen/files:** Early play through research unlocks; `src/ui/hud.rs`,
    `src/ui/hud/grave.rs`, `src/ui/hud/inspectors.rs`,
    `src/ui/responsive.rs::draw_compact_navigation`,
    `src/ui/responsive/selection.rs`, `src/ui/research.rs`,
    `src/ui/panels.rs`, `src/ui/responsive/panels.rs`.
  - **Evidence/problem:** Initial captures show WARDS=0 and locked Zones/Domain
    beside immediately useful commands. Orders and Research are available
    before their relevant discoveries; research renders the full later tree.
    Grave actions retain disabled Dig and Raise alongside unrelated material
    orders. Worker controls expose Refine before a kiln exists. Equal button
    treatment makes the first useful action harder to identify.
  - **Change:** Keep core resources and suspicion visible; reveal wards when
    obtainable/owned or needed. Introduce repeat orders at Binding Routines,
    zones at Gravecraft and domain tools at Stewardship, using stable slots or
    a consistent More surface. Show current/next reachable research by default,
    with a deliberate full-tree disclosure. Emphasize Dig for an undisturbed
    grave and Raise with costs when appropriate; move general worker/material
    commands to their contextual surface without making them hard to discover.
    Preserve valid early building and hauling routes; gate by actual mechanics.
  - **Acceptance:** New players can dig, haul and raise without understanding
    district policy. Unlocks reveal one understandable next capability, existing
    controls remain findable, and equally valid choices retain equal emphasis.
  - **Verify:** Capture initial, digging, dug, Binding Routines complete,
    Gravecraft and Stewardship states at all target sizes; complete the initial
    loop with taps only and load a late-game save to verify all earned tools.
    **Remaining:** finish the staged research reveal and touch-only progression
    review across early and late saves.

- [ ] **UI-07 — Keep real costs, prerequisites and production blockers beside the action.**
  - **Depends on:** UI-02/UI-06; do not hide essential facts during subtraction.
  - **Screen/files:** Build, Undead, Research and kiln selection;
    `src/ui/responsive/panels.rs::draw_compact_build_panel`,
    `src/ui/panels.rs::draw_undead_panel`, `src/ui/research.rs`,
    `src/ui/production.rs::draw_compact_kiln`, authored building/undead data,
    existing engine affordability/production helpers.
  - **Evidence/problem:** Compact Build labels/checks bones and wood but omits
    the Grave Lantern's authored 8 mana cost. Brute buttons disable for a
    missing Notable corpse without naming that prerequisite beside the button.
    Desktop research enables Study from reachability while compact also checks
    affordability. The compact kiln capture/code has recipe/queue buttons but
    lacks the desktop remaining-input readout; players cannot see why a requested
    cycle is waiting from that inspector. Reinforcement occupies its first row.
  - **Change:** Present complete costs and specific disabled reasons from the
    shared gameplay eligibility model. Add compact kiln current recipe,
    missing bones/wood and Haul/Refine need, progress and reserved count next to
    its load/queue action. Put reinforcement behind secondary building details;
    reveal cancellation only when meaningful, retaining its refund explanation.
  - **Acceptance:** A player can predict whether an action will work and explain
    a blocked kiln without opening an unrelated board. Cost display and
    eligibility agree across layouts and with authoritative engine checks.
  - **Verify:** At all sizes, test insufficient mana with enough bones/wood,
    no Notable corpse, research prerequisites/shortages, kiln awaiting input,
    no Refine worker, active and full queues, cancellation/refund, and completed
    production. Use current-state feedback that survives notification expiry.
    **Remaining:** align every disabled production action with a specific
    blocker and complete the dense-state browser checks.

- [ ] **UI-08 — Give dense management screens deliberate disclosure and readable flow.**
  - **Depends on:** UI-02/UI-06/UI-07; restructure before shrinking type.
  - **Screen/files:** Domain, Research, Orders, Notes, compact kiln/market;
    `src/ui/domain.rs`, `src/ui/research.rs`, `src/ui/orders.rs`,
    `src/ui/panels.rs`, `src/ui/responsive/panels.rs` and its `domain.rs`,
    `src/ui/production.rs`, `src/ui/market.rs`, `tests/ui_responsive.rs`.
  - **Evidence/problem:** Domain capture repeats global undead/wards/pressure
    and storage, stacks rule/ledger/staffing/route summaries, and gives overlay
    toggles more emphasis than the actual bottleneck. Long rule text is cut
    short. Compact navigation intentionally drops to 9-pixel text at 360 wide
    and renames Undead/Research/Domain to Dead/Tech/Rules. Collections use fixed
    offsets without scrolling: six Orders rows extend to sheet.y+370, while
    the 360 × 640 management sheet caps at 390 pixels. That is tight geometry,
    not proof of usable text or complete dense-state fit.
  - **Change:** Lead Domain with the current operational problem and its locate/
    resolve action. Group current demand and reachable staffing by district;
    move rule explanations and lifetime ledgers to explicit details/history.
    Remove duplicate global cards. Give Research room for a readable effect and
    cost; remove purely decorative row borders/headings. Use scrolling, paging
    or a readable More menu for long lists and navigation, with stable labels,
    visible dismissal and generous spacing instead of compressed abbreviations.
  - **Acceptance:** Players can read complete costs, policies and blocker text,
    find the primary action, and reach every list entry without tiny fonts.
    Essential targets meet the project's 44-logical-pixel intent after scaling;
    meaningful targets do not overlap even when touch areas expand.
  - **Verify:** All agreed sizes plus increased browser/display scale; long
    worker names, large totals, seven notes, six priorities, full production
    queue, district route gap and active market contract. Scroll/tap to the last
    item and close without issuing an underlying map action. Check narrow
    readability visually rather than preserving the test's 9-pixel expectation.
    **Remaining:** complete the equivalent dense-state browser checks for market
    and production; Domain now fits its final action at 800 × 600 and compact
    Notes now pages through the full archive without shrinking type.

- [ ] **UI-09 — Separate fading events from persistent, actionable current warnings.**
  - **Depends on:** UI-02/UI-08; retain history and recovery routes.
  - **Screen/files:** Ordinary desktop/compact play, Domain and Notes;
    `src/ui/panels.rs::draw_feed`/`draw_feed_history`,
    `src/ui/responsive.rs`, `src/ui/responsive/panels.rs`,
    `src/ui/responsive/panels/domain.rs`, `src/game.rs` notifications,
    `src/engine/alerts.rs`.
  - **Evidence/problem:** Desktop field notes never disappear: alpha clamps at
    0.42 and the bordered tray remains. Tutorial-like text therefore persists
    as if it were current state. Colony alerts use large, bright buttons beside
    already busy controls. Compact ordinary play has no equivalent operational
    alert tray; Notes shows history, while selected advisories live in Domain.
    History/ledger totals and current conditions are mixed across these views.
  - **Change:** Let routine event lines expire completely into a quiet History
    entry point; use source-local feedback where it communicates the change.
    Keep unresolved current blockers as concise, prioritized warnings that
    select their source. Provide that warning path on compact play before
    Domain unlock, expanding details on demand. Reserve strong alert treatment
    for urgent pressure/blockers; keep routine receipts out of persistent HUD.
  - **Acceptance:** Calm play becomes visually calm after feedback expires;
    unresolved storage/route/production problems remain findable. Important
    outcomes can be understood from updated state or reopened History.
  - **Verify:** At each size, observe a routine event for more than 18 seconds,
    reopen its history, then trigger storage full, missing kiln input, blocked
    route and pressure escalation. Tap each warning to its source, resolve it,
    and confirm it clears without suppressing another urgent warning.
    **Remaining:** verify source navigation, expiry, and resolution across the
    dense operational states; the compact collapsed strip now exposes the first
    current warning before Domain unlock.

- [ ] **UI-10 — Replace permanent teaching and technical copy with reopenable contextual help.**
  - **Depends on:** UI-06 establishes the visible action names.
  - **Screen/files:** Title, first grave/worker, camera and unlock prompts;
    `assets/data/text.json`, `src/game.rs::new`, `src/ui/hud/grave.rs`,
    `src/ui/hud.rs`, `src/ui/responsive.rs`,
    `src/ui/responsive/selection.rs`, `src/ui/components.rs`.
  - **Evidence/problem:** Initial grave and field-notes captures repeat timber/
    hauling instructions; compact grave always draws the ready hint regardless
    of state. Camera gesture prose is permanent. New-game text names “Dig
    Graves” rather than the displayed Assign Dig control. Startup notifications
    expose an authored texture count. Compact title calls itself a “command
    sheet for small screens”; desktop title claims Settings/Quit through window
    controls, which does not describe a supported in-game/browser settings path.
    These are concrete demo-like presentation remnants, not evidence that the
    whole game still uses an unchanged template.
  - **Change:** Teach the first dig/haul/raise and each new tool with short,
    dismissible prompts naming the exact visible control. Retire completed
    instructions and add a visible Help route in the quiet utility surface.
    Keep necessary mode labels and unfamiliar-symbol explanations available.
    Replace technical title/startup copy with game-facing text; report genuine
    asset failures clearly, and describe only implemented utility routes.
  - **Acceptance:** Instructions help the current decision, disappear once
    learned, and can be reopened without keyboard/hover. Title remains about
    starting/continuing the cemetery; ordinary play carries no branding banner.
  - **Verify:** New Game through first raise and first research unlock with touch;
    dismiss/reopen help, load a progressed save, select a dug grave, and check
    title/loading/error copy at all agreed sizes.
    **Remaining:** replace the remaining persistent teaching lines with
    dismissible, reopenable prompts tied to the current action; title/startup
    copy and the More-surface help route are now game-facing.

### Further inspection and final verification (not established defects)

- [ ] **UI-11 — Complete live browser/touch and dense-state verification after the changes.**
  - **Depends on:** UI-01 through UI-10; verify each implementation increment as
    well, rather than postponing all interaction checks to the end.
  - **Screen/files:** `scripts/capture_ui.ps1`, `src/game/capture.rs` and its
    scene modules, `docs/verification/`, `tests/ui*.rs`, README/GDD screen brief.
  - **Gap/effect:** Saved native captures cannot prove current browser behavior,
    touch gesture ownership, text at display scaling, wide touch navigation,
    or phone-size dense scenes. The visual plan mentions a 360 × 640 navigation
    stress state, but that alone does not verify the full game there. Live
    placement validity/feedback, mobile event descriptions, alert expiry and
    error recovery remain unverified by this audit; do not label them broken
    solely because verification is missing.
  - **Action:** Capture current normal and minimum-size states and exercise the
    actual browser canvas, including embedded play. Cover title/continue,
    initial loop, selected worker/building, zoomed placement/cancellation, zones,
    research transition, dense Domain/Notes, kiln shortage/queue, market contract,
    urgent event, pause/save/load, victory and supported error recovery. Use the
    specific touch paths above; inspect notification placement against status
    and modal controls. Record actual canvas sizes, scale and input method.
  - **Acceptance:** Each §9 UI_STYLE checklist item has screenshot and interaction
    evidence or an explicit remaining limitation. No invented scenes, hidden
    keyboard dependency, clipped essential action, duplicate activation or
    misleading cost. Verify state still explains important outcomes after
    transient feedback ends.
  - **Delivery:** Replace equivalent captures directly in `docs/verification/`;
    do not make screenshot subfolders. Run focused relevant checks and
    `./publish.ps1` without parameters after meaningful game changes, report
    results/blockers, and commit each independently useful major change under
    the shared commit style. The initial documentation-only audit did not run
    the game, tests, capture harness or publisher; this implementation pass
    records those results separately and does not conflate native capture
    evidence with live-browser evidence.
    **Remaining:** complete the embedded browser canvas interaction review;
    this environment exposed the hosted canvas at its 300 × 150 default size,
    so native captures and code/tests do not substitute for that final check.
