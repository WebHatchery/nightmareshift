# UI subtraction audit — 2026-09-23

Audit only: no UI, gameplay, styling or layout implementation changed.
Reviewed checkout `6249c2b` using `UI_STYLE.md`, the screen renderers, shared
components, dossier construction, phase dispatch and relevant engine conditions.
The actionable subtraction backlog is [TODO.md](../TODO.md), S01–S22.

## Evidence and limits

The shared hidden-window capture wrapper built this actual workspace checkout
successfully and captured 19 scenes at a requested 1920×1080. The PNG framebuffer
is 1920×1061 (window decorations reduce the requested height). Every image below
was opened and reviewed; both capture processes exited and no nightmare_shift
process remained. These are seeded capture states, not a played campaign; their
counters and passengers can differ between scenes and are not balance evidence.

Fresh images replace their existing stable paths in `docs/verification/`:

- Preparation and play: [briefing](verification/ui_briefing.png),
  [waiting](verification/ui_gameplay.png), [offer](verification/ui_ride_request.png),
  [routes](verification/ui_driving.png), [guideline](verification/ui_guideline.png),
  [event](verification/ui_event.png), [trade](verification/ui_trade.png),
  [completed trade/drop-off](verification/ui_trade_done.png).
- Overlays: [rules](verification/ui_rules_panel.png),
  [inventory](verification/ui_inventory.png), [pause](verification/ui_paused.png).
- Navigation and progression: [menu](verification/ui_mainmenu.png),
  [skills](verification/ui_skill_tree.png), [almanac](verification/ui_almanac.png),
  [records](verification/ui_leaderboard.png), [help](verification/ui_help_options.png).
- Outcomes: [failure](verification/ui_game_over.png),
  [night complete](verification/ui_night_complete.png),
  [run complete](verification/ui_run_complete.png).

Compact branches (width below 980 or height below 560), loading, credits,
seed entry, conditional empty/locked/urgent states and fields absent in the
seeded captures were reviewed in source. No fresh minimum-size capture, browser
or touch interaction was performed. The prior 900×720 evidence is historical;
README still lacks a confirmed minimum-size contract. This is not visual or
interaction acceptance of an implemented cleanup. No tests, Clippy, formatting
or publishing were needed for documentation and evidence only; capture did
perform a native build. Publishing remains required after game changes.

## Classification inventory

Each row groups elements only when they have the same disposition. **Required
now** means keep visible in the named phase; **Contextual** means show when the
stated condition/selection applies; **Deferred** means move to the named view;
**Redundant** means merge into the identified home; **Unnecessary** means remove.
An element being contextual already is a strength, not an automatic new task.

### Shared gameplay frame — assess resources and recover/navigation

Source: `src/ui/components.rs`, `src/game/render.rs`, `src/screens/game_screens/scene.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Fuel, earnings and shift time, their readable labels/icons and critical coloring | Required now | Survival budgets, fare/refuel decisions and consequence feedback; HUD is their single persistent home. Shift time differs from the guideline deadline. |
| Current weather and held ward count | Required now | Weather affects route costs and exceptions; wards affect survival. Keep wards conditional on charges, as implemented. |
| Completed rides counter | Deferred | Cumulative result belongs in shift results, not every decision (S03). |
| Rules and Inventory buttons | Required now | Access to instructions, cab actions and survival items; do not hide navigation with secondary data. |
| Empty bottom scene rectangle, outline and top rule | Unnecessary | `draw_bottom_taxi_scene` contains no content or controls (S01). |
| Cockpit/world background, passenger portraits | Required now | Encounter/environment orientation; do not erase game identity merely to simplify a screenshot. |
| Modal scrim and one readable decision surface; control/selection boundaries | Required now | Separate active decisions and make targets identifiable. No blanket removal of all containers. |
| Audio captions, ward/violation reactions, danger/tension/weather effects | Contextual | Already triggered by events/state; preserve accessibility and warning feedback. Effects must not obscure decisions. |
| Capture component galleries | Deferred | Already capture-only, not player HUD clutter. No removal task. |

### Briefing — learn tonight's constraints before starting

Source: `src/screens/menu_screens/briefing.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Briefing title, night number, active rule titles/descriptions, rule list numbering | Required now | Establish phase and rules; the player is preparing to act. |
| Starting fuel, minimum earnings, difficulty, visibility/activity/hour readings when rendered | Required now | Set expectations and inform preparation; visibility also triggers rules. Do not mistake these for duplicate shift-time values. |
| Night modifier, season effects, weather description, active hazard descriptions/tolls, advisory notice | Required now | Conditions alter available actions, risk or quota. Counts alone are not a substitute for their actual rules. |
| Weather name repeated in weather prose | Redundant | Keep the weather heading and only additional description (S04). |
| Readings heading and nested stat/rule decorative outlines | Unnecessary | Labels and list spacing identify the content; retain grouping/readability (S04). |
| Brief nightly premise and taxi/world artwork | Contextual | Preparation is a suitable moment for tonight's framing; not permanent in-play instructions. Retain. |
| No-hazards message | Contextual | Confirms an empty forecast instead of implying missing data. Retain. |
| Seed number when seeded, Begin Shift, Back | Required now | Confirm chosen run and provide deliberate entry/recovery. |

