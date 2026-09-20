# TODO — IRON FAUNA

## Previous backlog status

Before this review, this file recorded: “No AI-agent tasks remain.” There were
no individual tasks or completion checkboxes to carry forward.

## UI_STYLE review — 2026-09-20

Audit and planning only; no UI implementation accompanies this review. Apply
`UI_STYLE.md` §§1–9 and `CODE_STANDARDS.md` §§7, 11–12 when implementing.
Tasks below are ordered by player impact and dependencies, starting with
composition rather than decorative polish. UI-03 is a battle-input blocker
and should be fixed alongside UI-02 before accepting its interaction review.

### Evidence and verification boundaries

- Read project `AGENTS.md`, `UI_STYLE.md`, `CODE_STANDARDS.md`,
  `GAME_DEVELOPMENT_GUIDE.md`, `README.md`, and `game_design.md`. No
  project-local `PROJECT_AGENTS.md` was found.
- Inspected actual screen renderers, battle input/menu handling, overworld
  camera and pointer conversion, Codex tabs, state transitions in `game.rs`
  and `game/actions.rs`, and capture seeding in `game/capture.rs`.
- Visually inspected existing 1280×720 images in `docs/verification/`:
  `ui_menu.png`, `ui_overworld.png`, `ui_factory.png`, `ui_battle_aim.png`,
  `ui_battle_juice.png`, `ui_settlement.png`, `ui_outfit.png`, `ui_codex.png`,
  `ui_codex_system.png`, `ui_bestiary.png`, `ui_verdict.png`, `ui_ledger.png`.
  These are historical evidence, not fresh captures of current HEAD. Several
  omit touch buttons now present in source; the Codex overview also shows an
  older tab set. Do not infer missing current controls from those pictures.
- No live native/browser run, fresh capture, physical touch test, or minimum
  viewport verification was performed. Code-derived interaction failures and
  geometry risks below are explicitly distinct from visual observations.
- Normal logical rendering is 1280×720; no supported minimum is declared.
  Until UI-01 establishes the contract, use 1280×720, 960×540, and 640×360
  **actual canvas sizes** as the review matrix, plus a narrow 390×844 host
  viewport to determine portrait/embedded behavior. These are proposed test
  sizes, not claims of existing support. Repeat task-specific checks at the
  declared normal and minimum sizes after that decision.
- Preserve what already works conceptually: the world occupies the overworld
  background; quests are conditional; Fund the Watch is conditional on region
  state; unknown bestiary species remain silhouettes; verdict choices explain
  consequences and deserve equal emphasis; the ledger is a legitimate
  comparison screen. Do not remove essential warnings to reduce panel counts.

### Verified findings — implementation backlog

- [ ] **UI-01 — Establish screen composition and a real viewport contract.**
  **Screens/files:** all phases; `README.md` or `game_design.md`, `src/ui.rs`
  (`LOGICAL_WIDTH`, `LOGICAL_HEIGHT`, `logical_mouse_position`), `src/game.rs`
  (`draw`), `src/main.rs`, `game_page.json`.
  **Observed:** documentation lacks the seven-part screen briefs and minimum
  viewport required by UI_STYLE. All screens use the same fixed logical
  canvas; many controls are only 26–38 logical pixels high. At half-size
  scaling, a 34-pixel control has only 17 physical pixels of height. This is
  a code-derived sizing risk, not a completed small-screen usability test.
  **Change:** record the current decision, dominant focus, primary action and
  costs, supporting/deferred facts, layout/camera, and touch feedback for
  exploration, battle, bench, settlement, Codex, verdict, and menu. Implement
  responsive layout rules using toolkit viewport/layout/pointer helpers:
  collapse or reflow secondary content before shrinking text. Share layout
  geometry between rendering and input rather than duplicating hit rectangles.
  Declare normal/minimum canvas sizes and portrait/embedded handling.
  **Acceptance:** normal play has one focal world/decision area, at most 2–3
  strongly competing regions, and quiet utilities. Adopt and verify a usable
  physical touch-target floor (proposed 44×44 CSS pixels) with adequate spacing;
  text stays readable without browser zoom.
  **Verify:** use the full review matrix above, resize while a menu/inspector
  is open, test display scaling and non-16:9 canvases, and tap corners and
  central targets. Record actual canvas dimensions, not just window size.
  **Dependency:** foundation for the layout changes below.

