# Nightmare Shift

Nightmare Shift is a horror taxi survival game about driving supernatural passengers through a city where every fare may have dangerous rules.

You work the graveyard shift, observe strange behavior, choose routes, manage fuel and money, and try to survive until dawn.

## Gameplay

- Accept or decline passengers.
- Watch for tells that reveal hidden threats.
- Read and follow passenger-specific guidelines.
- Choose routes with different risks.
- Manage fuel, earnings, upgrades, and survival pressure.

## Goal

Complete the night without breaking the wrong rule, running dry, or letting a dangerous passenger catch you unprepared.

## Controls

At drop-off, a pending exchange takes the screen until the driver chooses an
item or declines. The passenger's offer, its description and wanted items sit
with the choices; the ride receipt and Continue return after the exchange.
The trade panel is reviewed at 1920×1080 with visible pointer and touch actions.

Every decision has a visible button, so the complete loop is playable by
mouse or touch. Keyboard shortcuts mirror those controls when convenient.

- **Space** - activate the visible Start, Continue, or Accept control.
- **D** - decline the current ride offer; the visible Decline button is the
  touch path.
- **Esc** - cancel a dialog or leave a meta screen; otherwise open the menu (Resume, Settings, Abandon Night, Exit to Menu, Exit Game). Volume and fullscreen live on the shared Settings page.
- **1-4** - choose one of the visible route or event-choice buttons.
- **F / B** - follow or break a guideline during the timed decision.
- **R** - rules panel. **I** - inventory.
- **Cab controls** - E eye contact, M music, T accept tip, W window, Y wipers,
  H headlights, A air conditioning, S stop the cab.
- **L** - cycle the language in Settings → Help & Accessibility (English / Español).
- **Mouse / touch** - use items, trade, buy skills and almanac levels, and
  operate every visible menu button.

## The cab during a fare

The campaign uses the moving cockpit by default during route selection,
passenger events, and rule decisions. The road and the rear-view mirror stay
visible. Compare route costs and closures on the dash; when a passenger speaks,
their prompt and choices take that same space. Check the mirror to make eye
contact (an existing passenger-rule action), and use Wipers to clear the
windscreen in rain. Rules provides all cab controls and pauses the decision
clock while open. Supplies and Pause remain within reach.

On the first two offers of an ordinary run, the decision after pickup is
whether to meet the passenger's eyes or keep watching the road. At both
review sizes the moving street and reflection fill the windscreen. Tap the
mirror or keep driving with the dashboard button. The reaction stays beside
the destination routes and their costs. Wipers can uncover a road sign in
the downpour. The other controls remain in Rules. Declining passes over
that offer. The usual deck resumes after the pair. Ordinary first nights start
in heavy rain and leave wiper bans out of the draw. Eye contact is resolved
locally for these two passengers, with first-ride protection against a fatal
glance extended to the second. Seeded and daily runs retain their usual draws.
Reduced Motion holds the street still while preserving visibility and feedback.

## Current Scope

Playable horror-shift loop with passenger tells, route choices, rules, fuel
pressure, earnings, and upgrades, over a five-night run whose quota and
difficulty rise each night. Knowledge is earned as well as bought — surviving
rides and noticing tells fill the almanac — and mastering all 16 ordinary
passengers opens the endgame: a sixth night with no quota and a single fare,
Death himself, whose delivery is the run's true ending.

Remaining engineering work is tracked as concise, actionable items in
`TODO.md`; the playable loop, seeded runs, settings, audio loading, packaging,
and save safety are already implemented.

## Verifying A Deploy

`scripts/verify-deployment.ps1` checks a published build over HTTP: that every
file serves, that the wasm arrives as `application/wasm`, that every storage
import the binary asks for is registered by the shared `storage.js`, and that
the scripts load in the order the bridge needs.

The third of those is the one worth having. `mq_js_bundle` stubs a missing
import rather than failing, so a game whose save bridge does not match writes
into nothing and looks perfectly healthy doing it - a bug this catalogue has
shipped before.

It cannot tell you the game runs. A WebGL context, macroquad's start-up and
the first frame need a real browser, and nothing in the script executes
JavaScript. Open `http://127.0.0.1/games/nightmare_shift/` for that.

## Notes For Whoever Publishes This

`publish.ps1` packs `assets/` into an `assets.zip` beside the wasm, per this
project's `asset_packs.json`. Runtime audio is loaded from that pack with loose
files as a fallback; embedded JSON data and passenger portraits remain inside
the binary. The generated `index.html` references the `.wasm` and the preview
deployment keeps the pack available for the mixer.

Deleting `asset_packs.json` does not help - the publisher then copies the
same files loose, slightly larger. The pack is therefore intentional.

## UI composition and review contract

Normal review uses a 1920×1080 window; minimum review uses 960×540.
The native drawable area is slightly shorter because of window decorations.
Compact layouts activate below 980 pixels wide or 560 pixels high. Browser
and touch usability at this minimum remains a verification target; known
compact omissions are tracked by the subtraction audit and remaining TODOs.

During a shift, the current fare, route comparison or decision is the focus.
The cockpit fills the background; decision panels may use the space above
its dashboard without an empty bordered strip. The HUD owns current fuel,
earnings, time, weather and held wards; cumulative rides belong to results.
Pause is the shared toolkit menu: Resume, Settings, Abandon
Night (labelled as forfeiting the night), Exit to Menu (keeps the night to
resume) and Exit Game. Records focus on ranked runs and
achievement requirements. Existing visible actions retain their input paths.

Capture scene names accept a `_compact` suffix so minimum-size evidence can
be stored directly beside normal captures in `docs/verification/`.

Waiting uses one shared layout at both review sizes: the next fare/cash-out
action is primary, skill-adjusted refuel quotes and affordability warnings
sit together, and low-fuel warnings appear beside those controls. HUD
Inventory access remains visible. Every waiting action is at least 48px high.

Records use a single reading area with Runs/Achievements tabs at both review
sizes. Complete rows are measured at the active text scale and paged to reserve
48px Previous, Next and Back controls. Runs retain rank, score, outcome, date,
passengers, difficulty and violations; achievements retain requirements,
progress, status and rewards. Switching tabs starts at the first page; resizing
clamps the displayed page to the available range. No record is intentionally
truncated or hidden below another collection.

## Prototype: The River Road

From this directory, launch with `..\rust_management\cargo.ps1 run '--' --rain-ride`.
Append `--reduced-motion` to keep the scenery and rain static.
This native preview is separate from the campaign; it does not load or write saves
or send analytics. Escape closes Rules first, then exits the preview.

One fare asks whether to watch the road or glance at the passenger. A moving,
low-visibility windscreen carries the mood; the passenger is a silhouette in the
mirror until you look. The lower strip shows the request and consequences, with a
secondary Rules overlay. At 1920×1080 and 960×540, the windscreen retains most of
the space and the same mouse or touch controls; keyboard players can press the
numbers shown on the buttons. Decisions are untimed. Steering, additional fares,
and campaign progression are out of scope.

Verification images: [passenger request](docs/verification/ui_rain_ride.png) and
[wipers and mirror result](docs/verification/ui_rain_ride_mirror.png).
