# Passenger cockpit encounters

## Goal and current baseline

Every existing passenger should have a distinct, clue-led moment in the moving
cab. The player should read the person and the road, use an appropriate control
or route decision, see the passenger respond, and carry the lesson forward. Use
the existing rules, route costs, passenger needs, events, inventory, weather,
and progression. Do not add passengers or replace the campaign.

Before the shared-system slice, a mirror-specific `OpeningFare` was authored
only for Mrs. Chen and Marcus Thompson, and both always used the same
mirror-versus-road action. The new `PassengerEncounter` supports authored cab
actions, route choices, and trade offers while each passenger keeps their own
clue, response, need change, and consequence. All browser checks below were
made at the requested 1920x1080 game resolution. A save-resume defect was
found in `change_screen`: entering Main Menu overwrote a paused run's phase
with `Loading`. After the fix, a normal WASM run was paused at Chen's pickup
route, exited to menu, reloaded, and resumed with the same route options; the
scenic ride then completed for $49, need -1, and RULES +0.

Live fare checks now include both opening passengers and several later
passengers. A fresh normal run delivered Chen for $49 with Almanac progress,
and Marcus for $22 with Almanac Lv. 2 and RULES +0 after his doubled reflection
slipped away. A normal wrong mirror response for Marcus was also observed to
add a rule violation. Seeded run 20801 showed Sarah's escort warning and quiet
road response ($22, RULES +0, one brink prevented), Tommy's brief eye contact
settling him ($14, RULES +0, Almanac progress), Pete's corrected window
response lowering the waterline ($21, RULES +0, Almanac progress), and Jake's
timed shortcut exception ($34, RULES +0, Ancient Coin and Almanac progress).
That seed did not activate Windows Sealed, so Pete's corrected rule link still
needs a live check under that guideline. Nurse Catherine's streetlamp stop and
later exception-backed stop during the ride completed for $17 with RULES +0.
The ordinary unseeded campaign also reached the Midnight Mayor: obeying his
headlight command blacked out the signals, turned the wheel, and ended the
shift. His intended keep-driving response remains to verify. Seeded WASM run
20801 also reached Detective Morrison: after asking about the previous fare,
the driver kept the secret, heard him press once more, and delivered him to the
Police Station for $57 with RULES +0. The shift then ran out of time before the
next accepted passenger's leg, so that fare was not counted as verified.
Other passenger branches, duplicate resolution, and passenger-specific
checkpoint resumes are still open as recorded below.

## Roster plan

Rows below preserve each passenger's authored identity, exception, and route
preferences and record implementation and live verification status. Every
passenger in the existing 17-person roster has a data-driven encounter.
Passenger IDs follow `assets/passengerData.json`; Death remains the special
sixth-night fare.