- [ ] **UI-02 — Make the encounter and selected command dominate battle.**
  **Screens/files:** normal combat, aiming, paused and exposed-rider states;
  `src/ui/battle.rs` (`unit_slot`, `size_radius`, `draw`, `draw_touch_controls`),
  `src/ui/battle/hud.rs`, `src/ui/battle/menu/draw.rs`.
  **Observed:** historical aim/juice images show tiny combatants separated by
  large empty space, with status, target prose, commands and log spread across
  the canvas. Source still fixes units to x≈300/980, y=180–400 and radii 20–54.
  Current target text starts at x=940/y=50 while PAUSE occupies x=1090–1240,
  y=24–60: these share space by code geometry; current visual occlusion needs
  a fresh capture. Command selection controls sit apart from their panel.
  **Change:** allocate one large encounter area and one adjacent command/
  selected-unit area. Scale and space bodies for encounter population and
  species size, enlarge readable limbs/grafts, keep target information beside
  the selected enemy, and place confirm/back within the command area. Relocate
  pause to a quiet non-overlapping utility position. Consolidate repeated
  ridden/target identity into the relevant unit display; retain exact core,
  Vigor, strain and exposure warnings where needed. Treat pause as status,
  without an unnecessarily dominant full-width interruption.
  **Acceptance:** the player immediately sees whom they ride, whom they target,
  the selected part, and the next command; the fight fills the main area rather
  than decorating a dashboard. No HUD text shares bounds with controls.
  **Verify:** after UI-01, capture sparse and maximum supported party/enemy
  formations, Small/Huge bodies, called shots, forced hop and manual pause at
  normal/minimum sizes; verify visible target selection with touch via UI-03.

- [ ] **UI-03 — Require deliberate battle input and expose enemy switching.**
  **Screens/files:** all command menus, especially Target and forced Hop;
  `src/ui/battle/menu/input.rs` (`handle_menu_input`, `touch_menu_row`,
  `input_target`), `menu/draw.rs`, `assets/data/game_config.json`.
  **Observed (code-verified):** `touch_menu_row` tests pointer containment
  without any press/release check; `handle_menu_input` sets `confirm = true`
  whenever it returns a row. Merely resting the pointer can therefore issue
  actions. `input_target` switches foes only with Left/Right/Tab; visible
  UP/DOWN change the part, not the enemy. The root hint promises row selection
  followed by SELECT, while row handling currently confirms immediately.
  **Change:** use release-triggered selection; make row taps select and SELECT
  explicitly commit, matching the visible instruction. Consume activation
  once across transitions and keep disabled rows inert. Add visible previous/
  next enemy controls or selectable enemy portraits with a selected indicator.
  Update every submenu hint to name visible controls, including forced hops.
  **Acceptance:** pointer movement and idle frames never spend resources,
  attack, switch screens, or toggle orders. Every enemy and part can be chosen
  without keyboard input, and a single tap causes exactly one intended action.
  **Verify:** at normal/minimum sizes, test pointer hover without clicking,
  held/released taps across nested menus, two-enemy targeting, disabled rows,
  forced hop, BACK, Wait and Active modes. Add focused input regressions under
  `tests/` where practical, following the five-case feature target.

