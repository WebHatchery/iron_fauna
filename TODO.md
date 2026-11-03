# TODO — IRON FAUNA

## UI subtraction

Details and retention decisions: [audit](docs/ui_subtraction_audit.md).

- [ ] **SUB-02 — Exploration:** dismiss the permanent HELP hint after first-use guidance; preserve HELP and movement/interaction controls.
- [ ] **SUB-03 — Battle commands:** move repeated row/SELECT/BACK instructions into first-use guidance and HELP; retain visible controls and forced-hop warnings.
- [ ] **SUB-06 — Battle history:** replace permanent RECENT rows with a visible history disclosure; preserve missed-event access, temporary feedback, and urgent state.
- [ ] **SUB-08 — Bench:** move slot-operation and synergy explanations into first-use guidance/HELP; retain slot prompts, REMOVE, element/synergy labels, and power/strain warnings.
- [ ] **SUB-09 — Bench mounts:** hide mountless limbs and redundant region labels; keep full anatomy in optional details and distinct region mappings on usable mounts.

## Interaction and layout verification

- [ ] **UI-09 — HELP:** verify one open/close per tap without forwarding releases in exploration, battle, and bench; check first-use and returning-player wording on a live touch surface.
- [ ] **UI-11 — Live review:** investigate browser CODEX/navigation clicks producing no transition after New Game. Then verify detail open/back, dense-item scrolling/repair, exposed-core targeting, resize with menus open, long dialogue, outcomes, and save/load at normal/minimum canvases. Replace evidence in `docs/verification/` and record the input path; screenshots alone do not verify touch.

## Settings and display

- [ ] Add a Fullscreen toggle to Settings and persist/apply the player's display preference.
