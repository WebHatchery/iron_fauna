# IRON FAUNA

A darker, survival-framed 2D creature-collector RPG: catch gentle wild creatures,
graft living weapons onto them, and ride them into battle to hold back a world
whose derelict bio-factories still grow their own monsters. Region by region,
decide whether each factory is destroyed, revived, or claimed — and live with
the world your verdicts add up to.

Built with Rust + Macroquad on `macroquad-toolkit` (WebGL + native Windows).

## The pitch

The old world built **Gestaria** — bio-factories that grow creatures already
armed, born with the gun grown on. The war ended; the factories didn't stop.
You're an orphan rider with no family to lose, so the settlements send you out
to thin what the Gestaria keep birthing.

You don't kill the creatures. You **crack the war-body shell** and free the small,
frightened **core** inside — then you graft salvaged weapons onto your own mounts
and ride them into the next fight. Every core is a cute thing you chose to protect
or to spend. When you reach a factory's heart you pass a **verdict** on it —
**Purge** it dead-safe, **Reseed** it back to life, or **Bind** it and grow your
own — and the region reshapes around what you decided. Revive a place and leave
it untended and it can **relapse**: someone waters the old poison, and you go back
to face the keeper you made possible.

## What's in it

- **Connected overworld** (`game_design.md` §8) — grid movement across linked tile
  maps, tall-grass encounters, NPC dialogue, and doors into settlements and
  factory floors. Your home town **Fernhollow** has enterable buildings (bench,
  supply post, duelling ring), NPCs, and a quartermaster who hands out a bounty.
- **Semi-real-time combat** (`combat.md`) — a side-view battlefield with **Wait**
  (auto-pause at decisions) or **Active** pacing, a 6-slot party budget, rider
  possession with a per-loadout **Boost**, hopping between mounts, standing-order
  stances, and **called shots** that sever specific limbs or snipe grafts.
- **Chassis + graftware** (`creature.md`) — each species is a chassis (Power, Size,
  Speed, Element, limb layout); graftware mounts onto limb slots under a **Power
  Draw vs. Strain** budget, with element synergy. All combat numbers derive from
  balance curves in `assets/data/balance.json`.
- **Procedural creatures** — every creature is drawn from its chassis by
  `ui/creature_art.rs` (element → palette, archetype/size/temperament → silhouette,
  limbs → graft mounts), so the **before/after of grafting** is visible on the
  bench, in the bestiary (`chassis → grafted` preview), and on the battlefield.
- **Factories & verdicts** — raid a Gestarium's heart, then Purge / Reseed / Bind
  it; the world ledger tracks every judgment and its fallout (relapse, stewardship).
- **Settlements** — a grafting bench, a supply post (buy/sell/repair, fund the
  watch), and a **duelling ring** with practice bouts and staked wagers.
- **Quests** — data-driven bounties offered through NPC dialogue, tracked in the
  overworld HUD, turned in for scrip and parts.
- **Bestiary** — every species catalogued; caught ones shown in full, the rest as
  silhouettes to chase.

## Controls

**Overworld / settlements:** tap the visible `UP` / `LEFT` / `DOWN` / `RIGHT`
controls to travel, `INTERACT` to talk or enter a door, `MENU` to return, and
`CODEX` to open the run overview. `HELP` reopens the movement and interaction
guide. The keyboard shortcuts are `WASD` / arrows, `Space` / `Enter`, `Esc`, and
`Tab`.
Dialogue has a visible `CONTINUE` button and also accepts `Space` / `Enter`.

**Battle:** tap `COMMANDS` to open the order panel, tap a row or use `UP` /
`DOWN`, then tap `SELECT`; `BACK` returns to the previous panel. The target
panel shows every enemy part and supports tapping a part, `PREV`, or `NEXT` to
switch foes. Forced rider hops use the same visible order panel. Tap
`PAUSE` / `RESUME`, and tap `CONTINUE` after the outcome. Keyboard shortcuts are
`Enter` / `Space` to open or confirm, arrows to navigate, `Tab` or left/right
to switch targets, `Esc` / `Backspace` to go back, and `P` to pause.

## Screen composition and viewport contract

The game uses a 1280×720 logical canvas with letterboxed scaling. The declared
minimum supported canvas is 960×540; below that size the game pauses play and
shows an enlarge-window message so text and touch targets do not become
unusable. Embedded portrait hosts should provide a landscape canvas at or above
the minimum. Critical visible controls are at least 44 logical pixels high, and
the pointer mapper uses the same letterboxed viewport as rendering.

Each phase keeps one decision in front of the player:

| Screen | Current decision and focus | Primary action and supporting facts | Deferred information and input |
| --- | --- | --- | --- |
| Exploration | Find the next door, threat, or conversation around the rider | Move and `INTERACT`, with the quest/location line nearby | Codex and run utilities; visible arrows and `INTERACT`/`CONTINUE` work by touch |
| Battle | Strip the selected enemy and protect the ridden core | Choose a command, weapon, part, or hop in the right-hand order panel | Recent event history stays quiet at the lower left; `PREV`/`NEXT` exposes every enemy |
| Bench | Decide which selected creature and mount should carry a part | Select a slot, inspect cost/strain, then equip, `REMOVE`, replace, or repair | Live portrait and mount assignments show the loadout; rider progression lives in Codex |
| Settlement | Choose a useful facility or a safe wager | Open the bench, buy/sell, challenge, or fund the watch beside its cost and warning | About town and duelist Details open biographies with a Back control; rank, reward, ante, and loss consequences remain in the ring |
| Codex | Inspect the run, party, quests, equipment, or collection | Tap a gameplay tab or open `BESTIARY`; `RUN & SAVE` is a quiet utility route | Items retain counts, categories, and numeric effects in a scrollable list; Details opens full prose, while field repair remains visible below the list |
| Verdict | Choose what the factory becomes | `PURGE`, `RESEED`, and `BIND` have equal treatment with their consequences beside them | Ledger combines each verdict and regional consequence in one summary; back/return remains visible |
| Menu | Start or resume the run | `Continue`/`New Game` are the main choices, with load/settings/exit grouped below | Centered title and action column; party and run totals live in Codex. Development battle is debug/capture-only |

Normal and minimum-size reviews cover 1280×720 and 960×540 actual canvases;
640×360 and 390×844 are below the support contract and are checked for the
recoverable size message. Visual evidence is stored in `docs/verification/`.

## Run / test

```powershell
cargo run          # native debug
cargo test         # unit + simulation/balance tests
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt -- --check
.\publish.ps1      # full build + deploy (WebGL + Windows)
```

## Screenshot harness

The biography/item disclosure pass adds About town and duelist/item Details
views with Back and Escape dismissal. These views replace the underlying
interactive screen while open. Ring rank, rewards, stakes, and loss consequences
remain in the list. Items show numeric effects, bounded scrolling, and a fixed
field-repair action stating the one-kit cost.

Hub, ring, town/duelist details, Items, all seven supplies with a damaged graft,
item details, and an empty bag were reviewed at 1280×720 and 960×540. Matching
captures are stored directly in `docs/verification/`. Formatting, strict Clippy,
all 16 checks including the source-size gate, and Windows/WebGL Preview publishing
passed; capture processes exited. Sparse detail captures use `-MinBytes 20000`.
Chrome automation clicked New Game successfully on a 1200×675 published canvas,
but subsequent CODEX clicks and focused Tab input produced no visible transition.
Detail open/back, dense scrolling/repair, physical touch, and resize interactions
therefore remain unverified under UI-11; native captures only verify rendering.
Additional capture scenes: `settlement_town_details`, `settlement_details`,
`codex_items_dense`, `codex_item_details`, and `codex_items_empty`.

The target-summary pass combines Strike, enemy identity, and limb/core state
while aiming; other command screens keep the standalone target summary.
PREV/NEXT has its own row, and command row highlights share their vertical
origin with pointer hit areas. Aiming, commands, and items were captured and
reviewed at 1280×720 and 960×540. Formatting, strict Clippy, the 800-line source
check, and Windows/WebGL Preview publishing passed. Capture processes exited.
No gameplay tests were repeated for this layout-only batch. Live touch,
exposed-core targeting, and resize interaction remain part of UI-11.

The header-overlap follow-up gives the Codex hint its own space after the title
and moves bench scrip clear of HELP. Codex and selected-bench captures at both
supported sizes show separate text and controls, including `i64::MAX` scrip.
The capture hook accepts a `_960x540` scene suffix so minimum-size evidence can
be written directly to its stable filename. Pass `-WindowWidth 960 -WindowHeight 540`
to the shared wrapper to select that actual canvas size.
The `outfit_large_scrip` scene exercises the largest balance. Formatting,
strict Clippy and the source-size gate passed; gameplay tests were not repeated
for these text-position changes. Windows/WebGL Preview publishing passed and
both capture processes exited. Live touch and resize checks remain open.

The settlement subtraction batch shows scrip only in the Supply Post and rank
only in the ring; Codex Status retains run totals. Empty selling has a compact
message and stocked selling retains its list. Hub, ring, stocked/empty shop,
and stake-picker captures were reviewed at 1280×720 and 960×540 on this checkout.
Formatting, strict Clippy, all 16 checks, and Windows/WebGL Preview publishing
passed. Capture processes exited. The sparse minimum-size stake picker needed
the wrapper's `-MinBytes 20000` threshold and was visually inspected; it is not
a blank capture. Capture the stake picker before `settlement_shop_empty`, which
removes spare parts from the shared capture session. No live pointer or touch
input was injected; interaction verification remains in TODO.md.