- [ ] **UI-04 — Keep all collected creatures, parts and history reachable.**
  **Screens/files:** bench roster/stores, shop sales, stake picker, Codex;
  `src/ui/outfit.rs` (`draw_roster`, `draw_item_panel`),
  `src/ui/settlement.rs` (`draw_shop`, `draw_stake_pick`),
  `src/ui/codex/tabs.rs` (`corelings`, `party`, `items`, `equipment`, `quests`,
  `journal`); battle menu height calculation in `menu/draw.rs` and `input.rs`.
  **Observed (code-verified):** bench storage/items, shop sales, stake choices,
  Codex corelings and journal stop iterating at a bottom boundary with no
  paging/scroll state. An ellipsis does not make later owned items reachable.
  Battle panel height instead grows with its row count, without a viewport cap.
  **Change:** introduce bounded toolkit-backed scrolling or visible pagination
  with touch controls, stable selection, and separate fixed action/footer areas.
  Apply the same collection pattern to the listed views; inspect the remaining
  Codex loops for overflow rather than assuming every list has the same fault.
  Keep the selected item, its price/prerequisite and its action together.
  **Acceptance:** every eligible stored creature, part, stake and journal entry
  remains reachable; adding items never hides recovery/back/confirm controls.
  **Verify:** after UI-01, seed more than two screens of storage, inventory,
  eligible stakes and journal entries, plus the longest legal command list.
  At normal/minimum sizes use touch to reach and act on the final entry, move
  back to the first, and preserve selection through a purchase/equip/removal.

- [ ] **UI-05 — Recompose the bench around the selected creature and graft.**
  **Screens/files:** bare/equipped bench, selected slot and repair;
  `src/ui/outfit.rs` (`draw_creature_panel`, `draw_summary`, `draw_portrait`,
  `draw_mounts`, `draw_boosts`, `draw_rider_progress`, `draw_item_panel`).
  **Observed:** `ui_outfit.png` gives three full-height bordered columns equal
  weight while the creature is confined to a 158-pixel inset. All six rider
  upgrade explanations remain below the loadout regardless of relevance;
  permanent grafting prose and nested frames compete with the current choice.
  Source immediately unequips an occupied mount on tap and lists unassigned
  parts without a compatibility preview; failures are reported after trying.
  **Change:** enlarge the creature/mount comparison as the dominant area;
  collapse roster selection and reveal the part chooser when a slot is selected.
  Keep power draw, strain implications, relevant Boost/synergy, compatibility,
  repair price and projected changes beside the equip/repair action. Make
  occupied mounts inspectable with an explicit Remove/Replace action. Move
  the full rider progression list to Codex and remove redundant frames/headings.
  **Acceptance:** the player understands the selected mount, the effect/cost
  of a candidate and why it is unavailable before acting; inspecting does not
  silently remove equipment. No unrelated upgrade catalogue fills the bench.
  **Verify:** after UI-01/UI-04, test bare and fully grafted Small/Huge chassis,
  limbs with multiple mounts, incompatible/broken gear and long names at
  normal/minimum sizes. Touch-select, inspect, replace, remove and repair.

- [ ] **UI-06 — Frame traversal around the rider and nearby decisions.**
  **Screens/files:** town, factory, map edges and dialogue;
  `src/ui/overworld.rs` (`draw`, `draw_hud`, `draw_touch_controls`,
  `draw_dialogue`, `TILE` and camera calculations).
  **Observed:** town/factory screenshots show small rider/NPC figures and
  unused dark strips where maps are shorter than the 32×18-tile viewport.
  Source clamps camera origin to zero for small maps at fixed TILE=40 and
  accounts for the full canvas rather than the area obscured by HUD/controls.
  **Change:** choose a useful default tile scale and center small maps in the
  available play area; fit/clamp larger maps while reserving control safe areas.
  Give the rider a readable focal treatment and show a nearby interaction name
  beside INTERACT when applicable. Keep location/objective compact and menu/
  Codex separate from movement/actions. Reserve dialogue space for CONTINUE
  instead of drawing it within the text's possible wrap area.
  **Acceptance:** the rider, doors and nearby threats remain easy to locate;
  maps feel intentionally framed, not pinned to the upper-left of spare space.
  Dialogue text and the next action remain unobscured.
  **Verify:** after UI-01, traverse all map edges, short maps, factory entrances
  and transitions at normal/minimum sizes. Hold movement, release, interact,
  advance long dialogue and resume movement using touch alone; verify camera
  and pointer behavior after resizing.

