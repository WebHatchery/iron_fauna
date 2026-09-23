# TODO — IRON FAUNA

## UI subtraction — 2026-09-23

Audit and retention decisions: [UI subtraction audit](docs/ui_subtraction_audit.md).

- [ ] **SUB-01 — Title menu:** remove the Traveling Party panel and run-stat strip; chassis stats, bond, inventory totals, and duplicate scrip/battle counts do not support starting or resuming. Keep their existing Codex/bench homes.
- [ ] **SUB-02 — Exploration:** dismiss the permanent “Touch HELP…” strip after first-use guidance; the visible HELP control already provides the route. Keep instructions in HELP and retain movement/interaction controls.
- [ ] **SUB-03 — Battle commands:** move repeated row/SELECT/BACK instructions into first-use guidance and HELP; retain visible controls and the contextual forced-hop warning so subtraction does not hide the input sequence or urgent recovery.
- [ ] **SUB-04 — Battle HUD:** remove the elapsed-seconds counter; it is not an action deadline. Keep pace, costs, and actual cooldowns beside the decisions they affect.
- [ ] **SUB-05 — Battle target selection:** merge the target-name header and “Strike …” heading into one target summary while aiming; preserve exposed-core/limb state and the field target marker. Restore the standalone summary outside the target panel.
- [ ] **SUB-06 — Battle history:** collapse the permanent RECENT list behind a visible tap/click history disclosure; keep temporary event feedback and persistent urgent state visible, and preserve access to missed events before hiding the list.
- [ ] **SUB-07 — Bench:** remove “Rider marks live in Codex → Status” and “Keep this bench on the body…”; these repeat navigation/design guidance rather than loadout information. Rider progression already lives in Codex Status.
- [ ] **SUB-08 — Bench:** move permanent slot-operation and elemental-synergy explanations to first-use guidance/HELP; retain selected-slot prompts, explicit REMOVE, element labels, matching-part synergy flags, and power/strain warnings.
- [ ] **SUB-09 — Bench mount list:** hide limbs with no mounts and omit parenthesized regions when identical to the limb name; these add no equip choice. Keep full anatomy in optional details and retain distinct region mappings for usable mounts.
- [ ] **SUB-10 — Bench portrait:** remove the “bare chassis”/“grafted · N part(s)” caption; the adjacent mount list already states what is fitted. Keep the live portrait and mount assignments.
- [ ] **SUB-11 — Settlement header:** show ring rank only in the ring and scrip only alongside spending decisions such as the shop; hub navigation and item-ante selection do not need these unrelated counters. Keep run-wide inspection in Codex Status.
- [ ] **SUB-12 — Settlement hub/ring:** move the town description and duelist biography paragraphs to tap/click details, and remove the ring heading's slogan. Keep facility-purpose labels, opponent identity, eligibility, rewards, stakes, and loss-relevant information visible before committing.
- [ ] **SUB-13 — Supply Post:** hide the full sell panel when no eligible parts exist; replace it with a compact “No unequipped parts to sell” state and restore the list when applicable. An empty full-height container supports no transaction.
- [ ] **SUB-14 — Codex Items:** move full item-description paragraphs into tap/click selection details; retain names, counts, categories, concise effects, and repair costs/eligibility before use. Flavour prose is not needed across every row at once.
- [ ] **SUB-15 — Codex Equipment at settlements:** remove the two explanatory paragraphs surrounding “Open Grafting Bench”; the labelled action already explains the destination. Retain the road-only restriction/repair route where it affects available actions.
- [ ] **SUB-16 — Codex RUN & SAVE:** remove duplicated steps/battles tallies; retain their Status home. Save/load/exit controls and the unsaved-exit warning are the relevant information here.
- [ ] **SUB-17 — Bestiary:** show the chassis/grafted preview only for the inspected owned species; remove its first-owned fallback when nothing or an unknown species is selected. Retain a concise tap-to-inspect prompt instead of the catch/free tutorial and preserve the unknown-species state.
- [ ] **SUB-18 — Ending ledger:** merge verdict and regional mood into one line per region; two separated statements repeat the outcome. Preserve both the original choice and distinct watched/relapsed consequences, plus the closing reflection.

## Existing verification still outstanding

- [ ] **UI-09 — HELP touch route:** verify exploration, battle, and bench HELP open/close exactly once per tap without forwarding that release; check first-use and returning-player wording on a live touch surface.
- [ ] **UI-11 — Live interaction sign-off:** verify normal/minimum canvases, resize with menus/inspectors open, long dialogue, outcomes, dense collections, and save/load recovery on the actual checkout. Replace applicable captures directly in `docs/verification/` and record the actual input path; existing screenshots do not establish current live-touch behavior.
