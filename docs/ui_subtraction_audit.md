# UI subtraction audit — 2026-09-23

Scope: all implemented major screens, their conditional menus, inspectors,
dialogue, outcomes, and empty states. No UI implementation or restyling in this
pass. Repeated rows and their shared containers are classified together below.
The actionable backlog is in [TODO.md](../TODO.md).

## Evidence and limits

Reviewed rendering and visibility conditions in `src/ui.rs`, the screen modules
under `src/ui/`, battle command rendering, Codex tabs, and the game notification
path. Read `UI_STYLE.md`, README screen briefs, and applicable code standards.
Current source is authoritative for conditional UI.

Inspected existing `docs/verification/` images: `ui_menu`, `ui_overworld`,
`ui_battle_aim`, `ui_outfit_selected`, `ui_settlement`, `ui_settlement_shop`,
`ui_settlement_stake`, `ui_codex`, `ui_codex_items`, `ui_codex_equipment`,
`ui_bestiary`, and `ui_ledger`; also the 960×540 outfit, battle aim, Codex, and
verdict images. Names refer to `.png` files. Normal examples are 1280×720.
Hub, growth, other command/tab states, help, and outcomes were reviewed in
source where no corresponding image was inspected.

These are historical references, not fresh captures or validation of the current
checkout. Some lack current controls: the minimum bench image lacks HELP and
older Codex tab images lack current navigation. The earlier UI commit records
capture generation from an isolated copy, which current project rules do not
accept as checkout validation. No fresh capture, live touch trace, build, test,
or publish was performed for this documentation-only pass. UI-09 and UI-11 remain
open. No current layout or touch sign-off is claimed.

## Element classification

“Contextual” includes elements already correctly conditional; it does not
automatically imply unfinished work. “Deferred” identifies the appropriate
other view or phase. Useful controls and semantic grouping survive subtraction.

