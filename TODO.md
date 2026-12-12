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

- [ ] **P2 — Focus bench anatomy on usable mounts.** In `src/ui/outfit.rs`, hide mountless limb rows
  and redundant region labels by default while keeping the full anatomy inspectable and preserving
  distinct usable mappings, REMOVE, power, and strain warnings.

- [ ] **P2 — Verify dense items and battle recovery.** Use local browser automation for long
  dialogue, detail Back, repair/scrolling, exposed-core targeting, save/load, outcomes, and resize
  with menus open. Fix reproduced clipping and replace equivalent captures.

## Desktop resolution

- [x] **Verify the 1920x1080 request and default layout.** `src/main.rs` requests
  1920x1080. A standard hidden capture with no size override produced
  `ui_settings.png` and `ui_overworld.png` at 1904x1022 on this 1080p host; the
  decorated client/work-area clamp is expected, so the game does not force
  fullscreen or request an oversized window. Settings and overworld controls
  fit that client area. A separate hidden 1280x720 capture also fit both pages.
- [ ] **Check interactive display settings.** Hidden captures do not dispatch
  clicks or keyboard input; still verify pointer alignment, fullscreen toggle
  persistence, and returning to the same encounter after editing Combat Pace
  with a fresh profile. No real save or setting was changed in this pass.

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

- [ ] **Battle, aim and verdict** (`src/ui/battle/hud.rs`, `src/ui/battle.rs`, `src/ui/verdict.rs`).
  Replace permanent RECENT rows and backing with a visible history action. Retain
  missed events, transient impacts, target, rider, vital state and urgent graft
  failures. Collapse spent action boxes into outcome and return. Check aim, items,
  severance and defeat at 960×540.

- [ ] **Camp and settlement** (`src/ui/outfit.rs`, `src/ui/settlement.rs`).
  The roster, creature and service lists pull equally. Remove repeated row buttons
  and storage frames. Give the selected creature space with compatibility, cost
  and equip or buy. Defer service descriptions. Check empty storage and full
  party.

### P2

- [ ] **Codex and ledger** (`src/ui/codex.rs`, `src/ui/bestiary.rs`, `src/ui/codex/items.rs`, `src/ui/codex/tabs.rs`, `src/ui/details.rs`, `src/ui/ledger.rs`).
  Replace bright tab plates and repeated entry actions with a quiet category
  selector and tappable names. Keep discovered art and one detail view. Check
  unknown entries, long inventory and opening by tap and Tab.

- [ ] **Overworld and Help** (`src/ui/overworld.rs`, `src/ui/outfit/help.rs`).
  Keep the terrain open. Retire routine travel text and strip idle message
  surrounds. Keep immediate interaction and danger near the rider with Help
  accessible. Test arrival and encounter transition.

### P3

- [ ] **Menu** (`src/ui/battle/menu.rs`).
  Keep one entry action prominent. Lose redundant key captions and extra utility
  frames. Check fresh start and return.
