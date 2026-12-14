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

An earlier 2026-12-14 follow-up did not add fare verification. Chrome
full-screen on the 1920x1080 desktop initially rendered a 1920x1080 canvas, but
after Start Shift opened the First Shift Tutorial the browser viewport and
canvas settled at 1920x1024. The run was stopped before entering the briefing,
honoring the user's 1920x1080-only gameplay-testing instruction. Two earlier
developer-assisted native bot runs also stopped before The Last Fare: the first
lost to a passenger meltdown on Night 2; the second, with all skills unlocked,
ran short of its Night 4 earnings/time quota. Death's forced fare and ending
were not reached in that follow-up.

A later unseeded normal WebAssembly campaign was played in Chrome with the game
canvas held at 1920x1080. Mrs. Chen's locket clue appeared before her mirror
choice; one glance settled her, the Scenic route carried her past the willows,
and delivery paid $52 while unlocking her backstory and Almanac progress.
Marcus Thompson followed in the same run: the doubled face appeared before the
choice, Keep Driving made the other face slip away and settled him, and the
Police route delivered him for $24 with RULES +0 and Almanac Lv. 1. The run
reached the waiting screen at 0:36 with $76 from these fares; no third fare or
Night 1 wrap-up was played. Every gameplay view and click was at 1920x1080.

A later fresh, unseeded normal WASM Night 1 run at 1920x1080 delivered four
fares: Mrs. Chen ($38, need -1, Almanac Lv. 2), Marcus Thompson ($26, need +25,
RULES +0), Sarah Woods ($15 after choosing Normal Route against her quiet-road
warning, need +42, passenger trust lost, RULES +0), and Jake Morrison ($8, need
+13, RULES +0, one brink prevented). The run was left at the passenger-waiting
screen with $90 and 0:07 remaining; no Night 1 wrap-up was played.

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
Later 1920x1080 normal WASM fares verified Elena's sealed-window exception,
Mara's quiet scenic route, Frank's refusal to complete the melody, and Madame
Zelda's safe road around the foretold bridge. Detective Morrison's two dialogue
branches also ran: answering let him name the previous passenger and destination
before dispatch echoed him; then the safe silence response delivered for $70,
need -1, Almanac Lv. 2, and RULES +0. The ordinary unseeded campaign showed the
Midnight Mayor's unsafe headlight command ending the shift. A seeded normal WASM
run at 1920x1080 verified his safe branch: Keep Driving left the headlights on,
the signals turned red, and he released the switch. Breaking Mayor's Decree
completed the Normal-route fare for $176 with need +13 and RULES +0; his Ornate
Ring trade was declined, and his backstory and Almanac entry unlocked.

A newer unseeded normal WASM run at 1920x1080 continued through Nurse Catherine.
At the hospital pickup, Stop Cab beneath the streetlamp left the driver's wrist
out of reach; Catherine steadied her breathing and put away the stethoscope.
Scenic delivered her to the Abandoned Hospital. Her Holy Water Vial offer,
seeking Prayer Beads, was declined. Between the pre-ride totals ($127, 36% fuel,
2:35) and the post-delivery totals ($215, 23% fuel, 1:41), earnings rose by $88.
The individual need and RULES ledger was not retained, so this run does not
resolve the conflicting prior Catherine results. An Old Pete request then
appeared with 48 minutes left; his Police pickup route required 53, and the
shift closed before that fare completed. Night 1 survived with $265 total
earnings, four completed rides, a $50 survival bonus, score 401, $132 banked,
and 14 lore. This is a natural campaign clear of Night 1, not a full campaign
clear.

The Night 1 seeded campaign exposed a regression where Death could enter the
ordinary fare draw. The draw and related-passenger pool now filter him out while
leaving the authored roster intact for the forced Last Fare selection. After
rebuilding the release WASM, 11 ordinary fare offers in the seeded campaign
contained no Death. A live sixth-night Last Fare and ending check remains
pending. Other mistaken responses, duplicate resolution, and passenger-specific
checkpoint resumes remain open as recorded below; Pete's sealed-window
exception and the Mayor's intended branch also need focused live checks.

The current-source assisted endgame check used disposable bot-fresh-stats runs
with all 26 skills and Almanac Lv. 3 for all passengers. Seeds 1 and 3 both
cleared Nights 1-4 but failed the Night 5 time/earnings quota before Death's
forced fare: seed 1 ended at $353/$360 with 41% fuel and 3 minutes remaining;
seed 3 ended at $213/$360 with 36% fuel and no time. These were two focused
attempts; the same setup was not retried. The older August 2026 campaign matrix
predates the current Death encounter source and does not verify this ending.
Those earlier runs did not verify Death's forced Last Fare or ending; the later
assisted browser check below now covers both.

The gate audit found a first-run deadlock: it required Death at Almanac Lv.3,
but his unknown dossier offers no study action and the Last Fare is the only
way to encounter him. The gate now checks mastery of the 16 ordinary
passengers, leaving Death as the forced sixth-night fare. A focused data
integrity test verifies that Death can remain unknown when the gate opens and
that any ordinary passenger below Lv.3 keeps it closed. The regression test,
strict Clippy, source-size and asset-registry checks, and release WASM build
pass; a live sixth-night fare and ending remain unverified.

Before this gate correction, a normal seeded WASM campaign 20801 at 1920x1080
survived Night 1:
five fares earned $198, the $50 survival bonus brought the shift total to $248,
and $124 was banked before Night 2. That night delivered Sarah ($45), Sister
Agnes ($30), Marcus ($32), Elena ($51), and Pete ($25). After a $42 full refuel,
the sixth accepted fare's 54-minute Shortcut pickup left 11 minutes; the run
ended at Mrs. Chen's next leg with "could not make the next leg." The result
was five completed rides, $141 earnings, $70 banked, 14 lore, and score 191.
This normal campaign reached Night 2 only and did not verify Death's gate or
ending.

## 2026-12-15 live follow-up