| ID and passenger | Identity / authored rule | Clue and cockpit decision | Intended response and danger | Implementation / verification |
| --- | --- | --- | --- | --- |
| 1 Mrs. Chen | Ghost; needs acknowledgement, low dashboard glare, and a gentle route | Locket photograph, searching glances in the rear-view mirror, and willow sign; look once or keep eyes on the road, then choose the scenic route | A brief glance settles her and reveals why she wants the willows. Repeatedly staring exposes the mirror truth; ignoring her lets loneliness turn hostile. | Generic implementation complete. Normal WASM at 1920x1080 verified locket cue, brief mirror action, scenic route and delivery ($49, need -1, Almanac progress, RULES +0). Her pickup-route decision also survived exit, reload and resume. Wrong response and duplicate resolution remain. |
| 2 Jake Morrison | Hungry vampire/undead worker; never take an unscheduled shortcut; never accept his food | His watch skips whole minutes as he holds out a red-paper meal and asks to reach the blood bank; use the service lane only when his warning tell is clear | Refuse the meal. The live time-critical exception makes a warned shortcut safe; delay worsens his hunger. | Generic route-choice data complete. Earlier normal WASM had rain close Normal and Shortcut; the unsafe Police-route fare paid $7 with RULES +0 and one brink prevented. Seeded normal WASM 20801 later showed his meter event, then watch and meal cue, warning tell, Shortcut, and safe break of Never Take Unscheduled Shortcuts. Delivery paid $34 with RULES +0, Ancient Coin, and Almanac progress. Incorrect response remains unverified. |
| 3 Sarah Woods | Hunted survivor; GPS roads and roadside figures are dangerous | A figure runs alongside the cab through the trees; Sarah turns the GPS face down and asks for the quiet road without stopping | Choose the quiet scenic route. The main road lets the hunter keep pace; braking remains governed by the roadside-figure rule. | Generic route-choice data complete. Normal WASM verified her escort cue, quiet-road request, GPS break, and running figure falling out of the mirror at 1920x1080. Seed 20801 delivered for $22 with RULES +0 and one brink prevented; a prior normal run delivered for $35. Wrong route and duplicate resolution remain. Further resolution checks stay at 1920x1080 by user direction. |
| 4 Dr. Hollow | Disgraced physician; a real physical crisis can make stopping safer, but his treatment is unsafe | The monitor in his medical bag falls out of rhythm with his breathing; gray sweat and shaking hands accompany his plea to stop, while he offers an uncapped syringe | Use Stop Cab under a streetlamp and leave the syringe untouched. The monitor steadies; driving on makes its beeps match the engine as his hand closes around the needle. | Generic cab action implemented. Fresh normal WASM verified at 1920x1080: the cue preceded the visible controls; Stop Cab settled him, left the syringe untouched, and completed the fare for $81 with Almanac unlocked and RULES +0. Keep Driving left him close to breaking; the subsequent wrong response to Never Stop Between Fares ended the shift as a misread. Checkpoint resume and physical touch input remain unverified. Further resolution testing is limited to 1920x1080 by user direction. |
| 5 The Collector | Artifact and soul trader; wants the driver's possessions | A paper tag on his case bears the driver's name backward; the ward reflects the seat with one possession missing, and he names what he wants | Refuse the exchange and keep the item. Accepting hands over a possession, seals it beneath the driver's signature, and advances his collection. | Trade encounter data and authored-cue layout implemented. Seeded normal-campaign run 20670 reached him as fare 14; at 1920x1080 the clue preceded the offered Crystal Pendant and trade choices. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Incorrect trade, checkpoint resume, and the response's sound remain unverified. |
| 6 Tommy Sullivan | Lost child; needs to be acknowledged | His shoes stop swinging; the mirror shows a reflection smaller than the seat as he asks why no one will look at him | Meet his eyes for one brief glance. His reflection fills the mirror and his voice steadies; keeping eyes on the road leaves a child counting alone. His childlike voice, school streets and empty-seat reflection distinguish him from Mrs. Chen. | Data-driven mirror encounter implemented with warning-stage need. Seeded normal WASM at 1920x1080 showed the shoes and undersized reflection; brief eye contact restored the mirror, steadied his voice, and completed for $14, need +5, Almanac progress, and RULES +0. Wrong response remains. |
| 7 Elena Vasquez | Singer who died in a fire; smoke memory makes sealed air dangerous | Smoke gathers on the inside of the glass as Elena claws at her collar and the window, pleading for air | Crack the window through the existing cab action. The warning-stage `windows_suffocation` exception makes the broken seal safe; the air clears and her need eases. Keeping it shut leaves the glass clouded and her knocking follows a fire bell. | Generic cab-action data implemented. Content/source-size tests, strict Clippy, formatting, and release WASM build pass; live 1920x1080 encounter review pending. |
| 8 Marcus Thompson | Hunted runner; his warning conflicts with the rule against conversation and unsafe shortcuts | He covers his eyes while a second face watches from the mirror; the roadside figure tries to make the driver slow | Keep the road in view, keep moving, and use a steady voice only when his panic reaches the warning stage. Looking up invites the pursuer; stopping lets it aboard. | Generic implementation complete. Normal WASM at 1920x1080 showed the doubled face and keep-driving response; the face slipped away, and the Police-route fare paid $22 with Almanac Lv. 2 and RULES +0. A wrong mirror response caused the pursuer to take hold and added RULES +1. Duplicate resolution remains unverified. |
| 9 Nurse Catherine | Nurse carrying guilt; conversation can steady her and a real sickness needs a stop | Her clipboard shakes; her skin turns gray under a streetlamp as she says she needs to stop, then reaches for the stethoscope | Pull over beneath the streetlamp using Stop Cab. The warning-stage `stop_emergency_need` exception makes the stop safe; keep your wrist away from her pulse check. Driving on leaves her rhythm following the turns. | Generic cab-action data implemented. Seeded normal WASM at 1920x1080 showed her clipboard, gray skin and cold sweat before the cab action; stopping beneath the streetlamp and keeping the wrist out of reach steadied her and put the stethoscope away. Breaking Never Stop the Vehicle Mid-Ride under her distress tell still delivered for $17 with RULES +0. Wrong cab response remains unverified. |
| 10 Old Pete | Drowned fisherman; needs night air despite the sealed-window rule | The carpet darkens around his boots on a dry road; his hand waits at the window crank as he asks for the tide's air | Crack the window with the existing cab control. His warning-stage `windows_drowned_air` exception lets the salt air lower the waterline; keeping it shut floods around the brake. | Pre-fix normal WASM at 1920x1080 showed the clue and window response; delivery paid $37 with the Old Key and Almanac progress, but showed RULES +1. Rule 4's reference was corrected from guideline 1009 to sealed-windows guideline 1002. Seeded normal WASM 20801 verified the post-fix response lowering the waterline and delivery for $21 with Almanac progress and RULES +0. Windows Sealed was not active in that seed, so the corrected exception link still needs a run under that guideline. Wrong response remains unverified. |
| 11 Madame Zelda | Genuine psychic; hearing one warning can save the driver, but seeking more invites the future's toll | Every card shows a broken bridge; she names its blue marker before it appears and warns the shortcut runs into the river | Take the quiet scenic road around the bridge. The marker passes in the rain and her card shows the bridge underwater; the shortcut leads straight to black water. | Generic route-choice data implemented. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 encounter review pending. |
| 12 Frank the Pianist | Musician bound by a melody contract; playing along completes it | The door vibrates with silent chords; his fingers wait just short of the last note and he asks the driver to finish it | Leave the radio off. The chords lose their shape; playing the last chord signs over the rest of the shift. | Generic cab-action data implemented. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 review pending. |
| 13 Sister Agnes | Investigator whose blessing is genuine protection | The cab turns cold, but the small silver cross in her palm stays warm as she offers it above the dashboard | Let the cross touch the dash. Its light settles over the cabin and grants a protection charge; declining leaves the empty seat gathering something. | Normal WASM at 1920x1080 showed the cross cue and authored response; one ward appeared, and Police-route delivery paid $19 with Almanac progress and RULES +0. Wrong response and checkpoint resume remain. |
| 14 Detective Morrison | Living investigator; answers disclose the driver's night and other passengers | He asks what the last fare saw, then writes in a closed notebook without looking down | Keep your eyes on the road and give him no names. Answering makes dispatch echo his route and lowers driver trust, making later tells harder to notice; silence costs his patience instead. | Generic cab-action data implemented with an authored spoken-response detail and player-trust consequence. Seeded normal WASM run 20801 at 1920x1080 showed the repeated question, secret kept, and $57 Police Station delivery with RULES +0. The shift later ended for lack of time before another leg began. Answering branch and trust change remain unverified. |
| 15 The Midnight Mayor | Ancient city ruler; commands the driver to break a survival rule and tries to take control | Traffic lights turn green under his gaze; he points at the headlight switch and claims the city's law | Keep the headlights on and your hands on the wheel. The signals turn red again and he releases the switch; obeying blacks out the street and ends the shift under his control. | Generic cab-action data implemented with an authored end-of-run consequence. Normal WASM campaign at 1920x1080 showed the green-light/headlight cue and unsafe response: switching lights off blacked out the signals, turned the wheel, and ended the shift under his control. Intended keep-driving response remains unverified. |
| 16 Death's Taxi Driver | Reaper and the true ending of the sixth night; offers to trade places | His side of the glass never fogs, the meter has not moved in three blocks, and he gently offers the driver rest | Keep both hands on your wheel and deliver him to the End of the Line. Accepting ends the shift in Death's hands; the encounter is authored only on his existing sixth-night fare and does not change its gate. | Generic cab-action data implemented with an authored end-of-run consequence. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Assisted live 1920x1080 review pending. |
| 17 Mara Bell | Bellhop who died waiting; the hotel follows sound and room numbers | Her keys ring while the cab is still; the mirror shows a hotel corridor and she points toward the long, quiet street without speaking | Take the scenic road. The keys fall still and the corridor folds back into the mirror; sharp shortcuts make the hotel open behind the cab. | Generic route-choice data implemented using Mara's preferred scenic road. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 review pending. |

