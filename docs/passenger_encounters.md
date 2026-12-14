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
clue, response, need change, and consequence. In a fresh normal local
WebAssembly campaign, both opening fares were played through delivery in the
visible browser at 1920x1080. Chen's locket cue preceded her mirror action; the
response settled her, the scenic route remained available, and delivery paid
$25 with Almanac progress. Marcus's doubled reflection cue preceded the road
choice; keeping eyes forward settled him, and delivery paid $16 with Almanac
progress and no rule penalties. Later normal WASM runs showed Agnes's
warm-cross cue and response, a ward, Police-route delivery for $19, Almanac
progress, and RULES +0. A pre-fix Pete run showed the dry-road waterline clue,
window response, Old Key, Almanac progress, and $37 delivery, but its receipt
showed RULES +1. Source tracing found that the Windows Sealed rule pointed at
the fortune-telling guideline instead of the sealed-windows guideline that
owns Pete's `windows_drowned_air` exception; the data link is corrected. The
rebuilt campaign reached Pete's offer but failed for insufficient time before
his ride began, so post-fix live confirmation remains open. Jake's watch and
meal cue appeared before route choice, but rain closed the intended Normal and
Shortcut roads. Police delivery
completed for $7 with RULES +0 and one brink prevented; its ledger recorded his
watch stopping at 2:17 and the window fogging, matching the unsafe main-road
outcome. Tommy's shoes and undersized mirror reflection cue appeared and the
brief-eye-contact action was selected, but the shift ended for lack of time
before a passenger response could be assessed. Wrong responses, duplicate
resolution, and checkpoint resume remain unverified for these later fares.

## Roster plan

Designs below preserve each passenger's authored identity, exception, and route
preferences. They are proposals until implemented and verified in the live
campaign. Passenger IDs follow `assets/passengerData.json`; Death remains the
special sixth-night fare.