The newer browser checks supersede older statements that Death's fare and ending
were unverified. A direct assisted sixth-night WASM check at 1920x1080 reached
Death only after developer setup marked the 16 ordinary fares mastered. His
offer used Crossroads to End of Line, with the unfogged side window, stopped
meter, and offer to let the driver rest. Trading places ended the shift in a
Death-authored Game Over. Keeping both hands on the wheel and declining the
Blood Vial offer delivered Death for $5 with need -6, RULES +0, and Steady Road
4 prevented; the true ending, THE LAST FARE, said the driver had taken Death to
his own door and dawn belonged to them. Exiting to menu, reloading, and resuming
while the choice was pending preserved the prompt. This was an assisted gate
check, not an earned full campaign to Night 6.

A separate assisted seeded 20801 WASM campaign was played through its normal
night and fare screens at 1920x1080. The setup supplied all skills and Almanac
Lv. 3 for the 16 ordinary passengers while leaving Death unknown, then began at
Night 1. Nights 1 and 2 were survived. Night 3 completed fares for Sarah Woods,
Nurse Catherine, Tommy Sullivan, Mrs. Chen, Dr. Hollow, Detective Morrison,
and Madame Zelda. Zelda's moving-cockpit sequence, The Shortcut's Toll, offered
a Perceptive response; her second beat warned that the shortcut led into the
river. Taking the quiet scenic road completed her fare for $104, need +3, and
RULES +0; her card showed the bridge underwater. The campaign then accepted
Frank the Pianist. Playing his requested final chord produced his authored Game
Over: Frank left with the song and the rest of the shift. This run stopped in
Night 3 and did not complete an earned natural-progression campaign.

In that same assisted Night 3, Sarah's unlisted-detour fare completed for $44,
need +12, and RULES +0 after Wilderness Survival and a Shortcut choice, but
its final text said the GPS took the lit main road and the figure paced her
window. The displayed story and recorded Shortcut do not agree; this remains
an unresolved authored outcome. All gameplay screens in this follow-up were
held at exactly 1920x1080. The temporary F9 debug setup was removed after the
check.

A fresh unseeded normal WASM run was then played at 1920x1080 on an isolated
origin. Mrs. Chen's one-glance response completed for $57 with her backstory;
Marcus's Keep Driving response made the second face slip away and completed for
$27 with RULES +0; Old Pete's cracked-window response lowered the waterline,
then Keep All Windows Sealed was followed for the scenic destination, completing
for $35 with RULES +0 and Almanac Lv. 1; Tommy Sullivan's brief eye contact
restored his reflection and completed for $16 with RULES +0. Three 25% fuel buys
left $99 after four completed fares. Detective Morrison appeared with only five
minutes remaining; the shift ended at the next-leg time gate before delivery.
No rule violations occurred. This was a natural Night 1 run, not a full campaign
to Death. Old Pete's live card showed a young woman despite his authored
fisherman identity and the matching old-fisherman prompt in
`assets/image_prompts.json`; his request also said "despite no rain" during
Rain. Both source mismatches are corrected below. After the release WASM build,
a 1920x1080 browser replay at the isolated origin still rendered the old
portrait and wording. No publish or preview deployment was performed.

A later fresh unseeded normal WASM campaign at 1920x1080 completed four Night 1
rides: Mrs. Chen, Marcus Thompson, Old Pete, and Nurse Catherine. The Night 1
survival screen recorded $203 total earnings, four rides, a $50 survival bonus,
score 263, $101 banked, and Lore 12. After moving normally into Night 2 under
snow, Old Pete's corrected fisherman portrait, seawater description, and
window-crank cue rendered in the embedded browser build. Normal and Shortcut
were closed; Police routes carried him to pickup and Riverside Cemetery.
Cracking the window let salt air roll in and lowered the waterline. Breaking the
active Keep All Windows Sealed guideline at his later cue left RULES +0; the
driver declined the Forgotten Wallet trade (Pete wanted an Ancient Coin) and
completed the fare for $32, fuel -20, time -151m, need +10, with the Old Key
reward and backstory unlock. Night 2 remained in progress with 329 minutes.
The next fare accepted Elena Vasquez on the same snowy night. Her smoke clue
appeared before the cab action; cracking the window cleared it and let her
breathe. At the later 30-second Keep All Windows Sealed warning, her panic tell
preceded Break Guideline. Police delivery completed for $18 with fuel -16,
time -98m, need 0, RULES +0, Burning Coal, and her backstory unlocked. The normal
run continued with 231 minutes left; it has not reached Death.

The same normal Night 2 WASM campaign continued at 1920x1080 with Jake
Morrison. The rhythmic engine knock appeared on his way to the Industrial
Warehouse; nursing the throttle through Severe Potholes kept the ride moving.
Bridge maintenance had closed Normal and Shortcut, so Police reached pickup and
Scenic delivered the fare. Jake's skipping-watch/red-paper-meal cue and the
30-second Never Take Unscheduled Shortcuts decision appeared. Breaking the
guideline at his warning-stage tell earned its exception response with
RULES +0, but the unavailable Shortcut meant the passenger route encounter
resolved on its default branch. The ride paid $52 with fuel -24, time -103m,
need +11, Velvet Cloak Scrap, and Jake's backstory unlocked. The completion
receipt also described the main road while its final-leg ledger said Scenic;
this run does not verify the authored service-lane response.

Mrs. Chen reappeared on that same natural Night 2 WASM campaign at Almanac
Lv. 2. Her fingers tightened around the locket; the photograph question and
one-glance choice appeared, and the locket showed two girls beneath the
willows. Scenic was unaffordable with 60 minutes remaining, so Police delivered
her to Riverside Cemetery for $24, fuel -20, time -124m, need +2, and RULES +0.
The result repeated the unlocked-backstory notice. The campaign stood at $114
and four minutes, below the cash-out quota; its inventory offered no time
recovery, so Dr. Hollow's pending fare had no affordable route. Night 3 and an
earned Death campaign remain unverified.

A second fresh, unseeded normal WASM campaign on the isolated origin also stayed
at 1920x1080. Mrs. Chen completed for $50, Marcus Thompson for $18, and Jake
Morrison for $9; each receipt showed RULES +0. Jake's figure-at-the-crossroads
event and hunger cue appeared, but the safer Police route was taken because
flash flooding closed the hinted shortcut; his receipt recorded lost passenger
trust through an incorrect reading. Old Pete appeared with his mismatched
portrait and rain-dependent description. The Police pickup route consumed 69
minutes, leaving 12; the shift ended at the next-leg time gate before his fare
could be delivered. Game Over recorded $63, three rides, score 93, $31 banked,
and Lore 7. This was another incomplete Night 1 attempt, not a natural campaign
to Death.