## Shared implementation shape

- Replace the mirror-specific encounter payload and branch with a reusable,
  JSON-authored encounter definition and a small runtime encounter state.
- Let authored stages react to existing campaign moments: pickup, route choice,
  a relevant cab control, passenger dialogue, or a trade/item offer. Keep
  decision resolution in game/engine code; screens only display clues and emit
  the selected intent.
- Let authored cab-action details explain the response when the choice is a
  conversation or offered object rather than a physical control.
- Reuse route and cab actions, rules/exceptions, passenger need, inventory,
  trade, protections, and event outcomes. Add a reusable response capability
  only when multiple passengers need it; do not branch on passenger IDs.
- Keep the encounter attached to its current ride, serialize its progress with
  the existing checkpoint, and make each response resolve at most once.
- Preserve the ordinary campaign deck after the first two fares and preserve
  seeded/daily runs, passenger rarity, saves, almanac, economy, and Death's
  sixth-night access and ending.

## Slice order and validation record

1. Generalize the encounter data and ride state while retaining the two opening
   examples as the first compatibility check.
2. Implement and commit each passenger's encounter in roster order, grouping
   only shared, reusable behavior infrastructure into its own coherent slice.
3. For each passenger, verify campaign reachability, clue before decision,
   intended and mistaken responses, visible consequence, progression, one-time
   resolution, checkpoint resume, and the 1920x1080 layout only. Use
   developer-assisted setup only for focused rare/endgame checks and label it.
