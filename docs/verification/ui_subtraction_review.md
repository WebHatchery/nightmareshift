# UI subtraction verification

2026-09-23: S01, S03, S16 and S22 implementation review.

Removed the empty bordered cockpit strip across the six gameplay phases,
the HUD ride counter, pause metrics/flavour, and records explanatory sentence.
The cockpit remains visible, current HUD resources and wards remain, and
pause retains its three actions and unchanged earnings-forfeiture warning.

## Validation

- Formatting and diff whitespace checks passed.
- All 263 integration tests passed, including the source-size gate.
- Strict Clippy is blocked by five existing warnings: four argument-count
  warnings in calculate_fare, analyze_passenger, generate_drop and
  draw_wrapped_text, plus a needless borrow in help_options.rs.
- Parameterless publish.ps1 succeeded: Windows and WebGL release builds,
  packaging and local preview deployment. The served WASM SHA-256 matches
  the built artifact (7f89e454ba9b3b76edf744d44ab03e0a193390b0749d8bc8c4a9361ec5685fe8).

## Visual evidence and limits

Reviewed gameplay, driving, ride_request, event, guideline, trade_done,
leaderboard and paused captures at 1920×1080 and 960×540 requested window
sizes. Stable files are ui_<scene>.png and ui_<scene>_compact.png in this
directory. Wide framebuffer height is 1061; compact captures are 960×540.
All captures use the shared hidden-window wrapper and its supported scenes.

The wide screens retain their current choices, costs and feedback without
the bottom strip. Pause fits at both sizes, with 48px action buttons and its
forfeiture warning visible. The compact HUD retains resources, weather,
wards and Rules/Inventory without the cumulative ride count.

Compact gameplay still omits dossier/route/event/exception details and uses
small controls, as recorded in the original audit. Compact records cannot
reach achievements below the visible runs. These are retained as tasks;
this review does not certify overall compact usability.

Browser navigation/start/pause was exercised, but the in-app browser kept
showing the old six-slot HUD and pause metrics after reload, despite the
served WASM matching the new build. Thus browser interaction results do not
validate these changes. Touch, resize, 125% text and localized layout review
remain open. Native evidence is seeded state review, not a played campaign.

## Waiting follow-up (S02)

Replaced the separate wide/compact implementations with one action-focused
panel. Removed duplicate fuel prose, resource/weather/ride tiles and compact
summary, Dispatch/Refuel Options headings, and the permanent inventory hint.
The HUD Inventory button remains. Refuelling now exists at compact sizes,
with the same skill-adjusted prices and affordability gates as wide mode.
Low fuel is warned beside refuelling; the last fare still closes stations.

Reviewed updated gameplay and refuelling captures at both sizes. Enabled
refuel choices and the unaffordable state fit with 48px action heights.
The captures do not exercise the critical-fuel, cash-out or last-fare states;
those retain their existing state/action conditions and need interactive
coverage with the remaining browser review. No capture process remained.

Formatting and source-size checks passed again. Strict Clippy reports the
same five pre-existing warnings, with none in the changed waiting code.
The 263-test suite was run once for the first batch; it was not repeated for
this rendering-only follow-up. Price calculations and action handlers are
unchanged. Final parameterless publish.ps1 succeeded again: Windows and
WebGL release builds, packages and preview deployment.