### Waiting — find a fare, refuel, or cash out

Source: `src/screens/game_screens/waiting.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Waiting state and Find Passenger action; eligible Cash Out | Required now | Current decision. Keep cash-out conditional on eligibility. |
| Full/partial refuel, price and affordability; last-fare station warning | Contextual | Required when fuel can be bought or the station restriction matters. Already hidden at full capacity; do not hide unaffordable recovery options without a reason. |
| Fuel percentage in prose; Fuel/Earnings/Time/Rides/Weather tiles; compact resource sentence | Redundant | Fuel is shown three times on the wide screen. Keep HUD values; urgent low-fuel warning can remain beside refuel (S02). |
| Inventory shortcut/count sentence | Redundant | Inventory button is the discoverable route; count belongs inside inventory (S02). |
| Dispatch label/icon above waiting title; Refuel Options heading above priced buttons | Unnecessary | Repeat obvious purpose (S02). |

### Ride offer — decide whether this passenger is worth accepting

Source: `src/screens/game_screens/ride_request.rs`, `dossier.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Ride Request phase label, name/portrait, pickup/destination, fare range, Accept/Decline and bindings | Required now | Identify what is being accepted and its reward. |
| Location atmosphere/risk cue | Required now | Can be the only pre-acceptance location danger signal; preserve it rather than dismissing all flavour. |
| Current standing, known need/thresholds, usable traits, personal rule, relief availability, candour and relevant tells | Required now | These determine whether the driver can handle the passenger. Earned knowledge must not be clipped away. |
| Rarity, appearance-only biography, historic kindness/dealing counts, carried-item catalogue, associates | Contextual | Full passenger inspector before acceptance; secondary background should not crowd out the actionable dossier (S05). |
| Almanac level/source and supplementary dossier explanations | Contextual | Identify available knowledge in the inspector; keep the complete earned dossier accessible (S05). |
| Passenger quote | Contextual | Keep an active clue; otherwise include in passenger details. Do not remove unseen information on the assumption it is cosmetic. |

### Pickup and destination route selection — compare the four roads

Source: `src/screens/game_screens/driving.rs`, `PassengerCard` in `src/ui/components.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Pickup/destination phase, current target, passenger name/portrait, stability percentage and named stage | Required now | Explain where the cab is going and the passenger's immediate condition. |
| Four route names/keys, numeric time/fuel quotes, risk tier, learned preference and hazard names | Required now | Comparison and consequence information; preserve unknown risk as unknown. |
| Blocked road name/reason, fuel/time shortage, shortcut weather/night warnings | Required now | Explain unavailable actions and urgent risks; disabled roads are not gratuitous inactive controls. |
| Duplicate passenger identity/route in card and ride header; compact fuel sentence | Redundant | One identity/current-target home; HUD fuel (S06). |
| Passenger card's authored base fare | Unnecessary | Not the computed offer quote or paid fare; it creates competing price information (S06). |
| Passenger rarity/biography and target location description | Contextual | Passenger/location inspection, preserving any unique actionable warning (S06). |
| Preference reasons, generic route-description prose and full risk-tag explanations | Contextual | Tap/click details; keep short effect/risk cues for comparison (S07). |
| Repeated Preference unknown, ??? rows and Known floor prefixes | Redundant | One knowledge notice and one floor qualifier, without erasing route-specific uncertainty or costs (S07). |
| Ride elapsed seconds and dialogue age counters | Unnecessary | Not decision deadlines; current budgets already have a home (S08). |
| Current dialogue in header and passenger card | Contextual | One current clue or brief new-event message; previous meaningful speech accessible through inspection (S08). These two sources can differ, so preserve distinct clues. |
| Clickable route outlines and learned preference/warning color | Required now | Communicate interaction and meaningful differences. Restyling normal-route emphasis is outside this pass. |

### Guideline — follow or break before the deadline

Source: `src/screens/game_screens/guidelines.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Phase title, current rule title/full instruction, countdown, Follow/Break and bindings | Required now | Immediate timed decision; never replace full instructions with ellipses as a cleanup. |
| Current passenger speech, earned exception verdict, relevant tells | Required now | Evidence for the choice; keep until resolved. |
| Tell intensity, sense/channel, noticed/uncertain wording; no-tells feedback | Required now | Distinguish evidence quality and absence; not duplicate decorative badges. |
| Extra Guideline label above rule title | Redundant | Rule title in the guideline screen already identifies it (S09). |
| Difficulty phrase and tell-age seconds | Contextual | Inspect if wanted; neither is the countdown nor the decision evidence (S09). |
| Last decision history with passenger/guideline IDs | Deferred | Previous decision details using names; remove raw IDs and permanent age counter from player UI (S09). |