The 2026-09-23 New Game fix enters Fernhollow immediately after creating the
starter session and clears pending encounters from the previous run. The
`overworld` capture now dispatches the actual New Game action. Its 1280×720
and 960×540 captures were reviewed, and clicking New Game in the published
browser Preview opened Fernhollow successfully. Physical touch input was not
tested. Formatting, strict Clippy, all 16 checks, and Windows/WebGL Preview
publishing passed; both capture processes exited.

Headless scene capture for visual verification (no interactive input required):

```powershell
.\scripts\capture_ui.ps1 -Scenes <scene1,scene2>
```

Scenes: `overworld`, `overworld_help`, `fernhollow_quest`, `battle`, `battle_menu`,
`battle_aim`, `battle_help`, `battle_items`, `battle_juice`, `outfit`,
`outfit_bare`, `outfit_selected`, `outfit_help`, `settlement`, `settlement_shop`,
`settlement_hub`, `settlement_shop_empty`, `settlement_stake`, `factory`, `verdict`, `bestiary`, `bestiary_owned`,
`bestiary_unknown`, `ledger`, `endgame`. Wired
through the `IRON_FAUNA_CAPTURE_*` env vars from
`macroquad_toolkit::capture`; captures land in `docs/verification/`.

The 2026-09-20 visual pass used the current debug source through the capture
harness at 1280×720 and 960×540, plus 640×360 and 390×844 warning captures.
Normal and minimum screens were inspected for composition, dense shop/stake
states, selected bench removal, battle targeting/items/root commands, help
overlays, Codex navigation, collection silhouettes, verdict choices, and the
ending ledger. Native/browser touch execution remains to be repeated on a live
surface; the current evidence proves rendered geometry and code-level release
handling, not a physical finger trace.

The 2026-09-23 subtraction pass verified the centered title menu and simplified
Codex Equipment / RUN & SAVE at 1280×720 and 960×540 using the actual checkout.
Captures replace the corresponding `ui_menu`, `ui_codex_equipment`, and
`ui_codex_system` evidence, with `_960x540` variants. Clippy, all 16 checks
(including the source-size gate), and Windows/WebGL Preview publishing passed.
These are rendered-state checks; live touch, save/load and resize interactions
remain outstanding. The Codex header overlap was fixed in the later follow-up.

The second subtraction chunk reviewed equipped, selected-slot, and bare bench
states; battle aiming; unselected, owned-selected, and unknown-selected bestiary
states; and the closing ledger at both supported sizes. Matching screenshots
and `_960x540` variants are in `docs/verification/`. The ledger sample includes
watched and relapsed regions; the bestiary retains its full 32-species grid.
The elapsed battle counter, bench guidance/caption, unrelated bestiary preview,
and duplicate regional mood statement are removed. Controls, power/strain,
REMOVE, unknown-species text, and the closing reflection remain visible.
Formatting, strict Clippy, all 16 checks, and Windows/WebGL Preview publishing
passed as a grouped validation.
Capture processes exited; no live pointer/touch input was injected. Existing
bench scrip/HELP and Codex header overlaps were fixed in the later follow-up.

## Design documents

The design canon lives in this directory and drives implementation:

- `game_design.md` — master GDD: high concept, pillars, creature anatomy, combat
  contexts, factories, verdict system, duelling, progression.
- `combat.md` — combat system: Wait/Active pause, 6-slot party budget, rider
  possession/Boost/hopping, standing orders, called shots.
- `creature.md` — chassis system: the four chassis stats, power-budget authoring,
  limb mounts, Power Draw vs. Strain, elements-as-synergy, visual identity.
- `creature_art_bible.md` — the visual language procedural creature art follows:
  kawaii core, gruesome graft, damage states, palettes.
- `TODO.md` — what the design canon still leaves unbuilt or untuned.

## Project layout

State-machine game loop in `main.rs` → `game.rs`; only one game state is active at
a time, and the UI is a pure view layer that returns intents for the loop to apply.

- `src/data.rs` + `src/data/` — JSON-backed definitions (species, graftware, world,
  settlements, factories, quests, balance) loaded from `assets/data/`.
- `src/model.rs` + `src/model/` — runtime domain model (creature instances, party,
  inventory, rider, world/verdict state, story flags, quests). Engine-agnostic.
- `src/combat.rs` + `src/combat/` — the semi-real-time battle engine and its tests.
- `src/ui.rs` + `src/ui/` — pure view layer (overworld, battle, settlement, bench,
  bestiary, verdict/ledger, procedural creature art); returns `UiAction` intents.
- `src/game.rs` + `src/game/` — top-level loop, state transitions, capture scenes.
- `assets/data/` — all balance/content JSON (regions authored under
  `assets/data/regions/`). **Edit data, not constants.**