- [ ] **UI-07 — Separate run utilities and remove demonstration menu content.**
  **Screens/files:** title/menu and Codex; `src/ui.rs` (`draw_main_menu`),
  `src/ui/codex.rs` (`CodexTab::ALL`, `draw_tab_bar`),
  `src/ui/codex/tabs.rs` (`system`), `src/game/actions.rs`.
  **Observed:** menu image/source show Dev Battle as an ordinary always-enabled
  player option, six equally styled buttons and a large mostly empty party
  panel. The “species catalogued” number is the entire data catalogue, not the
  player's collection. Codex System shares an equal-weight tab strip with
  Party/Items/Equipment gameplay decisions, despite its save/load/exit purpose.
  **Change:** gate Dev Battle behind development/capture access. Emphasize the
  appropriate start/resume action, reduce the party preview to meaningful run
  context, and remove catalogue implementation counts. Move System out of the
  gameplay tab strip into a visually separate, quiet utility route. Preserve
  obvious save/load/settings/exit access and the unsaved-progress warning.
  **Acceptance:** starting/resuming is the obvious menu purpose; no development
  shortcut is presented as progression. Gameplay decisions and run management
  never share a visual action group; utilities remain discoverable.
  **Verify:** after UI-01, inspect no-save and existing-run states; at normal/
  minimum sizes tap through start/resume, Codex gameplay, save/load/settings,
  cancel/back and return to play. Check browser exit behavior and wording.

- [ ] **UI-08 — Put costs and disabled reasons at the battle decision.**
  **Screens/files:** weapon, utility, Reinforce/Regrow and item commands;
  `src/ui/battle/menu.rs` (`root_commands`, `weapon_ready`),
  `src/ui/battle/menu/draw.rs` (`menu_rows`, `weapon_row`), combat command
  validation and loaded balance data.
  **Observed (code-verified):** root rows are all rendered enabled; weapon rows
  display damage/cooldown but not Vigor cost or the reason readiness fails.
  Potion rows can be dimmed without explaining the cooldown. Players cannot
  reliably distinguish resource shortage from waiting or other constraints.
  **Change:** derive availability and specific reasons from the same rules the
  command uses; display cost beside the action and relevant remaining resource/
  cooldown on selection. Keep inaccessible actions understandable without
  exposing all advanced systems before they are usable.
  **Acceptance:** the player can explain what an action costs and why it cannot
  execute before confirming; unavailable actions do not fail silently.
  **Verify:** with UI-02/UI-03, test insufficient Vigor, weapon/utility/potion
  cooldowns, no regrow target and unavailable mounts, then each becoming ready.
  Read and select these rows by touch at normal/minimum sizes.

- [ ] **UI-09 — Replace permanent instruction/event wallpaper with contextual help.**
  **Screens/files:** exploration, battle and bench; `src/ui/overworld.rs`
  (`draw_hud`), `src/ui/battle/hud.rs` (`draw_hud`, `draw_log`),
  `src/ui/battle.rs` (event log/floats), `src/ui/outfit.rs` (`draw_mounts`),
  `assets/data/game_config.json`, Codex help/progression presentation.
  **Observed:** screenshots and source retain control prose in ordinary play;
  battle permanently draws the latest log lines including “The shells close
  in.” while temporary combat floats already exist. Bench and Codex both
  enumerate all rider upgrades. Historical damage feedback also stacks above
  the small creature; current readability requires a fresh dense capture.
  **Change:** teach the exact visible controls at first use, dismiss completed
  prompts and add a visible reopen-help route. Replace the always-on log with
  brief event feedback plus a retrievable history; keep current health,
  exposure and other actionable state persistent at the affected unit. Show
  earned/relevant upgrades by default and disclose the full progression on
  request. Consolidate overlapping combat floats if fresh captures confirm
  the historical stacking problem.
  **Acceptance:** normal play shows what is true now; recent changes expire
  without losing access to important results. New touch players can learn and
  reopen instructions without a keyboard; returning players are not retaught.
  **Verify:** after the relevant composition tasks, compare first-use and
  returning play, quiet and rapid-event battles, paused events and post-result
  history at normal/minimum sizes. Tap help open/close and verify understanding
  of a critical event after its transient feedback disappears.

