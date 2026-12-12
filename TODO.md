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

- [ ] **P2 — Focus briefing, offers, and route choice (S04–S07).** Remove duplicate
  weather/identity/fuel/route text and decorative nesting. Keep the quoted fare, numeric cost,
  passenger needs/rules, shortages, closures, learned risks, and usable abilities beside the action;
  move biography/rarity/flavour to a complete inspector.

- [ ] **P2 — Separate transient dialogue from retained knowledge (S08–S10).** Remove age counters
  and repeated decision prose, briefly show new dialogue, retain unresolved clues and meaningful
  history, and keep event choices/risk readable.

- [ ] **P2 — Simplify drop-off without losing consequences (S11–S12).** Use one fuel/time impact
  summary, put route history in expandable detail, and move unlocked backstory to the Almanac while
  preserving fares, interventions, items, and trade results.

- [ ] **P2 — Separate recovery, help, and metadata (S17–S19).** Move records to Records and
  version/language detail to Help/Credits. Put Delete Save behind explicit progress-loss
  confirmation; retain backup recovery, accessibility, save errors, and Back at every size.

- [ ] **P2 — Focus Skills and Almanac on current decisions (S20–S21).** Remove redundant
  selected/roster/dossier headings and no-prerequisite boilerplate while preserving exact effects,
  prices, actual prerequisites, carriers, learned facts, next reveal, and study costs.

- [ ] **P2 — Complete local text and interaction verification.** Exercise the remaining screens with
  125% text, localized/long labels, and emulated touch at 1920x1080. Fix reproduced clipping or incorrect
  actions and replace equivalent captures; keep the audit's retention safeguards.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1904x1022. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
