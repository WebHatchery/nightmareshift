# TODO — Nightmare Shift

## Previous completion history

The previous ledger ended with `<!-- No remaining AI tasks. -->` in commit
`c40a9d0` (todo cleanup). This audit adds new work against the updated shared
guidance; it does not reopen completed work without a current finding.

## UI_STYLE review — 2026-09-20

Audit only; implementation has not started. Apply `UI_STYLE.md` §§1–9,
`CODE_STANDARDS.md` §§7 and 12, and the project checklist when implementing.
Tasks are ordered by player impact and dependencies, with composition before
individual screen treatment. Finish and validate each cohesive change before
starting the next; share layout helpers rather than maintaining divergent
desktop and compact gameplay rules.

### Evidence and scope

- Read `AGENTS.md`, `UI_STYLE.md`, `CODE_STANDARDS.md`,
  `GAME_DEVELOPMENT_GUIDE.md`, and `README.md`. No project GDD or
  `PROJECT_AGENTS.md` was found. README describes the game but does not contain
  the required screen briefs or a viewport support declaration.
- Traced menu/tutorial/briefing → waiting → offer → pickup route →
  guideline/event → destination route → drop-off/trade → waiting and
  night/run outcomes, plus pause, rules, inventory, and meta-screen entry.
  Inspected screen dispatch, compact branches, shared widgets, background
  cropping, shake camera, input routing, and relevant action handlers.
- Visually inspected existing `docs/verification/ui_gameplay.png`,
  `ui_driving.png`, `ui_ride_request.png`, `ui_guideline.png`,
  `ui_rules_panel.png`, and `ui_mainmenu.png` (900×720), plus the
  `contact_900x720.jpg` and `contact_1920x1080.jpg` overview sheets.
  Contact sheets support composition review, not original-size text checks.
- These are **historical screenshots**, not fresh renders of this checkout.
  In particular, they show full layouts at 900×720, while current code selects
  compact branches below 980px width or 560px height. The August 5
  `review_matrix_report.md` pass cannot verify those current branches.
  Older captures also differ in copy and menu content.
- No game execution, new capture, browser interaction, touch test, or publish
  was performed in this documentation-only pass. Findings below explicitly
  distinguish current code evidence from historical visual evidence.
  `human_playtest_report.md` still records zero participant attempts; no human
  usability result is inferred from screenshots or deterministic runs.
- Preserve the existing strengths: route quotes use the engine, unavailable
  desktop routes explain shortages, passenger knowledge is gated, wards show
  only when held, and skill/almanac rosters already use toolkit scrolling.
  The capture-only component gallery is not evidence of demo UI in gameplay.

### Confirmed implementation tasks

- [ ] **UI-01 — Establish a phase-led composition and viewport contract.**
  **Screens/files:** README; `src/screens/game_screens.rs`, phase renderers,
  `src/ui/core.rs`, `src/ui/backgrounds.rs`, `src/game/render.rs`.
  **Problem/evidence:** README lacks the §1 briefs and supported sizes.
  Code reserves a bordered bottom scene strip across several phases while
  decision panels use independent fixed/minimum heights. Historical wide
  sheets show small decision text over a large passive backdrop; compact code
  instead places a 110px information panel and 25–26px actions at opposite
  edges. Neither establishes one consistent decision area across sizes.
  **Change:** Record the current decision, focus, primary action, required and
  deferred facts, layout, and touch feedback for each phase. Use the passenger
  encounter or route comparison as the dominant play area, a compact resource
  support area, and quiet utilities: at most 2–3 strong attention regions.
  Remove the empty bordered `draw_bottom_taxi_scene` allocation and recompose
  the freed space; enlarge useful encounter/choice content. Keep painted
  surroundings as atmosphere. This is a decision game: do not add an
  unrelated map or zoom control. Specify intentional background/portrait
  framing for normal and minimum sizes, using shared toolkit layout/input
  facilities where applicable.
  **Acceptance:** The next decision and available actions are identifiable at
  a glance; art is meaningfully framed without displacing essential choices;
  resizing reflows the same gameplay rather than removing it.
  **Verify:** Adopt 1920×1080 normal and 900×720 provisional minimum from prior
  evidence, then explicitly confirm or revise the support contract. Inspect
  1366×768, both sides of 980px, and the actual embedded browser canvas too.
  Check waiting, offer, four-route comparison, event, guideline, and drop-off.
  Tasks below depend on this brief, not on completing a whole-game rewrite.