### Further inspection — do not treat as completed visual verification

- [ ] **UI-10 — Verify collection/world-summary routes and touch inspection.**
  **Screens/files:** Bestiary, ledger and Codex navigation;
  `src/ui/bestiary.rs` (`draw`, `draw_detail`), `src/ui/ledger.rs`,
  `src/game.rs` (`Mode`, `draw`), `src/game/actions.rs`, `src/game/capture.rs`.
  **Known evidence / uncertainty:** Bestiary detail is hover-derived with no
  retained selection; its screenshot tells players to hover. Capture seeding
  opens it, but the inspected regular menu/Codex actions do not expose that
  route. The ledger is entered after all verdicts, and overlay closure returns
  to Menu. Whether these are intended capture-only/ending views or missing
  player routes needs an explicit product decision, not a screenshot assumption.
  **Change after inspection:** trace normal-play access; if player-facing,
  expose a quiet collection/world-state route, make bestiary tap selection
  persist with visible dismissal, and return to the originating screen.
  Reuse existing views rather than adding duplicate permanent dashboards.
  Keep unknown species concealed and preserve all verdict/relapse/watch facts.
  **Acceptance:** intended collection and world-state information is accessible
  and inspectable by touch; back navigation has a predictable destination.
  If a view is intentionally capture-only, document that limitation instead
  of claiming it as a playable feature.
  **Verify:** at normal/minimum sizes, start from actual traversal, open every
  intended route, inspect known/unknown species, lift the finger, close, and
  return. Check partial verdicts, watched/reseeded/relapsed regions and ending.

- [ ] **UI-11 — Complete fresh visual and interaction verification before UI sign-off.**
  **Screens/files:** capture harness, `src/game/capture.rs`,
  `scripts/capture_ui.ps1`, `docs/verification/`, README verification notes.
  **Observed gap:** existing captures demonstrably differ from present source;
  none of this audit's images proves current browser touch or small-size
  behavior. Settlement supply/stake, long dialogue, battle outcomes and dense
  late-game data still need current visual inspection.
  **Change:** refresh equivalent screenshots in place after implementation;
  add only distinct supported dense/failure states directly under
  `docs/verification/`. Run normal native and embedded-browser touch paths.
  Inspect outcome drawing order (CONTINUE is drawn before the dimming/result
  overlay), long reward lists, multi-mount bench rows, long quest labels and
  verdict consequence text. Record actual defects and fix them in the owning
  task; do not presume clipping from fixed coordinates alone.
  **Acceptance:** evidence records scene, build, canvas size, input path and
  outcome for UI_STYLE §9, with remaining limitations stated honestly. Confirm
  no more than 2–3 strong attention regions in normal play; retain equal verdict
  choices, stakes/protected-loadout warnings, prices and recovery controls.
  **Verify:** use UI-01's declared normal/minimum sizes and narrow embedded host;
  cover fresh game → dialogue → facility → battle → outcome → return, forced
  hop/failure, save/load recovery, dense collection and late-game verdicts.
  Run `./publish.ps1` without parameters after meaningful implementation and
  report its result/blocker. This TODO-only audit does not itself require a
  game publish or claim any runtime validation.