The Sarah route fallback was rewritten to describe the figure keeping pace on
any route other than the quiet Scenic road, without claiming the GPS chose a
main-road detour. Rebuilt normal seeded WASM at 1920x1080 showed her clue before
the route decision; choosing Police instead of Scenic kept the figure beside
the cab, and the corrected response completed the fare for $22 with RULES +0.

In the same fresh seeded normal WASM campaign 20801, Elena's smoke clue appeared
before the cab-action decision. Keeping the windows shut left the glass clouded
and her knocking following a fire bell. The next Keep All Windows Sealed warning
said she was at the brink. Elena still completed the scenic fare for $32, need
+26, RULES +0, with one brink prevented; her backstory unlocked and Faded
Photograph was received through a trade. This wrong response was observed at
1920x1080; no alternate display size was tested.

Continuing a fresh unseeded Night 1 run at 1920x1080, Nurse Catherine's
streetlamp distress cue preceded Stop Cab. Her breathing steadied and she put
the stethoscope away; Scenic delivery completed for $69 with fuel -32,
time -122m, need +6, RULES +1, and one ward prevented. This confirms the clue,
response, and delivery in a normal campaign, but the receipt conflicts with the
separate seeded stop-exception fare that showed RULES +0. The source of that
rule difference remains under investigation; this replay does not establish a
penalty-free stop. No save-resume or duplicate-resolution check was made.

The shared Follow GPS consequence was changed to “The GPS updates the next turn
as the cab rolls on.” The old line had implied that following navigation made
back roads safe, even when the chosen route was unsafe for the passenger. Focused
content and asset checks, strict Clippy, and release WASM packaging passed after
the copy change. The continuing normal WASM run reached Elena on the Scenic leg
with two minutes left; the smoke clue appeared, and selecting Keep Driving ended
at the next-leg time gate before a response or delivery. The screenshot measured
1920x854, so this is excluded from the user's 1920x1080-only gameplay
verification. The run did not reach Sarah's Follow GPS receipt, so the updated
guideline copy still needs a live receipt check at 1920x1080.

The browser tab is preserved at a fresh Night 1 briefing. Its fullscreen view
still measures 1920x854, and native Chrome inspection reports the window
minimized, including after launching Chrome. The in-app browser's loading view
measured 1265x712 and was closed without starting gameplay. No further gameplay
was tested. Resume browser validation when the viewport can be set and confirmed
at 1920x1080. A static audit confirms 17 unique passenger IDs and 17 encounter
payloads, each with an authored cue and response pair; runtime dispatch selects
the authored encounter kind.

The undersized normal run also showed Jake's hunger cue under Rain with Normal
and Shortcut closed. The Police-route receipt said “The main road keeps the
rule,” which did not match the selected route. His wrong-route response now
describes the alley slipping behind the cab and his hunger worsening without
naming the road. This copy correction is not live-verified at 1920x1080; the
observation came from the excluded 1920x854 run.

A later fresh natural Night 1 WASM campaign at 1920x1080 repeated Mrs. Chen's
fare at Almanac Lv. 2. Her locket question appeared before the one-glance
choice; looking once revealed two girls beneath the willows and settled her.
Scenic pickup and delivery completed for $44, fuel -18, time -100m, need -1,
and RULES +0. The receipt listed an Old Locket while also saying she set the
offered Old Key aside because it was not what she came for; the backstory
unlocked notice appeared again. This records the repeat response, but the
trade/item receipt and duplicate progression still need investigation.

The same natural Night 1 campaign then delivered Marcus Thompson at Almanac
Lv. 2. Flash flooding closed Normal and Shortcut to Forest Road, so Police
reached pickup. His doubled-face clue appeared before Keep Driving; the other
face slipped away and Marcus settled. Police delivery completed for $30,
fuel -17, time -84m, need +18, RULES +0, and an Old Key. The campaign remained
in progress at 4:56 with $65 gross earnings after a $9 full-tank purchase;
Marcus's wrong branch and a later shift wrap-up remain unverified.

The same natural Night 1 campaign later delivered Frank the Pianist. His silent
chord clue appeared in the moving cab before Keep Driving; the chords lost
shape and his hands rested. At the Play No Music warning, Follow Guideline kept
the radio off. Scenic delivery to the Music Hall paid $48, fuel -22, time
-96m, need +14, and RULES +0, unlocking Almanac Lv. 1. This repeat confirms
both his authored encounter and silence-rule response in a natural fare.

The same natural Night 1 campaign then delivered Mara Bell. At the Figure at
the Crossroads event she advised that the long road was kind; taking the long
way cost eight minutes. Her keys rang while the cab was still, and a hotel
corridor appeared in the mirror. Scenic delivery made the keys fall still and
the corridor fold away. Trading an Old Key she wanted completed the fare for
$31, fuel -26, time -106m, need +5, and RULES +0, with Almanac Lv. 1. The run
remained below quota at $136 and 1:34; the next Dr. Hollow fare failed at its
time gate before the passenger could be delivered.

A new unseeded natural Night 1 replay in normal WASM at 1920x1080 delivered
Mrs. Chen again. One mirror glance revealed two girls beneath the willows and
settled her; Scenic pickup and delivery paid $48, fuel -18, time -100m, need
-1, RULES +0, reaching Almanac Lv. 3. Her Old Locket trade was declined. The
receipt repeated her backstory-unlock notice; the trade receipt and duplicate
progression effects remain under investigation.

Marcus Thompson followed in this new run at Almanac Lv. 2. The doubled face
appeared before the Keep Driving choice; it slipped away and he settled. Police
pickup and destination completed for $30, fuel -17, time -84m, need +30, and
RULES +0, with an Old Key. The shift remains in progress at 4:56 with $78
earnings and 65% fuel, without an early refuel.