- [ ] **UI-02 — Restore visible touch access to pause and modal dismissal.**
  **Screens/files:** Every in-shift phase; `StatusBar::draw` in
  `src/ui/components.rs`; `draw_rules_panel`/`draw_inventory_modal` in
  `src/screens/game_screens/modals.rs`; `Game::draw_frame`,
  `draw_pause_menu`, `src/game/input.rs`, and `src/game/actions.rs`.
  **Problem/evidence:** Current status bar has Rules and Inventory but no
  Pause control. Both panels have no Close action. Once a panel is open,
  `draw_frame` suppresses the underlying status-bar action; tapping its
  opener cannot close it through that path. Keyboard input can recover, but
  the visible touch path is incomplete. The historical rules capture says
  only “Press R to close.”
  **Change:** Add a quiet, clearly labelled Pause utility separated from
  gameplay decisions; place a persistent Close button inside each overlay.
  Route explicit intents to the existing state owner; enforce a clear single
  active panel policy. Keep Resume, Help & Options, and Abandon Night with its
  forfeiture warning accessible through pause. Keep cab gameplay controls
  separate from these navigation controls and explain disabled cab actions.
  **Acceptance:** A touch player can open and close Rules/Inventory, pause,
  inspect options, resume, or knowingly abandon from every relevant phase
  without a keyboard or an accidental action behind the overlay.
  **Verify:** At normal/minimum sizes, tap each path during a timed guideline
  and a route choice; verify intended timer behavior, modal input isolation,
  and no lost route/item action. Include Escape/keyboard regression checks.

- [ ] **UI-03 — Preserve preparation and route decisions in compact layouts.**
  **Screens/files:** `draw_narrow_briefing`, `draw_narrow_waiting`,
  `draw_narrow_driving` in their corresponding `src/screens/` files;
  `src/engine/route_service.rs`, `src/game/actions.rs`.
  **Problem/evidence:** Current compact briefing renders only `current_rules.first()`;
  compact waiting has no refuel controls; compact driving draws route names
  and closure-disabled buttons without quote costs, shortage reasons, risk,
  learned preferences, or passenger stability. These branches apply even to
  the previously documented 900×720 tier. Players lose preparation and cannot
  judge affordable routes or recover fuel through the same visible path.
  **Change:** Following UI-01, replace the reduced-content branches with a
  shared decision model and responsive presentation. Expose every active
  briefing rule and actionable hazard/modifier, retain quota, show full/partial
  refuel with actual discounted price and shortage explanation, and retain
  all four route quotes, closures, affordability, and earned knowledge.
  Use expanding details or deliberate scrolling for secondary explanations;
  never hide cost/time/fuel/urgent risk behind an optional inspector.
  **Acceptance:** Identical game state offers the same legal decisions and
  essential information at normal and minimum sizes; no blind route choice,
  inaccessible refuel, or silently omitted standing rule.
  **Verify:** Both breakpoint branches with low fuel, low time, insufficient
  money, two blocked roads, four rules, dense hazards, knowledge levels 0/2/3,
  quota reached, and the last-fare night. Tap refuel and each available route;
  compare quoted and applied costs. Preserve the final night's station rule.