### Mid-ride event — respond to this event

Source: `src/screens/game_screens/interaction.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Event title/description, passenger identity/portrait, relevant last speech | Required now | Establish event and clue context. |
| All choice descriptions/numbers, risk hints and ability explanation | Required now | Describe consequences and why special choices exist; the fourth choice is not clutter. |
| Mid-Ride Event eyebrow | Unnecessary | The named event and choices already explain the interaction (S10). |
| Pickup-to-destination line | Contextual | Ride inspection, unless this event depends on that location (S10). |
| Legacy fallback dialogue/Continue; empty-choice Continue | Contextual | Preserve recovery where rendered. |

### Drop-off and trade — understand payment, then choose an exchange

Source: `src/screens/game_screens/dropoff.rs`, `CompletionSummary` in `src/ui/components.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Ride Complete, passenger identity/portrait, actual fare and completion impact | Required now | Receipt of this ride; deltas are not duplicates of current HUD totals. |
| Nonzero prevention/intervention row, received items, unlock notice, actual trade result | Contextual | Event feedback at the phase where it happened; retain. |
| Last leg fuel/time line | Redundant | Completion impact is the consequence home; useful leg identity can move to ride details (S11). |
| Debug enum spelling and last-leg timestamp | Unnecessary | Do not help understand payment (S11). |
| First authored passenger quote reused as completion feedback | Unnecessary | Static opening speech is not this ride's outcome (S12). |
| Full unlocked backstory; up to three flavour consequence notes | Deferred | Almanac story via unlock notice; optional ride details for notes (S12). |
| Trade offer, offered item description, wanted items, item choices/wanted markers, Decline | Required now | Explain the exchange and its consequences. Wanted markers identify matching owned choices; do not remove as a cosmetic duplication. |
| Empty-tradeable-inventory message and exit | Contextual | Explain why trading is unavailable. |
| Completion text and Continue behind pending trade | Deferred | Hide until the trade resolves, then restore the receipt (S13). |

### Inventory, Rules and Pause — deliberately requested support

Source: `src/screens/game_screens/modals.rs`, `src/game/render.rs`.

| Elements | Classification | Reason / home |
| --- | --- | --- |
| Inventory title, item count/empty state, names/art, remaining uses, usable actions | Required now | Identify and select owned items; count also indicates a larger collection. |
| Curse penalty/removal path and mechanical item effects | Required now | Informed use and recovery; no hidden consequences. |
| Item source/rarity and non-mechanical description | Contextual | Selected-item inspector; descriptions carrying effects must remain available before use (S14). |
| Inventory row outlines | Unnecessary | Alternating row backgrounds already group items (S14). |
| Press I/R to close prose | Redundant | Replace only when a visible Close action with shortcut exists; never remove the sole dismissal instruction first (S14–S15). |
| Rules title, numbered rule names/instructions, active cab controls, Headlights state | Required now | This is the rules/control reference; player needs the actual instruction. Cab Controls heading distinguishes actions from the reading list. |
| Full explanatory rule reasons and large nested cards | Contextual | Compact entries with expandable complete reasons; do not cut off the rule list (S15). |
| Accept Tip outside drop-off; Stop Cab outside driving/interaction | Contextual | Hide in phases where code disables them; show when relevant (S15). Other risky but enabled cab actions remain decisions. |
| Paused, Resume, Help & Options, Abandon and forfeiture warning | Required now | Navigation and informed abandonment. |
| Pause Fuel/Time/Earned tiles | Redundant | Gameplay HUD owns budgets; forfeiture warning owns abandonment cost (S16). |
| Pause flavour sentence | Unnecessary | Paused already states the condition (S16). |

### Main menu, help, research, records and endings

Sources: `src/screens/menu_screens/`, `src/screens/meta_screens/`.

