# IRON FAUNA TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Reproduce the browser navigation failure after New Game.** Follow the CODEX/navigation
  issue recorded in the existing UI review; inspect `src/game.rs` and `src/ui/overworld.rs` with
  agent-driven browser input. Fix the cause only after identifying the active state and input path.

- [ ] **P1 — Make Help consume its own release.** Exercise open/close in exploration, battle, and
  bench through `src/ui/overworld.rs`, `battle.rs`, and `outfit.rs`; ensure one tap produces one
  transition and never selects an action underneath.

- [ ] **P2 — Finish contextual teaching.** Apply SUB-02/03/08 from `docs/ui_subtraction_audit.md`:
  retire repeated movement, row-selection, and bench-operation instructions after first use while
  retaining Help, forced-hop warnings, slot prompts, and exact replacement consequences.

- [ ] **P2 — Make battle history an optional disclosure.** Replace permanent RECENT rows in
  `src/ui/battle/hud.rs` with a visible history action; retain missed-event access, transient combat
  feedback, and urgent current state.

- [ ] **P2 — Focus bench anatomy on usable mounts.** In `src/ui/outfit.rs`, hide mountless limb rows
  and redundant region labels by default while keeping the full anatomy inspectable and preserving
  distinct usable mappings, REMOVE, power, and strain warnings.

- [ ] **P2 — Verify dense items and battle recovery.** Use local browser automation for long
  dialogue, detail Back, repair/scrolling, exposed-core targeting, save/load, outcomes, and resize
  with menus open. Fix reproduced clipping and replace equivalent captures.