- [ ] **UI-04 — Keep every encounter choice, clue, and trade reachable.**
  **Screens/files:** `ride_request.rs`, `guidelines.rs`, `interaction.rs`,
  `dropoff.rs` under `src/screens/game_screens/`;
  `src/engine/ride_service/events.rs`; `CompletionSummary::draw`.
  **Problem/evidence:** Compact offers omit the dossier; compact guidelines
  show only the first related tell and omit the desktop exception context.
  Compact events use `take(3)` although the event generator can append and
  shuffle a fourth ability choice. Compact drop-off displays a trade offer
  but only exposes Continue, which dispatches `DeclineTrade`. Desktop offer
  dossiers also stop when their fixed space runs out without an inspector.
  These are code-confirmed information/action losses, not freshly exercised
  runtime failures.
  **Change:** Reflow complete choices into a readable encounter area with
  adjacent costs/risks and available ability explanations. Reserve room for
  the timed action pair and relevant evidence; expose full learned dossier
  details through a labelled touch inspector. Render real trade selection
  and an explicitly named Decline action in compact mode, including item
  effects, curse warnings, wanted items, and untradeable explanations.
  Keep received items and unlocked story retrievable after completion.
  **Acceptance:** No earned fourth choice disappears; every relevant clue can
  be read before acting; accepting/rejecting a trade is deliberate; controls
  stay reachable as descriptions and reward lists grow.
  **Verify:** Normal/minimum and 125% text with a shuffled fourth ability,
  multiple tells, known exception, long names/descriptions, full dossier,
  several tradeable items, bound items, and cursed gifts. Tap inspection,
  dismissal, every choice position, trade acceptance, and trade decline.

- [ ] **UI-05 — Give waiting and route selection a single home for each fact.**
  **Screens/files:** `waiting::draw_waiting`, `driving::draw_driving`,
  `StatusBar::draw`, `PassengerCard::draw`, `scene::draw_metric_tile`.
  **Problem/evidence:** Current waiting repeats fuel in prose and a metric
  tile, and repeats fuel/earnings/time/rides/weather already in the HUD; the
  historical gameplay image shows this dashboard composition. Route screens
  combine header, four strongly outlined rows, passenger card, HUD, and scene
  border. Passenger identity/destination/dialogue are repeated across header
  and card, with rarity and descriptive biography beside an ongoing route
  decision. The card uses authored base fare while offers use a computed
  range, providing competing fare presentations.
  **Change:** Remove the duplicate waiting tiles and permanent inventory
  shortcut prose. Keep a single resource strip with quota progress where it
  informs finding another fare versus cashing out; show refuel only when
  useful. Make the route comparison dominant and keep passenger stability,
  current destination, and actionable known preference nearby. Move rarity,
  biography, historical totals, preference reasons, and detailed risk-tag
  descriptions into visible inspection. Replace repeated unknown/`???`
  boilerplate with a concise knowledge explanation. Remove the irrelevant
  base-fare repeat or label an appropriate current quote. Use quiet neutral
  rows for equivalent choices; reserve strong borders/colors for genuine
  selection, learned consequence, or warning, not route index zero alone.
  **Acceptance:** Normal play has at most 2–3 attention regions, one persistent
  home per fact, and a clearly visible next action/comparison. Costs,
  shortages, urgent warnings, wards, and knowledge gating remain intact.
  **Verify:** UI-01 sizes; fresh and experienced passengers, no/active wards,
  refuel needed/not needed, quota short/met, and blocked routes. Compare
  historical captures with fresh ones for hierarchy, not just overlap.

- [ ] **UI-06 — Make rules and inventory complete, inspectable collections.**
  **Screens/files:** `src/screens/game_screens/modals.rs`,
  `src/game.rs` (owned scroll/selection state), `src/game/render.rs`;
  use existing skill/almanac toolkit scroll patterns.
  **Problem/evidence:** Both current renderers break out when vertical space
  is exhausted, drawing “...”/“more” without scrolling or pagination. Rules
  also cut descriptions at byte counts. The historical rules image visibly
  stops after two rules. Off-screen items cannot be selected via the rendered
  UI, and standing rules cannot all be reread during a ride.
  **Change:** After UI-02, add contained scrolling or pagination with clear
  position/continuation affordances, pinned Close, and stable item identity.
  Use compact rule summaries and tap-to-expand full descriptions/reasons;
  remove nested decorative cards where spacing suffices. Keep item charges,
  use effects, curse penalties and removal paths readable in selection detail.
  Keep cab controls available without consuming most of the rules reading
  area; separate them spatially from the list and navigation.
  **Acceptance:** Every owned item and active rule is accessible by touch;
  “more” never represents unreachable content; scrolling cannot use an item
  or perform a cab action accidentally.
  **Verify:** Normal/minimum with maximum realistic rules/inventory and long
  descriptions; drag to last entry, inspect it, use it, and close. Test
  removal/reordering after use and 125% text. Preserve useful engine tests;
  add focused interaction/state regression coverage rather than pixel tests.

