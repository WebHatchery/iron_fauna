# IRON FAUNA TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Verify Codex opening with touch.** After New Game, use emulated touch to open Codex,
  change tabs, and close it at the minimum supported canvas without triggering the underlying map.

- [ ] **P1 - Verify Help input ownership.** Exploration and battle return early while Help owns
  input; the bench also blocks underlying scrolling and actions. Exercise open/close in all three
  screens with pointer and touch, including drags and releases over underlying controls.

- [ ] **P2 — Finish contextual teaching.** Apply SUB-03/08 from `docs/ui_subtraction_audit.md`:
  retire repeated row-selection and bench-operation instructions after first use while retaining
  Help, forced-hop warnings, slot prompts, and exact replacement consequences. Verify exploration's
  first-step prompt dismisses and Help remains available with agent-driven input at 1920×1080.

- [ ] **P2 — Make battle history an optional disclosure.** Replace permanent RECENT rows in
  `src/ui/battle/hud.rs` with a visible history action; retain missed-event access, transient combat
  feedback, and urgent current state.

- [ ] **P2 — Focus bench anatomy on usable mounts.** In `src/ui/outfit.rs`, hide mountless limb rows
  and redundant region labels by default while keeping the full anatomy inspectable and preserving
  distinct usable mappings, REMOVE, power, and strain warnings.

- [ ] **P2 — Verify dense items and battle recovery.** Use local browser automation for long
  dialogue, detail Back, repair/scrolling, exposed-core targeting, save/load, outcomes, and resize
  with menus open. Fix reproduced clipping and replace equivalent captures.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1904x1022. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