| ID and passenger | Identity / authored rule | Clue and cockpit decision | Intended response and danger | Implementation / verification |
| --- | --- | --- | --- | --- |
| 1 Mrs. Chen | Ghost; needs acknowledgement, low dashboard glare, and a gentle route | Locket photograph, searching glances in the rear-view mirror, and willow sign; look once or keep eyes on the road, then choose the scenic route | A brief glance settles her and reveals why she wants the willows. Repeatedly staring exposes the mirror truth; ignoring her lets loneliness turn hostile. | Generic implementation complete. Current normal WASM ride verified at 1920x1080: locket cue, mirror response, scenic route, trade offer, and $25 delivery with Almanac progress. Wrong response and checkpoint resume remain. |
| 2 Jake Morrison | Hungry vampire/undead worker; never take an unscheduled shortcut; never accept his food | His watch skips whole minutes as he holds out a red-paper meal and asks to reach the blood bank; use the service lane only when his warning tell is clear | Refuse the meal. The live time-critical exception makes a warned shortcut safe; delay worsens his hunger. | Generic route-choice data complete. Normal WASM at 1920x1080 showed the watch/meal cue before route choice. Rain closed Normal and Shortcut, so the intended shortcut could not be exercised. The Police-route delivery completed for $7 with RULES +0 and one brink prevented; the ledger recorded the unsafe main-road outcome (watch stopped at 2:17, glass fogged). Intended response remains unverified. |
| 3 Sarah Woods | Hunted survivor; GPS roads and roadside figures are dangerous | A figure runs alongside the cab through the trees; Sarah turns the GPS face down and asks for the quiet road without stopping | Choose the quiet scenic route. The main road lets the hunter keep pace; braking remains governed by the roadside-figure rule. | Generic route-choice data complete. Focused content, WASM, Clippy, asset, and source-size checks pass. Fresh normal WASM at 1920x1080 showed her cue before the route, the scenic response after breaking the GPS guideline, and ride completion; wrong route and checkpoint resume remain. Further resolution testing is limited to 1920x1080 by user direction. |
| 4 Dr. Hollow | Disgraced physician; a real physical crisis can make stopping safer, but his treatment is unsafe | The monitor in his medical bag falls out of rhythm with his breathing; gray sweat and shaking hands accompany his plea to stop, while he offers an uncapped syringe | Use Stop Cab under a streetlamp and leave the syringe untouched. The monitor steadies; driving on makes its beeps match the engine as his hand closes around the needle. | Generic cab action implemented. Fresh normal WASM verified at 1920x1080: the cue preceded the visible controls; Stop Cab settled him, left the syringe untouched, and completed the fare for $81 with Almanac unlocked and RULES +0. Keep Driving left him close to breaking; the subsequent wrong response to Never Stop Between Fares ended the shift as a misread. Checkpoint resume and physical touch input remain unverified. Further resolution testing is limited to 1920x1080 by user direction. |
| 5 The Collector | Artifact and soul trader; wants the driver's possessions | A paper tag on his case bears the driver's name backward; the ward reflects the seat with one possession missing, and he names what he wants | Refuse the exchange and keep the item. Accepting hands over a possession, seals it beneath the driver's signature, and advances his collection. | Trade encounter data and authored-cue layout implemented. Seeded normal-campaign run 20670 reached him as fare 14; at 1920x1080 the clue preceded the offered Crystal Pendant and trade choices. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Incorrect trade, checkpoint resume, and the response's sound remain unverified. |
| 6 Tommy Sullivan | Lost child; needs to be acknowledged | His shoes stop swinging; the mirror shows a reflection smaller than the seat as he asks why no one will look at him | Meet his eyes for one brief glance. His reflection fills the mirror and his voice steadies; keeping eyes on the road leaves a child counting alone. His childlike voice, school streets and empty-seat reflection distinguish him from Mrs. Chen. | Data-driven mirror encounter implemented with warning-stage need. Normal WASM at 1920x1080 showed the clue and action; selecting the intended brief glance ran out of shift time before a passenger response could be assessed. Intended outcome needs a fresh run. |
| 7 Elena Vasquez | Singer who died in a fire; smoke memory makes sealed air dangerous | Smoke gathers on the inside of the glass as Elena claws at her collar and the window, pleading for air | Crack the window through the existing cab action. The warning-stage `windows_suffocation` exception makes the broken seal safe; the air clears and her need eases. Keeping it shut leaves the glass clouded and her knocking follows a fire bell. | Generic cab-action data implemented. Content/source-size tests, strict Clippy, formatting, and release WASM build pass; live 1920x1080 encounter review pending. |
| 8 Marcus Thompson | Hunted runner; his warning conflicts with the rule against conversation and unsafe shortcuts | He covers his eyes while a second face watches from the mirror; the roadside figure tries to make the driver slow | Keep the road in view, keep moving, and use a steady voice only when his panic reaches the warning stage. Looking up invites the pursuer; stopping lets it aboard. | Generic implementation complete. Current normal WASM ride verified at 1920x1080: doubled mirror cue, safe road response, settled passenger, and $16 delivery with Almanac progress and RULES +0. Wrong response and checkpoint resume remain. |
| 9 Nurse Catherine | Nurse carrying guilt; conversation can steady her and a real sickness needs a stop | Her clipboard shakes; her skin turns gray under a streetlamp as she says she needs to stop, then reaches for the stethoscope | Pull over beneath the streetlamp using Stop Cab. The warning-stage `stop_emergency_need` exception makes the stop safe; keep your wrist away from her pulse check. Driving on leaves her rhythm following the turns. | Generic cab-action data implemented. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 encounter review pending. |
| 10 Old Pete | Drowned fisherman; needs night air despite the sealed-window rule | The carpet darkens around his boots on a dry road; his hand waits at the window crank as he asks for the tide's air | Crack the window with the existing cab control. His warning-stage `windows_drowned_air` exception lets the salt air lower the waterline; keeping it shut floods around the brake. | Pre-fix normal WASM at 1920x1080 showed the clue, window control, and waterline response; the Police-route ride paid $37 with the Old Key and Almanac progress, but showed RULES +1. Source tracing found rule 4 referenced the wrong guideline (1009 instead of the sealed-windows guideline 1002); the link is corrected. The rebuilt normal run reached his offer but ran out of time before the ride began, so post-fix live confirmation, wrong response, and checkpoint resume remain. |
| 11 Madame Zelda | Genuine psychic; hearing one warning can save the driver, but seeking more invites the future's toll | Every card shows a broken bridge; she names its blue marker before it appears and warns the shortcut runs into the river | Take the quiet scenic road around the bridge. The marker passes in the rain and her card shows the bridge underwater; the shortcut leads straight to black water. | Generic route-choice data implemented. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 encounter review pending. |
| 12 Frank the Pianist | Musician bound by a melody contract; playing along completes it | The door vibrates with silent chords; his fingers wait just short of the last note and he asks the driver to finish it | Leave the radio off. The chords lose their shape; playing the last chord signs over the rest of the shift. | Generic cab-action data implemented. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 review pending. |
| 13 Sister Agnes | Investigator whose blessing is genuine protection | The cab turns cold, but the small silver cross in her palm stays warm as she offers it above the dashboard | Let the cross touch the dash. Its light settles over the cabin and grants a protection charge; declining leaves the empty seat gathering something. | Normal WASM at 1920x1080 showed the cross cue and authored response; one ward appeared, and Police-route delivery paid $19 with Almanac progress and RULES +0. Wrong response and checkpoint resume remain. |
| 14 Detective Morrison | Living investigator; answers disclose the driver's night and other passengers | He asks what the last fare saw, then writes in a closed notebook without looking down | Keep your eyes on the road and give him no names. Answering makes dispatch echo his route and lowers driver trust, making later tells harder to notice; silence costs his patience instead. | Generic cab-action data implemented with an authored spoken-response detail and player-trust consequence. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 review pending. |
| 15 The Midnight Mayor | Ancient city ruler; commands the driver to break a survival rule and tries to take control | Traffic lights turn green under his gaze; he points at the headlight switch and claims the city's law | Keep the headlights on and your hands on the wheel. The signals turn red again and he releases the switch; obeying blacks out the street and ends the shift under his control. | Generic cab-action data implemented with an authored end-of-run consequence. Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 review pending. |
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
| Shared encounter system | Implemented | Every current roster entry has authored encounter data. Check/build, strict Clippy, roster/content, asset registry, source-size, and legacy checkpoint compatibility checks pass. A destination route encounter resolves after an intervening GPS guideline so its passenger response appears in the delivery ledger. Normal WASM checks at 1920x1080 delivered Chen, Marcus, Sarah, Hollow, and Agnes; Pete's waterline response was observed before the incorrect rule link was fixed, with live post-fix confirmation pending. Jake completed an unsafe Police-route fare because rain closed the intended shortcut; Tommy's cue and action appeared but time expired before outcome assessment. Wrong responses, duplicate resolution, and checkpoint resume remain unverified for most fares. |
| Mrs. Chen and Marcus Thompson | Generic data implementation complete | Current normal WASM runs at 1920x1080 delivered both fares with the intended responses: Chen's mirror action settled her and paid $25; Marcus's road response settled him and paid $16 with Almanac progress and RULES +0. Wrong responses and checkpoint resume remain. |
| Jake Morrison | Generic route-choice implementation complete | Normal WASM at 1920x1080 showed the destination cue. Heavy rain closed Normal and Shortcut; the Police-route ride completed for $7 with RULES +0 and one brink prevented, while the ledger showed his watch stopping at 2:17 and glass fogging. The intended shortcut response remains unverified. |
| Sarah Woods | Generic route-choice implementation complete | Focused content, release WASM, strict Clippy, asset registry, and source-size checks pass. Normal WASM cue, scenic choice, GPS guideline break, passenger response, almanac update, and delivery verified at 1920x1080. Wrong route and checkpoint resume remain; further resolution testing is limited to 1920x1080 by user direction. |
| Dr. Hollow | Generic cab-action implementation complete | Normal WASM cue, correct Stop Cab response, scenic route, Almanac update, $81 delivery, and zero rule penalties verified at 1920x1080. The wrong Keep Driving response was observed to leave him close to breaking; the later incorrect rule response ended the shift. Checkpoint resume and physical touch input remain unverified. |
| The Collector | Trade encounter implemented | Seeded normal-campaign run 20670 reached him at fare 14; at 1920x1080 the cue and trade offer appeared. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Incorrect trade and checkpoint resume remain unverified. |
| Tommy Sullivan | Data-driven mirror encounter implemented with warning-stage need | Normal WASM at 1920x1080 showed the clue and action; time expired before outcome assessment. Intended response needs a fresh run. |
| Elena Vasquez | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 encounter review pending. |
| Nurse Catherine | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Old Pete | Generic cab-action implementation complete | Pre-fix normal WASM at 1920x1080 showed the clue, window response, and Police-route delivery ($37, Old Key, Almanac progress), but the receipt showed RULES +1. Rule 4's relation to guideline 1009 was corrected to 1002, which owns his exception; the rebuilt run reached his offer but ran out of time before the ride began. Post-fix ride validation and wrong response remain pending. |
| Madame Zelda | Generic route-choice implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Frank the Pianist | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Sister Agnes | Generic cab-action implementation complete | Normal WASM at 1920x1080 showed the cross cue and response, ward charge, and Police-route delivery ($19) with Almanac progress and RULES +0. Wrong response and checkpoint resume remain. |
| Detective Morrison | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| The Midnight Mayor | Generic cab-action implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
| Death's Taxi Driver | Generic cab-action implementation complete; sixth-night selection unchanged | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Assisted live 1920x1080 check pending. |
| Mara Bell | Generic route-choice implementation complete | Passenger content, source-size, and asset-registry tests pass; strict Clippy, formatting, and release WASM build pass. Live 1920x1080 check pending. |
