# TODO — IRON FAUNA

## UI subtraction

Details and retention decisions: [audit](docs/ui_subtraction_audit.md).

- [ ] **SUB-02 — Exploration:** dismiss the permanent HELP hint after first-use guidance; preserve HELP and movement/interaction controls.
- [ ] **SUB-03 — Battle commands:** move repeated row/SELECT/BACK instructions into first-use guidance and HELP; retain visible controls and forced-hop warnings.
- [ ] **SUB-05 — Battle targets:** combine target name, limb/core state, and Strike heading while aiming; keep the field marker and restore the standalone summary outside aiming.
- [ ] **SUB-06 — Battle history:** replace permanent RECENT rows with a visible history disclosure; preserve missed-event access, temporary feedback, and urgent state.
- [ ] **SUB-08 — Bench:** move slot-operation and synergy explanations into first-use guidance/HELP; retain slot prompts, REMOVE, element/synergy labels, and power/strain warnings.
- [ ] **SUB-09 — Bench mounts:** hide mountless limbs and redundant region labels; keep full anatomy in optional details and distinct region mappings on usable mounts.
- [ ] **SUB-11 — Settlement header:** show rank only in the ring and scrip beside spending decisions; keep run-wide totals in Codex Status.
- [ ] **SUB-12 — Settlement details:** put town and duelist biographies behind tap/click details; remove the ring slogan while preserving opponent, eligibility, rewards, stakes, and loss consequences.
- [ ] **SUB-13 — Supply Post:** replace an empty sell panel with “No unequipped parts to sell”; restore the list when eligible parts exist.
- [ ] **SUB-14 — Codex Items:** show full descriptions on tap/click selection; retain names, counts, categories, concise effects, and repair costs/eligibility.

## Interaction and layout verification

- [ ] **UI-09 — HELP:** verify one open/close per tap without forwarding releases in exploration, battle, and bench; check first-use and returning-player wording on a live touch surface.
- [ ] **UI-11 — Live review:** verify normal/minimum canvases, resize with menus open, long dialogue, outcomes, dense collections, and save/load recovery on this checkout. Replace captures in `docs/verification/` and record the actual input path; screenshots alone do not verify touch behavior.
- [ ] **UI-12 — Header overlaps:** reflow the Codex control hint away from CLOSE CODEX and the bench scrip total away from HELP; check normal/minimum canvases and large totals.