- [ ] **UI-07 — Separate lasting state from recent event feedback.**
  **Screens/files:** `driving.rs`, `guidelines.rs`, `interaction.rs`,
  `src/game/render.rs` (`draw_audio_caption`, `draw_audio_reaction`),
  `src/engine/ride_service/events.rs`, dialogue/decision state structures.
  **Problem/evidence:** Driving draws current dialogue indefinitely with an
  ever-changing “seconds ago” label; guidelines print the last decision with
  internal passenger/guideline IDs. The historical driving image even shows
  an old dispatch instruction during route choice. Event resolution updates
  resources/need and returns to Driving without a dedicated choice-result
  acknowledgement. Existing audio captions already expire and should be
  retained, but they are not a complete readable event history.
  **Change:** Give a recent action a short, non-obscuring acknowledgement
  naming its meaningful result; then leave current resource, ward, and
  passenger state as the persistent truth. Put prior dialogue/decisions in
  a visible retrievable history with player-facing names; remove permanent
  timestamp counters and raw IDs from the decision area. Keep active clues
  and statements needed for a pending guideline visible until resolved.
  Coordinate captions and result feedback to avoid duplicate urgent regions.
  **Acceptance:** Players can tell what changed and why, and recover important
  results after a toast ends, without stale event prose competing with the
  next decision or hiding unresolved evidence.
  **Verify:** Event fuel/time/stress outcomes, ward consumption, violation,
  brink and meltdown; inspect immediately and after feedback expiry, with
  captions on/off and reduced motion. Check timer clock sources when adding
  expiry, including pause/resume; do not assume wall and simulation time match.

- [ ] **UI-08 — Separate starting/progression from menu utilities and restore onboarding.**
  **Screens/files:** `src/screens/menu_screens/main_menu.rs`,
  `help_options.rs`, `briefing.rs`, `src/game/actions.rs`, localization data.
  **Problem/evidence:** Menu code and historical menu image put start modes,
  progression, help and destructive save management in one repeated command
  stack; compact mode puts them in one small uniform grid. Compact Help &
  Options changes its heading to Tutorial on first use but renders settings
  only, omitting the desktop handbook. Desktop seeded entry says to type or
  tap but has no digit buttons, unlike compact seeded entry.
  **Change:** Give Start/Resume clear prominence with a separate mode chooser
  for Daily/Seeded, a supporting progression area, and quiet Help/Settings/
  save management navigation. Move Delete Save into save management while
  retaining explicit consequence text and confirmation. Separate teaching
  from settings: implement brief first-use steps naming exact visible actions
  and a reopenable handbook at every supported size. Dismiss learned prompts;
  keep permanent gameplay free of repeated tutorial copy. Supply digit entry,
  erase, start, and cancel touch paths at desktop as well as compact widths.
  **Acceptance:** A new touch player learns how to complete a fare, a returning
  player quickly resumes, and neither must scan destructive utilities among
  gameplay/progression choices. Seed entry works without a physical keyboard.
  **Verify:** Fresh profile, saved run, first-use completion/reopen, all seed
  controls, and cancel/confirm delete at UI-01 sizes. Keep test saves isolated;
  do not erase the user's actual progression during verification.

