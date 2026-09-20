# TODO — IRON FAUNA

## UI review follow-up — 2026-09-20

The composition audit is complete for the implemented UI scopes. The current
source and fresh capture evidence cover:

- The 1280×720 logical canvas, 960×540 supported minimum, letterboxed pointer
  mapping, below-contract warning, and screen briefs in `README.md`.
- Battle composition, target readouts, bounded command panels, deliberate row
  selection, visible enemy switching, costs, cooldowns, disabled reasons, and
  touch-sized recovery controls.
- Bounded scrolling for the bench, stores, sales, stake picker, Codex, and
  battle menus, with scroll gestures suppressing accidental release actions.
- Bench focus on the selected war-body and graft, explicit REMOVE/replace
  actions, compatibility and repair information, and rider progression moved
  to Codex Status.
- Overworld framing, readable rider/interactable labels, reserved dialogue
  space, and visible UP/LEFT/DOWN/RIGHT controls.
- Menu and Codex utility separation, debug-only Dev Battle, meaningful run
  counts, Bestiary access from Codex, persistent tap inspection, and the
  ending-only ledger decision documented from the normal-play trace.
- Reopenable HELP surfaces for exploration, battle, and the bench.

Fresh evidence is stored directly in `docs/verification/`. Normal and minimum
captures use 1280×720 and 960×540 actual canvases. The 640×360 and 390×844
captures show the recoverable enlarge-window message. Current dense captures
include battle root/target/items, selected bench removal, supply shop, stake
selection, help overlays, Codex, Bestiary silhouettes, verdict choices, and the
ledger.

## Remaining verification

- [ ] **UI-09 — Verify the help route on a live input surface.** Use native or
  embedded-browser touch to open and close HELP in exploration, battle, and the
  bench; confirm a tap opens exactly once, a second tap closes it, and the
  underlying screen does not receive that same release. Confirm first-use and
  returning-player wording with a physical touch trace.

- [ ] **UI-11 — Complete live interaction sign-off.** Repeat the fresh capture
  review on a live native/browser surface with touch, including resize while a
  menu or inspector is open, long dialogue, a battle outcome, dense multi-page
  collections, and save/load recovery. Record the actual input path and any
  defects in `docs/verification/`. Current captures prove rendered geometry and
  source-level release handling; the native/browser touch path is still
  unverified because no controllable game surface was available in this run.