| Screen / elements | Classification | Reason / home |
| --- | --- | --- |
| Menu branding/subtitle, Start/Resume, Daily/Seeded with distinguishing text | Required now | Identify game and choose run. A mode chooser redesign is not necessary for subtraction. |
| Menu Skill Tree/Almanac with bank/lore, Records, Help & Options, Credits access | Required now | Deliberate preparation/navigation. Small balance cues help choose progression work. |
| Driver Record lifetime shifts/earnings/rides/violations, experience/difficulty/playtime, achievement counts | Deferred | Existing records view; unrelated to starting/resuming (S17). |
| Language/code/version footer on menu/loading | Deferred | Help & Options/Credits diagnostics (S17); retain actual failure messages. |
| Delete Save primary command | Deferred | Save management within Help & Options with confirmation and consequences (S18). |
| Save/load warnings, delete confirmation when armed | Contextual | Required recovery and loss information when triggered. |
| Seed entry title, value, explanation, input/erase/start/cancel controls | Required now | Already requested modal; retain discoverability. Compact keypad is useful. |
| Handbook steps and control instructions | Required now | On first use or explicitly opened help, teaching is the purpose. |
| Full handbook beside settings; settings beside first tutorial | Deferred | Separate disclosures of these existing views (S19), not deletion of teaching/settings. |
| Settings labels/values, autosave explanation, binding-conflict warning, backup controls and Back | Required now | Required while configuring/recovering; preserve accessibility. |
| Skills category tabs/count, selectable names, concise effect summaries, costs/ownership, scrolling | Required now | Compare upgrades; selection name/price echoes can legitimately identify the selected purchase. |
| Selected skill exact effect, genuine prerequisites/carrier requirements, Buy; bank/lore exchange and balances | Required now | Informed spending; keep numerical magnitude when description alone is vague. |
| Selected upgrade heading, category-selection instruction, No prerequisite, duplicate description/effect wording | Redundant | Remove headings/boilerplate; merge the effect into one accurate statement (S20). |
| Almanac roster identity/portrait/level, selected dossier identity, description/traits/tells/preferences/story | Required now | Research is this screen's purpose; identity repeated at selection is orientation, not gratuitous duplication. |
| Almanac lore, Study cost/availability, next revelation, unknown-passenger unlock instruction, Back/scroll | Required now | Informed research and access. |
| Passenger roster / Selected passenger dossier headings | Unnecessary | Content/selection already establish roles (S21). |
| Per-tier learned/bought provenance, roster ride counts, ride/tell acquisition totals | Contextual | Expandable history; current knowledge remains visible (S21). |
| Earned/bought learning explanation in header | Contextual | First-use/reopenable help (S21). |
| Leaderboard rank/score/run outcome/passengers/difficulty/violations/date, achievement names/status/requirements/progress/rewards, counts and Back | Required now | Records and achievement planning are the phase; keep informative textual statuses even with color. |
| Permanent ranking/achievement explanation sentence | Unnecessary | Repeats section meaning (S22). |
| Game-over reason, earnings/rides/score, bank/lore payout, epilogue and retry | Required now | Explain loss, retained rewards and recovery; epilogue belongs to this ending. |
| Night/run success title, nights remaining or last-fare notice, earnings/rides/bonus/score, bank/lore/run-bonus breakdown, epilogue and next/retry/menu actions | Required now | Results and next step. Payout is not the same as gross earnings; preserve both. No subtraction task here. |
| Loading state, actual data error; Credits attribution and Back | Required now | Phase-appropriate feedback and requested information. |

## Existing findings that subtraction must not conceal

The previous TODO was a lengthy 2026-09-20 UI_STYLE review (UI-01–UI-11).
Its relevant subtraction work is consolidated above rather than duplicated.
The following unfinished findings are retained here as implementation safeguards,
not declared fixed or expanded into speculative redesign tasks:

- UI-01/UI-09: README still needs the viewport/screen contract for implementation;
  compact 19–28px controls and fixed HUD slots require touch/readability review.
- UI-02/UI-06: the HUD lacks visible Pause; Rules/Inventory lack Close and stop at
  fixed-height limits without scrolling. Any disclosure implementation must
  provide visible open/close access and complete collections, not more ellipses.
- UI-03: compact briefing shows only the first rule, waiting lacks refuel,
  and route choices lack quotes, shortages, learned risk/preferences and stability.
  These are omissions to repair, not successful subtraction to preserve.
- UI-04: compact offer omits the dossier; guideline omits exception context and
  all but one tell; events cap choices at three; drop-off's Continue declines
  trade. Full-width dossiers/trades also have caps. Preserve every earned choice,
  warning and item when relocating secondary content.
- UI-07: expired dialogue needs retrievable meaning and clear outcome feedback;
  a temporary toast alone cannot replace an unresolved clue or consequence.
- UI-08: compact first-use help currently displays settings without the handbook;
  desktop seed entry lacks the compact digit keypad. Splitting help must retain
  explicit touch instructions and recovery at both sizes.
- UI-10/UI-11: resize, dense/urgent states, 125% text, localization, browser/touch
  picking and effect readability still need interactive verification. Fresh wide
  captures in this pass resolve only part of the old screenshot evidence gap.

No general typography, panel restyling, new dashboard, camera redesign or mode
chooser is proposed by this audit. Each TODO is tied to an existing visible
component; inspectors/disclosures are specified only to retain relocated value.