| Screen / current decision | Visible elements | Classification | Reason / disposition |
| --- | --- | --- | --- |
| Title / start or resume | Wordmark, tagline, Continue/New Game/Load/Settings/Exit and button grouping | Required now | Identity and navigation. Continue and Load represent different current-session/reload intents; do not merge by appearance. |
| Title | Traveling Party panel/title, member element dots, size/archetype, Power/Speed/bond, slots/parts counts | Deferred | Party planning belongs in Codex/bench, not the start decision (SUB-01). |
| Title | Scrip and battles in both header strip and party footer | Redundant | Remove menu copies with SUB-01; inspect run totals in Codex. |
| Title | Disabled Continue/Load with no save | Required now | Clarify save availability and retain discoverable recovery navigation. |
| Title | Dev Battle | Deferred | Already debug-only; no release-cleanup task needed. |
| Settings / choose pace | Heading, current pace button, effect explanation, option row, Back | Required now | This is the appropriate phase for understanding this behavioral choice. |
| Exploration / choose route or interaction | World, rider/facing, door/NPC labels, map/region line and readability backplates | Required now | Identify position, destinations, and interactables. |
| Exploration | Movement arrows, INTERACT, MENU, CODEX, HELP | Required now | Preserve visible touch actions and navigation. |
| Exploration | Nearby interaction suffix; accepted quest/turn-in tracker | Contextual | Already relevant to proximity or an accepted objective; retain. |
| Exploration | Permanent “Touch HELP…” footer and strip | Redundant | Visible HELP plus first-use teaching provides the route; dismiss footer (SUB-02). |
| Dialogue | Speaker, current line, box, CONTINUE and compact shortcut hint | Required now | Story content is the current interaction, not permanent world wallpaper. |
| Help overlays | Title, control/action explanations, modal surface, close instruction | Contextual | Already opened on demand; retain as the home for recurring instructions. |
| Battle / command and survive | Creature names/art, core/vigor/strain bars, rider marker, exact ridden values, target chevron | Required now | Spatial identification and exact command resources serve different needs; retain both. |
| Battle | Core exposure, damage/regrowth, shield/berserk state, exposed-rider warning | Contextual | Triggered by actionable risk; preserve even if history is collapsed. |
| Battle | Encounter type, Wait/Active pace, PAUSE/RESUME, manual-pause banner | Required now | Rules and time-control state affect whether the player can safely decide. |
| Battle | Total elapsed seconds | Unnecessary | Not an encounter deadline; keep actual weapon/item cooldowns (SUB-04). |
| Battle | Target-name/state header plus target-menu “Strike …” heading | Redundant | Combine adjacent identities while aiming, preserving state and field association (SUB-05). |
| Battle commands | Root actions; weapon damage/cost/cooldown/reason; utility readiness; item quantities; hop health; stance values | Required now | These are the choices and constraints of the current command phase. |
| Battle commands | Target parts/graft health, highlight, UP/DOWN/BACK/SELECT, PREV/NEXT, more indicators, panel boundaries | Required now | Preserve selection, deliberate commitment, bounded navigation, and enemy switching. |
| Battle commands | Recurring row/SELECT/BACK instructional prose | Contextual | Teach on first use and retain in HELP; forced-hop recovery stays at the urgent decision (SUB-03). |
| Battle | Floating hits/heals/severs and other event feedback | Contextual | Already transient; retain. |
| Battle | RECENT heading and always-visible recent events | Contextual | Make history expandable through a visible touch route; retain missed-event evidence and urgent current state (SUB-06). |
| Battle result | Outcome title, cores/salvage/scrip, recovery explanation, CONTINUE/hint, modal backdrop | Required now | Result feedback is the current phase; retain. |
| Bench / fit parts or manage party | Screen identity, Back/HELP, scrip, roster capacity, creature names/slot costs, Store/Take, selection | Required now | Costs, capacity, and party transfers constrain this phase. |
| Bench | Roster size/mount/bond summaries, storage grouping/empty message | Required now | Support comparison and explain storage; there is no separate empty storage panel to remove. |
| Bench | Selected identity, element/size/temperament/archetype, Power/Speed, draw bar and overdraw warning | Required now | Suitability, rejection risk, and capacity belong beside the selected body. |
| Bench | Live portrait, usable mount rows, selected slot/current part, REMOVE, replacement rows, repair costs | Required now | Loadout and deliberate actions are the focus; retain roster/body/stores grouping. |
| Bench | Item weight/type, draw/minimum power, element, matching synergy flag, damaged state | Required now | Explain fit and benefit. Synergy expresses a relationship, not just a repeated element. |
| Bench | Current Boost heading/effects or baseline Boost explanation | Required now | Equipping changes the ridden benefit, so it is relevant outcome information. |
| Bench | Repeated slot instruction and generic element-synergy explanation | Contextual | Move to HELP/first use; preserve selected-slot feedback and matching-item flags (SUB-08). |
| Bench | “Rider marks live…” and “Keep this bench on the body…” footer | Unnecessary | Editorial/navigation reminders do not help the equip decision (SUB-07). |
| Bench | No-mount limb rows | Deferred | Full anatomy can be optional detail; these rows offer no equip action (SUB-09). |
| Bench | Identical limb/region names and portrait graft-count caption | Redundant | Omit repeated anatomy labels; mount assignments already state fitted parts (SUB-09/10). |
| Settlement hub / choose facility | Town identity, Leave, facility actions, short service descriptions, clickable grouping | Required now | Explain destinations and their purpose. |
| Settlement hub | Town flavour paragraph | Contextual | Show on inspection/first arrival, not every facility choice (SUB-12). |
| Shared settlement header | Ring rank outside ring; scrip outside spending views | Deferred | Keep rank in ring, scrip in shop, and totals in Codex; item ante is not a scrip purchase (SUB-11). |
| Shop / buy, sell, fund watch | Wares/sale rows, buy/sell headings and grouping, item requirements, prices, balance, affordability | Required now | Purchase comparisons and transaction consequences. |
| Shop | Fund the Watch action, cost, purpose | Contextual | Already gated to untended reseeded regions; protective effect is useful information. |
| Shop | Full sell container with zero eligible rows | Unnecessary | Replace with compact empty-state feedback until selling is possible (SUB-13). |
| Ring / choose opponent | Identity, practice/STAKED, rank threshold/current rank, reward, stake/minimum ante, Challenge/Wager and disabled reasons | Required now | Eligibility and potential loss must be known before commitment. |
| Ring | Competitor biography paragraphs | Contextual | Move to inspection; retain concrete combat/risk information before commitment (SUB-12). |
| Ring | Heading suffix “crack the shell, take the stake, harm nothing” | Unnecessary | Slogan does not identify an additional choice (SUB-12). |
| Stake picker / choose item to risk | Opponent/ante requirement, equipment-protection warning, names/values, Stake it, Back/Leave, list grouping | Required now | Cost/loss and recovery information; Back and Leave reach different destinations. |
| Codex / inspect chosen topic | Title, tabs, active marker, Close, Bestiary, RUN & SAVE, shortcut hint, body/scrolling | Required now | Already a deferred inspection phase; Status is a useful navigation label, not a dead heading. |
| Codex Status | Rider, marks/earned state/effects, rank section, collection/run/world tallies | Required now | The deliberate progression/summary home; do not remove planning information because it is secondary in combat. |
| Codex Corelings | Selectable roster, party/storage labels, selected portrait/stats/origin/loadout or selection prompt | Contextual | Already selection-based inspection; retain. |
| Codex Party | Order/leader explanation, slot budget/cost, Up/Down/Store/Take, reserves and empty state | Required now | Party-editing decisions; boundary-disabled controls clarify ordering/capacity. |
| Codex Items | Names, counts, categories, concise effects, use-context introduction, repair action/eligibility and recovery empty states | Required now | Preserve understanding of supplies and repair use. |
| Codex Items | Full description prose on every row | Contextual | Put long/flavour descriptions behind selection; retain effects before use (SUB-14). |
| Codex Equipment at settlement | Open Grafting Bench | Required now | Keep direct access. |
| Codex Equipment at settlement | Availability sentence and service paragraph around button | Redundant | The labelled route conveys the destination (SUB-15). |
| Codex Equipment on road | Read-only loadouts, bench restriction and Items repair pointer | Required now | Field inspection and unavailable-action explanation; not equivalent to redundant town prose. |
| Codex Quests | Active/ready objectives, giver, completed section and empty states | Required now | Dedicated quest inspection is the right home for current and completed work. |
| Codex Journal | Current step, chronicle entries, step stamps and grouping | Required now | History is the requested content here; do not apply battle-history subtraction to a journal. |
| Codex RUN & SAVE | Save/Load/Exit and unsaved-exit warning | Required now | Utility actions and data-loss consequences belong here. |
| Codex RUN & SAVE | Steps/battles summary | Redundant | Status owns those tallies (SUB-16). |
| Bestiary / inspect collection | Collection total, grid, names/silhouettes, unknown labels, size/archetype/element, duplicate counts, tier pips, Back | Required now | Identify collected/missing species and collection differences. |
| Bestiary | Selected owned-species stats/description and before/after portraits; selected unknown message | Contextual | Selection is the appropriate home for these details. |
| Bestiary | First-owned preview when nothing/unknown is inspected | Unnecessary | Unrelated specimen gives the inspector no coherent subject; remove fallback (SUB-17). |
| Bestiary | Unselected tap-to-inspect/catch/free instruction | Contextual | Keep a short selection prompt; omit catch/free tutorial prose (SUB-17). |
| Verdict / choose regional fate | Factory identity, irreversible-consequence introduction, equal Purge/Reseed/Bind choices, descriptions and click surfaces | Required now | Narrative communicates consequences; retain rather than cutting for visual cleanliness. |
| Bound factory / choose core to grow | Factory/bound identity, brief title flavour, shared cost/balance, species comparisons, Grow affordability, Step away, grouped list | Required now | Supports a purchase; brief title flavour is not a material competing panel. |
| Ending ledger / understand consequences | Region names, choice/mood, watched/relapsed distinctions, judged count, reflection, Back | Required now | Evaluation and narrative payoff are the phase. |
| Ending ledger | Separate verdict and “the region is…” statements | Redundant | Merge without losing original choice versus current-state distinctions (SUB-18). |
| Global | Save/load/transaction/error notifications | Contextual | Triggered feedback and recovery must remain understandable. |
| Unsupported viewport | Game identity, enlarge-window instruction, minimum dimensions | Required now | Recovery information; never subtract to make an unsupported viewport look clean. |

## Findings and boundaries

The largest sources are recurring tutorial/editorial prose, the title menu's
party dashboard, bench anatomy rows with no action, biographies across ring
rows, permanent battle history, and counters on unrelated settlement views.

Remove entirely: battle elapsed timer, bench editorial footer and duplicate
portrait count, ring slogan, redundant settlement Equipment prose, repeated
RUN & SAVE totals, and unrelated Bestiary fallback preview. Merge adjacent
target identity and ledger outcomes. Relocate useful party details, instructions,
anatomy, biographies, item prose, and history to a relevant existing view or
visible tap/click disclosure.

Retain costs, compatibility, cooldowns, urgent warnings, navigation, touch
controls, selected-object information, meaningful empty/recovery states, and
verdict consequences. Bars and text can provide complementary spatial and
precise feedback. Keep meaningful borders: action rows, modal separation, and
roster/body/store grouping have real purposes.

SUB-01 through SUB-18 are concrete subtraction tasks, not a screen redesign.
Existing live-input checks remain open. Later implementation must validate the
actual checkout at normal/minimum sizes, including dense selections and touch
disclosure, and run required publishing after meaningful game changes.