- [ ] **UI-09 — Apply readable typography and touch sizing to the recomposed screens.**
  **Screens/files:** `src/ui/core.rs`, all compact screen branches,
  `src/ui/components.rs`, `src/screens/menu_screens/help_options.rs`.
  **Problem/evidence:** Compact options use 19px rows, keypad 20px keys,
  gameplay 25–26px buttons and compact briefing 28px actions. The HUD reserves
  six minimum 74px slots plus fixed utilities without a compact strategy.
  Text uses 12px small caps extensively and fixed positions while accessibility
  scaling changes glyphs. Exact current clipping remains unverified; these
  dimensions and missing reflow are confirmed in code.
  **Change:** After composition changes, establish a small semantic type scale
  and a target of at least 44×44 displayed CSS pixels for touch actions, with
  separation, by reflowing/collapsing secondary content rather than shrinking
  the whole UI. Account for actual canvas-to-CSS scale. Reserve space for
  wrapped labels, complete warnings, and 125% text. Use sentence case for body
  copy and quiet readable utilities; retain semantic warning text, not color
  alone. Make the HUD adapt rather than allowing its minimum slots to collide.
  **Acceptance:** Costs, controls and current evidence can be read and tapped
  reliably at the declared minimum and in the embed; larger text does not
  obscure controls or essential content.
  **Verify:** Normal/minimum native and actual browser canvas sizes, display
  scaling, 100%/125% text, English/Spanish, long names, large resource values,
  high contrast and dark scenes. Measure displayed hit areas and test taps
  near edges; screenshots alone cannot establish touch usability.

### Further inspection required — do not treat these as proven visual defects

- [ ] **UI-10 — Verify current framing, effects, and pointer alignment in play.**
  **Screens/files:** `src/game/render.rs`, `src/ui/backgrounds.rs`,
  `src/ui/core.rs`, `src/engine/effects.rs`, capture harness/scripts.
  **Evidence gap:** Current art uses center-cropped cover textures, not a
  navigable world camera. Shake explicitly offsets visuals while hit testing
  stays unshaken; fog/danger/route-darkness draw after gameplay and panels.
  These are risk factors, not proof that a player currently misses a target
  or cannot read it. Historical sheets do not verify current art or picking.
  **Action:** Capture city/forest/industrial scenes and different passenger
  portraits under UI-01's framing at normal/minimum sizes, plus resize and
  shake. Exercise taps during urgent effects and while a panel is open.
  If a mismatch is observed, keep actionable UI in a stable coordinate layer
  or use the toolkit's matching render/pointer conversion; if effects obscure
  decisions, confine them to the scene or draw readable UI above them.
  **Acceptance/verification:** Record exact sizes, effect states and touch
  paths; targets visually match their hit areas, key subject matter stays
  framed, and costs/clues remain readable. Add only reproduced fixes to the
  implementation scope; no speculative camera subsystem.

- [ ] **UI-11 — Refresh the visual/interaction matrix and inspect dense meta/outcome states.**
  **Screens/files:** `src/screens/meta_screens/{skill_tree,almanac_roster,leaderboard}.rs`,
  `src/screens/menu_screens/outcome.rs`, `CompletionSummary::draw`,
  `src/game/capture_scenes.rs`, `scripts/capture-review-matrix.ps1`,
  `docs/verification/`, README.
  **Evidence gap:** Existing sheets/report predate current compact dispatch.
  Meta screens have fixed header/sidebar sizing and partial-list limits in
  the leaderboard; large-text dense dossiers, long completion rewards, and
  current native/browser interactions have not been visually verified here.
  Existing skill/almanac scroll support is not itself a defect.
  **Action:** Reproduce current states before changing those screens. Test
  full roster, fully learned passenger, selected locked/unlocked skill,
  insufficient funds/lore, long achievements, multi-item/story completion,
  game over, night advance, and final ending. Where reproduced, move secondary
  details to selection, add appropriate collection scrolling, and keep
  purchase costs/prerequisites and recovery actions pinned and distinct.
  Update the matrix with current-revision evidence; replace equivalent images
  directly in `docs/verification/` instead of creating new screenshot folders.
  **Acceptance/verification:** Cover 1920×1080, 1366×768, provisional 900×720,
  breakpoint edges, and the real embedded canvas at 100%/125% text. Tap a
  complete first-fare loop, pause/resume, modal dismissal, scroll/inspect/buy,
  trade, and recovery. Verify screen input after resize and drag-release
  suppression. Record smaller phone viewports as exploratory until support
  is declared; do not claim mobile support from a 900px screenshot. Run
  `.\publish.ps1` without parameters after meaningful implementation, report
  result/blockers, and distinguish fresh visual checks, actual touch checks,
  automated tests and still-pending human observations. Preserve existing
  regression tests and keep any touched Rust file within the 800-line limit.
