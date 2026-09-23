# Records review — 2026-09-23

Records now uses one reading area with Runs/Achievements tabs and 48px
Previous, Next and Back controls. Rows reserve enough space for their complete
wrapped text at the selected scale. Page counts adapt to the viewport and clamp
when it changes. Rank, score, date, outcome and ride statistics remain visible;
achievement requirements, progress, status and rewards remain together.

The shared capture wrapper produced these directly in this directory. Each
capture process exited and the wrapper removed its internal working files.

| Evidence | Review |
| --- | --- |
| `ui_leaderboard.png`, `ui_leaderboard_achievements.png` | Normal 1920×1080 window; ten runs, mixed locked/unlocked achievements. |
| `ui_leaderboard_compact.png`, `ui_leaderboard_last_compact.png` | Minimum 960×540 window; first page and tenth run on page four. |
| `ui_leaderboard_achievements_compact.png`, `ui_leaderboard_achievements_last_compact.png` | Both achievement pages; all six records, including progress and rewards. |
| `ui_leaderboard_accessible_compact.png`, `ui_leaderboard_achievements_accessible_compact.png` | 125% text and Spanish navigation at minimum size. |

Visual review found no clipped rows, overlapping controls or obscured required
facts. The active tab has the strongest navigation emphasis; records occupy the
main reading area without nested borders. Status remains textual as well as
colored. The fixture resets progression so captures do not inherit the user's
save, and capture mode prevents saving the fixture.

Achievement definitions, progress and reward prose are still authored in English;
Spanish navigation and run labels do not imply full content translation. Physical
touch-device testing is still outstanding under the general UI verification task.

Validation: package formatting, strict all-target Clippy, the source-size gate,
and seven content/localization tests pass. The earlier engine cleanup passed the
full 263-test suite; this UI batch reruns the relevant checks rather than the
entire gameplay suite after each edit.

Default publishing completed Windows and WebGL release builds and deployed to
Preview successfully. Browser checks served that actual Preview directory with
its shared runtime assets. At a 960×540 browser viewport, pointer-only actions
opened Scores, switched to Achievements, advanced to page two, returned to page
one, and used Back to return to the menu. The empty-runs state was also checked.

Browser limitations remain: floating support/report widgets can obscure lower
canvas controls in embedded play (scrolling the page exposes them). The automated
in-app browser's fullscreen/viewport transitions produced inconsistent screenshot
scaling, so full browser resize verification is not claimed. Native captures
establish normal/minimum layouts; a physical touch device and further host-page
resize diagnosis remain in todo.md. The verification tab and local server were
closed, and the viewport override was reset.