4. Finish with the actual WebAssembly campaign, formatting, strict Clippy,
   source-size and asset-registry gates, and relevant existing tests. Do not add
   tests for experimental encounter balance or layout.

| Passenger group | Implementation status | Verification status |
| --- | --- | --- |
| Shared encounter system | Implemented | Every current roster entry has authored encounter data. Formatting, strict Clippy, source-size, asset registry, roster/content, and persistence checks pass. Normal WASM at 1920x1080 verified a pickup-route checkpoint through exit, reload and resume, preserving the route choice and completing the same ride. Multiple passenger responses and outcomes are live-confirmed below; wrong branches, duplicate resolution, and passenger-specific checkpoint states remain open for most fares. |
| Mrs. Chen and Marcus Thompson | Generic data implementation complete | Normal WASM runs at 1920x1080 delivered both intended encounters: Chen's locket cue and mirror response, $49; Marcus's doubled-face cue and keep-driving response, $22, Almanac Lv. 2, RULES +0. The saved Chen pickup-route decision also survived exit, reload and resume. Marcus's incorrect mirror response produced a rule penalty in another run. Duplicate resolution remains unverified. |
| Jake Morrison | Generic route-choice implementation complete | Normal WASM 20801 at 1920x1080 verified the timed shortcut exception, guideline break, safe service-lane ledger, $34 fare, Ancient Coin, Almanac progress, and RULES +0. Another normal run showed rain closing Normal and Shortcut; the unsafe Police-route fare completed for $7 with one brink prevented. |
| Sarah Woods | Generic route-choice implementation complete | Normal WASM verified the escort cue, quiet-road request, GPS break, passenger response, Almanac progress and delivery at 1920x1080. Seed 20801 paid $22 with RULES +0 and one brink prevented; another normal run paid $35. Wrong route and duplicate resolution remain; all resolution checks stay at 1920x1080. |
| Dr. Hollow | Generic cab-action implementation complete | Normal WASM cue, correct Stop Cab response, scenic route, Almanac update, $81 delivery, and zero rule penalties verified at 1920x1080. The wrong Keep Driving response was observed to leave him close to breaking; the later incorrect rule response ended the shift. Checkpoint resume and physical touch input remain unverified. |
| The Collector | Trade encounter implemented | Seeded normal-campaign run 20670 reached him at fare 14; at 1920x1080 the cue and trade offer appeared. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Incorrect trade and checkpoint resume remain unverified. |
| Tommy Sullivan | Data-driven mirror encounter implemented with warning-stage need | Seeded normal WASM at 1920x1080 showed the shoes and undersized reflection cue; intended brief eye contact restored the mirror and steadied him. Police-route delivery paid $14, advanced the Almanac, and recorded RULES +0. Wrong response remains. |
| Elena Vasquez | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 encounter review pending. |
| Nurse Catherine | Generic cab-action implementation complete | Seeded normal WASM at 1920x1080 verified the streetlamp stop and safe wrist distance. The distress-stage exception also allowed a mid-ride stop with RULES +0; delivery paid $17. Wrong cab response remains unverified. |
| Old Pete | Generic cab-action implementation complete | The pre-fix fare paid $37 with RULES +1. Rule 4 was corrected from guideline 1009 to sealed-windows guideline 1002. Seeded normal WASM 20801 verified the post-fix waterline response and $21 Police-route delivery with Almanac progress and RULES +0, but Windows Sealed was not active; verify the exception under that rule. Wrong response remains. |
| Madame Zelda | Generic route-choice implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Frank the Pianist | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Sister Agnes | Generic cab-action implementation complete | Normal WASM at 1920x1080 showed the cross cue and response, ward charge, and Police-route delivery ($19) with Almanac progress and RULES +0. Wrong response and checkpoint resume remain. |
| Detective Morrison | Generic cab-action implementation complete | Seeded normal WASM run 20801 at 1920x1080 verified the question, repeated probe, secret kept, and $57 Police Station delivery with RULES +0. The next ride ran out of time before its leg. The trust adjustment and answering branch remain unverified. |
| The Midnight Mayor | Generic cab-action implementation complete | Normal WASM campaign at 1920x1080 verified the cue and unsafe branch; switching headlights off ended the shift with the Mayor taking control. Verify the intended keep-driving branch. |
| Death's Taxi Driver | Generic cab-action implementation complete; sixth-night selection unchanged | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Assisted live 1920x1080 check pending. |
| Mara Bell | Generic route-choice implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