Mara Bell followed as the third fare. During The Humming Starts event, leaving
her humming unanswered kept the radio off. Her keys then rang in the still cab
and the mirror showed a hotel corridor; the Scenic route folded it away. The
Old Key she wanted was offered and returned as an Old Key in the completion
receipt. The fare paid $49, fuel -22, time -88m, need +17, and RULES +0, and
unlocked her backstory. The shift continued at 3:28 with $127 earnings.

A fresh unseeded normal WASM campaign continued at exactly 1920x1080. Night 1
delivered Mrs. Chen ($52), Marcus Thompson ($30), Mara Bell ($69), and Elena
Vasquez ($27). Elena's smoke gathered inside the glass before the choice; keeping
the window shut clouded it and made her knocking follow a fire bell. Normal
delivery completed for need +38 and RULES +0, with Steady Road 4 prevented,
Almanac Lv. 2, and her backstory unlocked. The Night 1 screen recorded $228
total earnings, four rides, a $50 survival bonus, score 698, $114 banked, and
Lore 16. The four receipts total $178, with the bonus accounting for the
difference. An Old Pete encounter began after Elena, but the night-wrap screen
followed his window response without a separate fare receipt; whether that
encounter counted toward the shift remains unclear.

Night 2 began under a thunderstorm and Blood Moon. Dr. Hollow's monitor and
uncapped-syringe cue appeared in the moving cab. Keeping the cab moving made
the monitor match the engine and brought him close to breaking; following the
later Never Stop the Vehicle Mid-Ride guideline delivered him for $15, need
+42, RULES +0, with Incense Bundle received and Brink 1 prevented. After a $9
full-tank purchase, Jake Morrison's Humming Starts cue and red-paper meal
appeared. The radio stayed off and Normal was chosen for the destination, but
his need became uncontrollable before delivery. Game Over recorded $6 net
earnings, one completed ride, score 16, $3 banked, and Lore 5. Death was not
reached through natural progression in this run; the assisted sixth-night
verification above remains the only completed Death ending check. All gameplay
in this follow-up stayed at 1920x1080.

## Roster plan

Rows below preserve each passenger's authored identity, exception, and route
preferences and record implementation and live verification status. Every
passenger in the existing 17-person roster has a data-driven encounter.
Passenger IDs follow `assets/passengerData.json`; Death remains the special
sixth-night fare. The endgame gate requires mastery of the 16 ordinary
passengers. Death's almanac entry is unknown and cannot be studied until his
forced fare, so counting him in that gate would make it unreachable.

