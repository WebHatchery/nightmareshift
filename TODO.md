# Nightmare Shift TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Restore complete compact gameplay controls.** Add visible Pause and repair the compact
  omissions recorded in `docs/verification/records_review.md`; use agent browser input to reproduce
  host-overlay and canvas-scaling problems before changing the shared host or local coordinates.

- [ ] **P1 — Make inventory and Rules independently usable (S14–S15).** Add bounded scrolling and
  visible Close. Keep charges, effects, curses/removal guidance, active cab controls, and
  enabled-phase conditions visible; disclose optional source/rarity/explanations on tap.

- [ ] **P1 — Give pending trade choices sole focus (S13).** Hide completed-drop-off content and
  inactive Continue while exchange is unresolved; the desktop trade panel now does this and pages
  eligible items. Show their effects and warnings, and exercise paging, acceptance and Decline at
  1920x1080 before closing this task. Investigate
  low contrast in the 1920x1080 trade and completed-trade captures.

- [ ] **P2 — Complete local text and interaction verification.** Exercise the remaining screens with
  125% text, localized/long labels, and emulated touch at 1920x1080. Fix reproduced clipping or incorrect
  actions and replace equivalent captures; keep the audit's retention safeguards.

## Desktop resolution

- [x] **Measure the default 1920x1080 window and verify the full-window Settings page.** On the
  attached 1920x1080 display, Windows reports a 1920x1032 work area; the hidden, unoverridden
  capture renders a 1904x1022 client canvas. That is consistent with the window's decorations and
  work-area limit, not a game-side geometry defect. Keep the configured size and saved
  windowed/fullscreen preference; do not oversize or force fullscreen. Fresh-profile captures at
  that size cover the title, pause menu, shared Settings, handbook/accessibility, and gameplay. The
  Settings page fills the viewport and retains Help & Accessibility; a compact 960x540 Settings
  capture also fits. Captures used
  `NIGHTMARE_SHIFT_SAVE_PATH` at a missing file under ignored `.cargo-target`; it remained absent.
  Source review confirms pointer and drawing use the same Macroquad logical screen coordinates.

- [ ] **Exercise a live pointer click at the native window bounds.** The hidden capture harness does
  not inject input. Pointer coordinate math is reviewed, but a live click has not been simulated.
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

- [ ] **Briefing, waiting and offers S04–S07** (`src/screens/menu_screens/briefing.rs`, `src/screens/game_screens/waiting.rs`, `src/screens/game_screens/ride_request.rs`, `src/screens/game_screens/dossier.rs`).
  Remove nested fare panels and repeated weather, identity and fuel labels. Put
  the portrait, fare, passenger rules, needs, numeric cost and shortages beside
  acceptance. Open full biography, rarity and flavour on tap. Check hazardous
  night and rejected offer.

- [ ] **Routes and dialogue S07–S10** (`src/screens/game_screens/driving.rs`, `src/screens/game_screens/interaction.rs`, `src/screens/game_screens/guidelines.rs`).
  Keep the road visible below one live line. Drop age counters, repeated route
  text and decision banners. Keep closures, learned risks, abilities, unresolved
  clues and response cost visible. Retain history. Check a rule interruption at
  900×720.

- [ ] **Drop-off and exchange S11–S13** (`src/screens/game_screens/dropoff.rs`, `src/screens/game_screens/modals.rs`).
  Use one fuel and time delta. Drop duplicate receipt frames and expand route
  history separately. Send backstory to Almanac. Keep fare, interventions, items
  and trade result with the next action. Check pending and completed exchanges
  against the trade checks above.

### P2

- [ ] **Inventory and Rules S14–S15** (`src/screens/game_screens/modals.rs`, `src/screens/game_screens/guidelines.rs`).
  Remove repeated item surrounds and defer provenance. Keep actionable effects,
  charges and curse remedy by the selected item in the bounded view above. Test
  last item and disabled cab controls.

- [ ] **Title, outcome and recovery S17–S19** (`src/screens/menu_screens/main_menu.rs`, `src/screens/menu_screens/help_options.rs`, `src/screens/menu_screens/credits.rs`, `src/screens/menu_screens/outcome.rs`, `src/screens/meta_screens/leaderboard.rs`).
  Move records to Records and metadata to Help or Credits. Strip extra button
  plates, preserve verdict, accessibility, backup recovery, errors and Back. Check
  explicit progress-loss cancellation and defeat at 125%.

- [ ] **Skills and Almanac S20–S21** (`src/screens/meta_screens/skill_tree.rs`, `src/screens/meta_screens/almanac_roster.rs`, `src/screens/game_screens/dossier.rs`).
  Drop selected and dossier headings, empty prerequisite text and duplicate
  portrait frames. Show effects, price and real prerequisites or carriers, learned
  facts, next reveal and study cost beside selection. Check locked skill and
  unknown passenger.