| ID and passenger | Identity / authored rule | Clue and cockpit decision | Intended response and danger | Implementation / verification |
| --- | --- | --- | --- | --- |
| 1 Mrs. Chen | Ghost; needs acknowledgement, low dashboard glare, and a gentle route | Locket photograph, searching glances in the rear-view mirror, and willow sign; look once or keep eyes on the road, then choose the scenic route | A brief glance settles her and reveals why she wants the willows. Repeatedly staring exposes the mirror truth; ignoring her lets loneliness turn hostile. | Generic implementation complete. Fresh normal WASM campaign at 1920x1080 reverified the locket cue before the mirror choice; one mirror use revealed two girls beneath the willows and settled her. Rain closed Normal and Shortcut; Scenic pickup and destination completed for $47, need +11, RULES +0, with backstory and Almanac Lv. 2. Earlier successful fares paid $49 and $52; her pickup-route choice survived exit, reload, and resume. Wrong branch also played: Keep Driving snapped the locket shut, she said the driver had passed her that night too, and her face faded from the glass. A natural Night 2 duplicate at Almanac Lv. 2 repeated the locket cue; one glance again showed two girls beneath the willows and delivered to Riverside Cemetery for $24, need +2, RULES +0. The result repeated the unlocked-backstory notice, so duplicate progression and story-deduplication effects need investigation. A later natural Night 1 fare at Almanac Lv. 2 again showed the locket cue and one-glance response; Scenic pickup and delivery paid $44 with need -1, RULES +0. The receipt listed an Old Locket while saying she set the offered Old Key aside, and the backstory unlocked notice repeated. Trade/item receipt and duplicate progression remain under investigation. A fresh natural Night 1 replay again showed the cue and two-girl response; Scenic pickup and delivery paid $48, need -1, RULES +0, and reached Almanac Lv. 3. The Old Locket trade was declined, but the backstory-unlock notice repeated. The repeat notice came from an already-known story being reported as a fresh unlock; that path now returns false and has a focused regression check. The item/trade receipt distinction remains under investigation. |
| 2 Jake Morrison | Hungry vampire/undead worker; never take an unscheduled shortcut; never accept his food | His watch skips whole minutes as he holds out a red-paper meal and asks to reach the blood bank; use the service lane only when his warning tell is clear | Refuse the meal. The live time-critical exception makes a warned shortcut safe; delay worsens his hunger. | Generic route-choice data complete. Seeded normal WASM 20801 showed his meter event, then watch and meal cue, warning tell, Shortcut, and safe break of Never Take Unscheduled Shortcuts; delivery paid $34 with RULES +0, Ancient Coin, and Almanac progress. In the natural Night 2 WASM at 1920x1080, bridge maintenance closed Normal and Shortcut, so Scenic was chosen for delivery after the warning-stage guideline exception. The exception rewarded correctly with RULES +0, but the passenger route encounter took its default branch; $52, fuel -24, time -103m, need +11, Velvet Cloak Scrap, backstory unlock. The receipt said “main road” while the ledger recorded Scenic, so the authored safe service-lane response remains unverified in the current live build. Wrong branch under an available Shortcut, duplicate resolution, and checkpoint resume remain unverified. The latest natural Night 2 run saw The Humming Starts, then his red-paper meal and skipping-watch clue. Route Restriction was active; Normal was chosen, and his need became uncontrollable before delivery. Focused route-service coverage now proves that the safe Shortcut resolves Jake's authored passenger response even when Route Restriction separately records its rule violation. The rule penalty remains. Browser replay of that combination, an unsafe branch under an available Shortcut, duplicate resolution, and checkpoint resume remain unverified. |
| 3 Sarah Woods | Hunted survivor; GPS roads and roadside figures are dangerous | A figure runs alongside the cab through the trees; Sarah turns the GPS face down and asks for the quiet road without stopping | Choose the quiet scenic route. Other routes leave the hunter close enough to keep pace; braking remains governed by the roadside-figure rule. | Generic route-choice data complete. Correct response verified in normal WASM at 1920x1080: her escort cue and quiet-road request led to the GPS break and the running figure falling out of the mirror; seed 20801 paid $22 with RULES +0 and one brink prevented, and a prior run paid $35. Wrong response also played in a fresh unseeded run: Normal Route sent the GPS onto the main road, the figure kept pace outside, Sarah folded against the door and passenger trust fell; she delivered for $15, need +42, RULES +0. After the assisted Shortcut receipt incorrectly described a forced main-road detour, the authored fallback was made route-neutral. Rebuilt normal seeded WASM at 1920x1080 then chose Police instead of Scenic: the figure kept pace, the corrected response appeared, and the fare completed for $22 with RULES +0. The shared Follow GPS receipt is now route-neutral in source; the rebuilt browser run did not reach that receipt. Duplicate resolution remains unverified. |
| 4 Dr. Hollow | Disgraced physician; a real physical crisis can make stopping safer, but his treatment is unsafe | The monitor in his medical bag falls out of rhythm with his breathing; gray sweat and shaking hands accompany his plea to stop, while he offers an uncapped syringe | Use Stop Cab under a streetlamp and leave the syringe untouched. The monitor steadies; driving on makes its beeps match the engine as his hand closes around the needle. | Generic cab action implemented. Fresh normal WASM verified at 1920x1080: the cue preceded the visible controls; Stop Cab settled him, left the syringe untouched, and completed the fare for $81 with Almanac unlocked and RULES +0. Keep Driving left him close to breaking; the subsequent wrong response to Never Stop Between Fares ended the shift as a misread. Checkpoint resume and physical touch input remain unverified. Further resolution testing is limited to 1920x1080 by user direction. A later natural Night 2 run chose Keep Driving at his monitor/syringe cue; the beeps slipped beneath the engine and matched it, leaving him close to breaking. Following Never Stop the Vehicle Mid-Ride later kept the cab moving and completed delivery for $15, need +42, RULES +0, with Incense Bundle received, Brink 1 prevented, and Almanac Lv. 1. |
| 5 The Collector | Artifact and soul trader; wants the driver's possessions | A paper tag on his case bears the driver's name backward; the ward reflects the seat with one possession missing, and he names what he wants | Refuse the exchange and keep the item. Accepting trades a possession for his offer; the response stays accurate even if the item was not on his wanted list. Wanted items retain their separate bonus, while an unwanted item is explicitly set aside. | Trade encounter data and authored-cue layout implemented. Seeded normal-campaign run 20670 reached him as fare 14; at 1920x1080 the clue preceded the offered Crystal Pendant and trade choices. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Trade response copy now matches both wanted and unwanted-item outcomes. Accepted trade, checkpoint resume, and response sound remain unverified at 1920x1080. |
| 6 Tommy Sullivan | Lost child; needs to be acknowledged | His shoes stop swinging; the mirror shows a reflection smaller than the seat as he asks why no one will look at him | Meet his eyes for one brief glance. His reflection fills the mirror and his voice steadies; keeping eyes on the road leaves a child counting alone. His childlike voice, school streets and empty-seat reflection distinguish him from Mrs. Chen. | Data-driven mirror encounter implemented with warning-stage need. Seeded normal WASM at 1920x1080 showed the shoes and undersized reflection; brief eye contact restored the mirror, steadied his voice, and completed for $14, need +5, Almanac progress, and RULES +0. Wrong response remains. |
| 7 Elena Vasquez | Singer who died in a fire; smoke memory makes sealed air dangerous | Smoke gathers on the inside of the glass as Elena claws at her collar and the window, pleading for air | Crack the window through the existing cab action. The warning-stage `windows_suffocation` exception makes the broken seal safe; the air clears and her need eases. Keeping it shut leaves the glass clouded and her knocking follows a fire bell. | Generic cab-action data complete. Normal seeded WASM at 1920x1080 verified the smoke clue, cracked-window response, safe warning-stage exception, cleared air, scenic delivery for $85, need -10, RULES +0, Withered Flowers, and Almanac progress. Seeded normal WASM 20801 also verified the wrong Keep Driving response: glass clouded, knocking followed a fire bell, then a brink warning; scenic delivery paid $32 with need +26, RULES +0, one brink prevented, backstory unlocked, and Faded Photograph received through a trade. Fresh natural Night 2 WASM at 1920x1080 verified the smoke clue and cab-action recovery under snow. Breaking the later Keep All Windows Sealed guideline at Elena's panic tell preserved RULES +0; Police delivery paid $18 with need 0 and Burning Coal, and unlocked her backstory. Save-resume and duplicate resolution remain unverified. A later natural Night 1 replay kept the window shut after the smoke cue; the glass clouded, fire-bell knocking followed, and Normal delivery paid $27 with need +38, RULES +0, Steady Road 4 prevented, and Almanac Lv. 2/backstory unlocked. |
| 8 Marcus Thompson | Hunted runner; his warning conflicts with the rule against conversation and unsafe shortcuts | He covers his eyes while a second face watches from the mirror; the roadside figure tries to make the driver slow | Keep the road in view, keep moving, and use a steady voice only when his panic reaches the warning stage. Looking up invites the pursuer; stopping lets it aboard. | Generic implementation complete. Fresh normal Night 1 campaign at 1920x1080: rain closed Normal and Shortcut to pickup; Police route to pickup preceded his doubled-face clue. Keeping eyes on the road made the other face slip away; Police delivered for $28, need +30, RULES +0, and Almanac Lv. 2. An unwanted exchange of Withered Flowers for his offered Old Key produced the explicit receipt that he set the flowers aside. Earlier normal WASM verified Keep Driving on $22 and $24 Police fares; seeded 20801 runs took Shortcut to pickup then Police to deliver for $27 and $28, need +23, RULES +0, with Almanac/backstory progress. Wrong branch also played: Look into the mirror made the reflection smile with the driver's teeth while Marcus clawed at the door. He still delivered for $21 with need +42, RULES +1, one brink prevented, and backstory unlocked. A later natural Night 1 fare at Almanac Lv. 2 showed the doubled face before Keep Driving; the other face slipped away and he settled. Flash flooding closed Normal and Shortcut; Police pickup and delivery paid $30, need +18, RULES +0, with an Old Key. The shift remained in progress. A fresh natural Night 1 replay again showed his doubled face; Keep Driving made it slip away, then Police delivered for $30, fuel -17, time -84m, need +30, RULES +0, with an Old Key. Duplicate resolution remains unverified. |
| 9 Nurse Catherine | Nurse carrying guilt; conversation can steady her and a real sickness needs a stop | Her clipboard shakes; her skin turns gray under a streetlamp as she says she needs to stop, then reaches for the stethoscope | Pull over beneath the streetlamp using Stop Cab. The warning-stage `stop_emergency_need` exception is authored to make the stop safe; keep your wrist away from her pulse check. Driving on leaves her rhythm following the turns. | Generic cab-action data implemented. Seeded normal WASM at 1920x1080 showed her clipboard, gray skin and cold sweat before the cab action; stopping beneath the streetlamp and keeping the wrist out of reach steadied her and put the stethoscope away. One seeded exception-backed fare delivered for $17 with RULES +0. A fresh normal fare repeated the cue and Stop Cab response, then Scenic delivery completed for $69, need +6, RULES +1, with one ward prevented. The differing rule ledger remains unexplained, so this repeat does not confirm a penalty-free exception. Another wrong Keep Driving response kept her gray, made the stethoscope tap the driver's wrist on each turn, and led to a need-overload game over before delivery. Save-resume and duplicate resolution remain unverified. |
| 10 Old Pete | Drowned fisherman; needs night air despite the sealed-window rule | Water runs from his boots across the carpet; his hand waits at the window crank as he asks for the tide's air | Crack the window with the existing cab control. His warning-stage `windows_drowned_air` exception lets the salt air lower the waterline; keeping it shut floods around the brake. | Pre-fix normal WASM at 1920x1080 showed the clue and window response; delivery paid $37 with the Old Key and Almanac progress, but showed RULES +1. Rule 4's reference was corrected from guideline 1009 to sealed-windows guideline 1002. Seeded normal WASM 20801 verified the post-fix response and $21 Police-route delivery with RULES +0, but Windows Sealed was not active. A later normal seeded 20801 fare at 1920x1080 showed the smoke distress under Keep All Windows Sealed; breaking the guideline let the cab admit salt air, lower the waterline, and complete for $25, need +2, RULES +0, preventing Steady Road 8. Fresh normal Night 1 WASM at exactly 1920x1080 reverified his boot-water and window cue in the moving cab; cracking the window settled him and sank the waterline, then Scenic delivery paid $35 with need +9, RULES +0, backstory and Almanac Lv. 1. Fresh natural Night 2 WASM at 1920x1080 verified the corrected fisherman portrait, seawater description, and window-crank cue in the embedded build. With Keep All Windows Sealed active, the cracked-window response and later guideline break lowered the waterline; Police delivery paid $32, need +10, RULES +0, with an Old Key and backstory unlock. Declining the Forgotten Wallet trade is verified; a wrong response, save-resume, and duplicate resolution remain unverified. |
| 11 Madame Zelda | Genuine psychic; hearing one warning can save the driver, but seeking more invites the future's toll | Every card shows a broken bridge; she names its blue marker before it appears and warns the shortcut runs into the river | Take the quiet scenic road around the bridge. The marker passes in the rain and her card shows the bridge underwater; unsafe routes let black water take the road ahead. | Generic route-choice implementation complete. Normal seeded WASM at 1920x1080 showed the detour and GPS mismatch, her bridge prediction, and the blue marker before it appeared. Took Scenic and obeyed Do Not Listen to Fortune Telling; crossed the marker and completed for $80 with RULES +0, Crystal Pendant, backstory unlock, and Almanac Lv. 1. A source audit found that the old wrong-branch response assumed Shortcut despite other unsafe routes; it now describes the marker and black water without naming a route. Wrong route, duplicate resolution, and checkpoint resume remain unverified at 1920x1080. |
| 12 Frank the Pianist | Musician bound by a melody contract; playing along completes it | The door vibrates with silent chords; his fingers wait just short of the last note and he asks the driver to finish it | Leave the radio off. The chords lose their shape; playing the last chord signs over the rest of the shift. | Generic cab-action implementation complete. Normal seeded WASM at 1920x1080 showed the silent-chord clue; kept driving and obeyed Play No Music. The chords lost shape and his hands rested; Music Hall delivery paid $25, need +6, RULES +0, Almanac Lv. 1. A later natural Night 1 fare showed the silent-chord cue before Keep Driving and the Play No Music warning; Follow Guideline kept the radio off, and Scenic delivery paid $48 with need +14, RULES +0, Almanac Lv. 1. Wrong response remains unverified. |
| 13 Sister Agnes | Investigator whose blessing is genuine protection | The cab turns cold, but the small silver cross in her palm stays warm as she offers it above the dashboard | Let the cross touch the dash. Its light settles over the cabin and grants a protection charge; declining leaves the empty seat gathering something. | Normal WASM at 1920x1080 showed the cross cue and authored response; one ward appeared, and Police-route delivery paid $19 with Almanac progress and RULES +0. A later normal seeded 20801 ride accepted the blessing, then broke Decline All Blessings and Charms at her urgent rosary clue; the light settled over the dashboard, Scenic delivery paid $30 with need +6 and RULES +0, and her backstory unlocked. Wrong response and checkpoint resume remain. |
| 14 Detective Morrison | Living investigator; answers disclose the driver's night and other passengers | He asks what the last fare saw, then writes in a closed notebook without looking down | Keep your eyes on the road and give him no names. Answering makes dispatch echo his route and lowers driver trust, making later tells harder to notice; silence costs his patience instead. | Generic cab-action data complete with authored spoken response and player-trust consequence. Seeded normal WASM at 1920x1080 verified answering: he named the previous passenger and destination and dispatch replied before the driver. The safe branch then kept the secret through his probe and delivered for $70, need -1, Almanac Lv. 2, RULES +0. A further normal seeded 20801 ride at 1920x1080 chose silence through the follow-up Do Not Answer Probing Questions decision, declined his Crumpled Note trade, and completed for $55, need +3, Almanac Lv. 1, RULES +0. Trust change magnitude and later effects remain unverified. |
| 15 The Midnight Mayor | Ancient city ruler; commands the driver to break a survival rule and tries to take control | Traffic lights turn green under his gaze; he points at the headlight switch and claims the city's law | Keep the headlights on and your hands on the wheel. The signals turn red again and he releases the switch; obeying blacks out the street and ends the shift under his control. | Generic cab-action implementation complete. Normal WASM at 1920x1080 verified the unsafe response: switching the lights off blacked out the signals, turned the wheel, and ended the shift under his control. Seeded normal WASM at 1920x1080 verified Keep Driving followed by Break Mayor's Decree: lights stayed on, signals turned red, and he released the switch. The Normal-route fare paid $176 with need +13 and RULES +0; declining his Ornate Ring trade kept the driver's items, and backstory/Almanac Lv. 1 unlocked. |
| 16 Death's Taxi Driver | Reaper and the true ending of the sixth night; offers to trade places | His side of the glass never fogs, the meter has not moved in three blocks, and he gently offers the driver rest | Keep both hands on your wheel and deliver him to the End of the Line. Accepting ends the shift in Death's hands; the encounter is authored only on his existing sixth-night fare and does not change its role. | Generic cab-action implementation complete. His ID remains in the authored roster and Last Fare force-pick; ordinary and related-passenger pools exclude him. The corrected gate requires all 16 ordinary passenger entries at Lv.3 because Death cannot be studied before his fare. Assisted direct WASM check at 1920x1080 verified the clue, wrong trade-places Game Over, safe $5 delivery (need -6, RULES +0, Steady Road 4 prevented), THE LAST FARE true ending, and save/resume while his choice was pending. Seeded assisted campaign survived Nights 1-2 but ended in Night 3 at Frank's wrong chord response; no earned natural-progression run to Night 6 was completed. |
| 17 Mara Bell | Bellhop who died waiting; the hotel follows sound and room numbers | Her keys ring while the cab is still; the mirror shows a hotel corridor and she points toward the long, quiet street without speaking | Take the scenic road. The keys fall still and the corridor folds back into the mirror; other routes make the road fold and the hotel open behind the cab. | Generic route-choice implementation complete. Normal seeded WASM at 1920x1080 showed the keys and hotel-corridor clue; chose Scenic and the receipt showed the keys fell still and corridor folded away. Delivery paid $52, need +18, RULES +0, Almanac Lv. 1. A source review found the wrong-route text assumed Shortcut even though all non-Scenic routes use that branch; it now describes the road folding without naming a route. A later natural Night 1 fare showed the crossroads warning, keys, and mirror corridor; Scenic delivery folded the corridor away. The wanted Old Key trade succeeded, and the fare paid $31, need +5, RULES +0, Almanac Lv. 1. A fresh natural Night 1 replay triggered The Humming Starts, kept the radio off, then used Scenic after the keys and mirror corridor appeared. The corridor folded away; Mara's wanted Old Key was traded for the Old Key shown in the receipt. Delivery paid $49, fuel -22, time -88m, need +17, RULES +0, and unlocked her backstory. Wrong route, duplicate resolution, and checkpoint resume remain unverified at 1920x1080. |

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
| Shared encounter system | Implemented | A live JSON roster audit found 17/17 passenger entries have authored encounter payloads; encounter dispatch uses the authored kind. The corrected sixth-night gate checks all 16 ordinary passengers, with a data-integrity regression test proving Death's hidden almanac entry is not a prerequisite. Formatting, strict Clippy, source-size, asset registry, roster/content, and persistence checks pass; release WASM builds. Normal WASM at 1920x1080 verified a pickup-route checkpoint through exit, reload and resume, preserving the route choice and completing the same ride. Multiple passenger responses and outcomes are live-confirmed below. The normal draw excludes Death while the Last Fare force-pick remains intact in source. Assisted browser checks at 1920x1080 now verify Death's forced fare and true ending, including the wrong branch; a seeded assisted WASM campaign survived Nights 1-2 and ended on Night 3 at Frank's authored Game Over. Two fresh natural Night 1 runs ended after four and three completed fares; neither reached an earned Night 6. Wrong branches, duplicate resolution, and passenger-specific checkpoint states remain open for most fares. The latest fresh natural WASM run at 1920x1080 survived Night 1 and reached Night 2, where it ended at Jake Morrison's uncontrollable-need Game Over. No earned natural progression to Death was completed. |
| Mrs. Chen and Marcus Thompson | Generic data implementation complete | Normal WASM runs at 1920x1080 delivered both intended encounters: Chen's locket cue and mirror response, $49; Marcus's doubled-face cue and keep-driving response, $22, Almanac Lv. 2, RULES +0. The saved Chen pickup-route decision also survived exit, reload and resume. Two more seeded 20801 Marcus replays completed the Shortcut pickup, Keep Driving and Police destination path for $27 and $28, need +23, Almanac/backstory progress, and RULES +0. His incorrect mirror response produced a rule penalty in another run. Duplicate resolution remains unverified. |
| Jake Morrison | Generic route-choice implementation complete | Normal WASM 20801 at 1920x1080 verified the timed shortcut exception, guideline break, safe service-lane ledger, $34 fare, Ancient Coin, Almanac progress, and RULES +0. Another normal run showed rain closing Normal and Shortcut; the unsafe Police-route fare completed for $7 with one brink prevented. |
| Sarah Woods | Generic route-choice implementation complete | Normal WASM verified her escort cue, quiet-road request, GPS break, passenger response, Almanac progress and delivery at 1920x1080. Seed 20801 paid $22 with RULES +0 and one brink prevented; another normal run paid $35. A fresh unseeded run chose Normal Route after her quiet-road warning: the GPS took the main road, the figure kept pace outside the window, Sarah folded against the door, and passenger trust fell. She still delivered for $15 with need +42 and RULES +0. Duplicate resolution remains unverified. |
| Dr. Hollow | Generic cab-action implementation complete | Normal WASM cue, correct Stop Cab response, scenic route, Almanac update, $81 delivery, and zero rule penalties verified at 1920x1080. The wrong Keep Driving response was observed to leave him close to breaking; the later incorrect rule response ended the shift. Checkpoint resume and physical touch input remain unverified. |
| The Collector | Trade encounter implemented | Seeded normal-campaign run 20670 reached him at fare 14; at 1920x1080 the cue and trade offer appeared. Declining kept the Rune Stone, completed the fare for $55, unlocked Almanac Lv. 1, and recorded RULES +0. Incorrect trade and checkpoint resume remain unverified. |
| Tommy Sullivan | Data-driven mirror encounter implemented with warning-stage need | Seeded normal WASM at 1920x1080 showed the shoes and undersized reflection cue; intended brief eye contact restored the mirror and steadied him. Police-route delivery paid $14, advanced the Almanac, and recorded RULES +0. A fresh unseeded fare repeated the brief eye-contact response and completed for $16 with RULES +0. Wrong response remains. |
| Elena Vasquez | Generic cab-action implementation complete | Normal seeded WASM at 1920x1080 verified the smoke clue and cracked-window exception; delivered for $85 with need -10, RULES +0, Withered Flowers, and Almanac progress. A seeded 20801 run kept the windows shut after the smoke cue: Elena's glass clouded and fire-bell knocking followed; she later reached the brink warning, but completed for $32, need +26, RULES +0, with one brink prevented and Faded Photograph received through a trade. Fresh natural Night 2 WASM verified the intended clue/action and later panic-stage exception under Keep All Windows Sealed; delivered for $18, need 0, RULES +0, Burning Coal, and backstory unlock. Save-resume and duplicate resolution remain unverified. |
| Nurse Catherine | Generic cab-action implementation complete | Seeded normal WASM at 1920x1080 verified the streetlamp stop and safe wrist distance; one exception-backed delivery paid $17 with RULES +0. A fresh unseeded normal ride at 1920x1080 repeated the distress clue and Stop Cab response, then delivered for $69, need +6, RULES +1, with one ward prevented. The latest natural WASM run repeated Stop Cab at the streetlamp, steadied Catherine, delivered Scenic to Abandoned Hospital, and declined the Holy Water Vial trade; aggregate earnings increased by $88, but its individual need/RULES ledger was not retained. The conflicting ledger remains unresolved. Keeping driving after the cue left her gray, made the stethoscope tap the driver's wrist on each turn, and led to a need-overload game over before delivery. |
| Old Pete | Generic cab-action implementation complete | The pre-fix fare paid $37 with RULES +1. Rule 4 was corrected from guideline 1009 to sealed-windows guideline 1002. Seeded normal WASM 20801 verified the post-fix response for $21 with RULES +0. A later seeded 20801 ride at 1920x1080 exercised the exception with Keep All Windows Sealed active: breaking the rule during his smoke distress lowered the waterline and delivered for $25, need +2, RULES +0, preventing Steady Road 8. A fresh unseeded fare showed his cracked-window response, then followed Keep All Windows Sealed and delivered for $35 with RULES +0 and Almanac Lv. 1. Wrong response remains unverified. Two later natural runs exposed that `assets/passengers/10.png` showed a young woman and that the request said "despite no rain" during Rain. The checkout now contains the drowned-fisherman portrait and seawater-based description/cue; JSON parsing, focused content/asset checks, and release WASM build pass. A 1920x1080 browser replay after the build still served the old portrait and copy from the isolated origin, so visual verification of the rebuilt checkout remains blocked; no publish or deployment was performed. |
| Madame Zelda | Generic route-choice implementation complete | Normal seeded WASM at 1920x1080 verified her bridge prediction, Scenic response, and detour; $80 delivery, RULES +0, Crystal Pendant, backstory unlock, and Almanac Lv. 1. Wrong route remains. |
| Frank the Pianist | Generic cab-action implementation complete | Normal seeded WASM at 1920x1080 verified silence and Play No Music; Music Hall delivery paid $25 with need +6, RULES +0, and Almanac Lv. 1. Wrong response remains. |
| Sister Agnes | Generic cab-action implementation complete | Normal WASM at 1920x1080 showed the cross cue and response, ward charge, and Police-route delivery ($19) with Almanac progress and RULES +0. A later seeded 20801 ride accepted the blessing and broke Decline All Blessings and Charms at her rosary clue; Scenic delivery paid $30, need +6, RULES +0, and unlocked her backstory. Wrong response and checkpoint resume remain. |
| Detective Morrison | Generic cab-action implementation complete | Seeded normal WASM at 1920x1080 verified both dialogue branches in one ride: answering caused him to name the last passenger and destination before dispatch; silence completed for $70, need -1, Almanac Lv. 2, and RULES +0. A further seed 20801 ride kept names private through the follow-up rule decision and declined the note trade; $55 delivery, need +3, Almanac Lv. 1, RULES +0. The latest natural Night 1 run accepted his fare with five minutes remaining and then hit the next-leg time gate before delivery. Trust adjustment magnitude and later effects remain unverified. |
| The Midnight Mayor | Generic cab-action implementation complete | Normal WASM at 1920x1080 verified both branches. Unsafe headlight compliance ended the shift; seeded normal WASM chose Keep Driving, then Break Mayor's Decree, kept the lights on and delivered for $176 with need +13 and RULES +0. His trade was declined, and backstory/Almanac Lv. 1 unlocked. |
| Death's Taxi Driver | Generic cab-action implementation complete; sixth-night selection unchanged | Night 1 leak into ordinary draw was fixed and the rebuilt normal WASM showed no Death in 11 ordinary offers at 1920x1080. Current-source all-skills/almanac3 bot campaigns at seeds 1 and 3 failed the Night 5 time/earnings quota before the forced fare. A later direct assisted sixth-night WASM check at 1920x1080 verified the encounter and true ending; a separate seeded assisted campaign survived Nights 1-2 and ended in Night 3 at Frank's authored Game Over. No earned natural-progression campaign to Night 6 was completed. |
| Mara Bell | Generic route-choice implementation complete | Normal seeded WASM at 1920x1080 verified keys/corridor clue and Scenic response; $52 delivery, need +18, RULES +0, Almanac Lv. 1. Wrong route remains. |
