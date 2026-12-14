# Profitec GO drip tray with a scale

**Status (2026-11-28):** the assembly is in service and the cell is validated (owner, 2026-11-27). The reprinted tray and both reprinted grilles have been in service since the shot of 2026-11-28 at 14:51, their first. The owner validated two of their changes: the rails' tabs near the user, which the outer grille's edge notches drop over (decision 9), and the kerb rising to Z 45.0 without the TPU chimney sleeve (decision 8). On that shot the cell read the same as the kitchen scale at the end of the capture (19.7 g); it read +0.17 g that morning on the previous tray. It has weighed every shot since 2026-11-26 at 14:03, and the Acaia Lunar is no longer used. Against a kitchen scale reading to 0.1 g, the cell read +0.25 g at the end of the capture on 2026-11-26 at 15:01 (20.55 g against 20.3 g) and +0.08 g on 2026-11-27 at 10:22 (20.18 g against 20.1 g), both with the cup grille on its 1 mm neck and shortened to 92 along Y. A single stray reading can still show after the pump stops (20.67 g, among readings of 20.06 to 20.31 g, on 2026-11-27). Pump stopped, its noise is the NAU7802's own (0.03 g standard deviation per conversion); with the pump at 100 %, vibration raises it to 0.05 g. On the first shot, with the previous grille, the reading ran ahead in the last half second before the pump stopped, then dropped 10.5 g at once after it, consistent with the cup grille touching the outer grille. That has not recurred with the new grille. What remains is the grille's geometry, secondary: the cup grille turns easily and has to be set straight by hand, and it still sits fairly close to the outer grille on the machine side. Shots are logged in `journal-infusions.md`.

The scale has been mounted with the new 1 kg cell since 2026-11-25. From 0.5.16, `sensors` reads the NAU7802 at 40 SPS and publishes each conversion as STATUS_SCALE. The screen takes the weight from the cell when it sees it, from the Acaia Lunar otherwise, and stops searching for the Lunar while the cell is present. Zero and counts per gram are stored in the screen's NVS (1850.5 counts/g by default). Calibrate them from the diagnostic page: touch the "balance" tile, press "zéro (vide)" with the tray empty, then "100 g posés" with 100 g on it. Each step averages 2 s.

This document covers two revisions of the Profitec GO drip tray assembly. Both revisions share the same metal lower plate. Only the tray and grille differ.

Version 1 (all metal) is effectively a failed design, as Profitec acknowledged by replacing it: it rattles when the machine vibrates. Version 2 (molded plastic) is the improvement and the example to follow for a new drip tray. Version 1 is still useful because it is the unit available to measure. Its dimensions define the machine interfaces that any tray must fit: the base plate, the side walls and front lip, the mouth and the hole placement. They also give a reference volume.

The next phase adds a scale to the drip tray. Its design brief is in [Phase 2: drip tray scale](#phase-2-drip-tray-scale-design-brief).

## Shared lower plate

A 2 mm folded metal plate with a perforated floor (a centre hole and two rings of holes). It has three raised borders:

- **Side walls (left and right):** tall. The tray hangs from them by its shoulders.
- **Front lip (user side):** lower than the side walls but taller than the gap under the tray. The tray is tilted to get over it, and once the tray drops into place the lip locks it, so it can't slide out without being lifted.
- **Rear lip (machine side):** the lowest border. Its only role is to carry the screws that fix the plate to the machine.

## Version 1: full metal tray

- **Build:** 1 mm stainless steel sheet for the tray, bent and soldered (or similar). No CNC machining.
- **Shoulders:** they run along the left, right and front edges, but not at the mouth end. The side shoulders rest on top of the side walls, holding the tray's underside 15.5 mm above the plate.
- **Insertion:** the tray goes in at an angle, rear end first into the mouth, over the front lip. It then drops, and its front wall sits right behind the front lip, which locks it in place.
- **Stop:** the tray's rear end is stopped and held by plastic bumpers in the mouth (item 15 on the version 1 exploded diagram).
- **Centring:** the rear end (23 mm long) fits into the mouth, beneath the three-way valve's purge outlet, which is centred on the machine width. The 179 mm mouth leaves the 177 mm part of the tray inside it 1 mm of play per side; the full-width walls (0.5 per side) locate the tray, never the mouth. The shoulder returns come within about 1 mm of each side wall's outer face (2 mm in total), so they limit side play slightly more tightly.
- **Grille:** a metal grille with arrow marks and a round hole at the mouth end. It has half-circle lift cut-outs on its sides. It stands on the tray floor on its bent-down sides, and its top sits 0.5 mm above the shoulders.

On Profitec's version 1 exploded diagram, the grille is item 16, the tray item 17, the base plate item 18 and the plastic bumpers that stop the tray in the mouth item 15.

## Version 2: molded plastic tray

- **Build:** a black molded plastic tray.
- **Fit:** it slides over the same two side walls. The shape ends against the machine face with a deeper pocket that extends into the mouth, so it sits lower and closer to the metal base than version 1.
- **Anti-splash ball:** a molded ball sits directly beneath the release hole. It disperses the hot water coming down under pressure so it does not spray out around the tray.
- **Front:** the tray stands above the front lip instead of dropping behind it. Seen from the front, from bottom to top: the stainless lip, a band of the black tray's front face, then the grille's stainless skirt. The lip therefore does not lock it. From the photos, the tray seems to rest on the plate's floor, which would give it the friction that keeps it from sliding forward (owner's reading, 2026-11-17, not checked on a real tray).
- **Grille:** a simpler grille that matches a small ridge moulded into the plastic tray. It has a single square hole at the south-east corner, used to slide it out.

On Profitec's version 2 exploded diagram, the lower metal plate is item 7, the plastic tray item 15 and the grille item 16.

## Version 1 dimensions

Coordinates: X runs across the machine width (east-west), with 0 on the centre line in the tray and shoulder figures. Y is measured from the machine face (back of the plate), increasing toward the user; the mouth is at negative Y. Heights are measured from the top (inside) surface of the plate.

### Base plate (shared, stays the same)

| Item | Value |
|---|---|
| Plate thickness | 2 mm: one folded sheet, so the floor, the side walls and the lips are all 2 mm (owner, 2026-11-16; earlier figures were 3 mm for the floor and 1.5 mm for the walls) |
| Inner width between side walls | 193 mm (owner, 2026-11-16; earlier figures were 193.5 and, in August 2026, 192) |
| Outer width across side walls | 197 mm (193 + 2 × 2) |
| Wall thickness | 2 mm |
| Overall length (machine face to front of the front lip) | 143 mm |
| Inner length (between rear and front lips) | 140 mm |
| Side wall height | 47 mm |
| Front lip height | 17 mm (1.5 mm above the tray's underside: it locks the tray) |
| Rear lip height (screws only) | 12 mm |

### Hole placement in the base plate

The holes show where the group head is. Most of the water ends up in this area.

| Item | Value |
|---|---|
| Centre hole | X = 97 mm (from the left inner wall), Y = 54 mm from the rear fold (55 from the machine face), 8 mm diameter, directly beneath the group head |
| Hole ring 1 | radius 20 mm, 6 holes, 8 mm diameter, first hole at −45° |
| Hole ring 2 | radius 35 mm, 12 holes, 8 mm diameter, holes at 0°, 90°, 180°, 270° (every 30°) |

The hole figures in this section were measured from the plate's rear fold, the inside of the sheet that folds up against the machine face. That fold lies 1 mm in front of the face (owner, 2026-11-18), so in the face's frame used from [Fixed interfaces](#fixed-interfaces) on, every Y here gains 1 mm: the centre hole is at Y = 55.

Angles are measured as seen from above with the user in front of the machine: 0° points right (east, +X), 90° points toward the machine face, and −45° points front-right, toward the user. A hole at angle θ sits at X = 97 + r·cos θ and Y = 54 − r·sin θ.

| Hole | Angle | X (mm) | Y from face (mm) |
|---|---|---|---|
| Centre | — | 97.00 | 54.00 |
| Ring 1 | −45° | 111.14 | 68.14 |
| Ring 1 | 15° | 116.32 | 48.82 |
| Ring 1 | 75° | 102.18 | 34.68 |
| Ring 1 | 135° | 82.86 | 39.86 |
| Ring 1 | 195° | 77.68 | 59.18 |
| Ring 1 | 255° | 91.82 | 73.32 |
| Ring 2 | 0° | 132.00 | 54.00 |
| Ring 2 | 30° | 127.31 | 36.50 |
| Ring 2 | 60° | 114.50 | 23.69 |
| Ring 2 | 90° | 97.00 | 19.00 |
| Ring 2 | 120° | 79.50 | 23.69 |
| Ring 2 | 150° | 66.69 | 36.50 |
| Ring 2 | 180° | 62.00 | 54.00 |
| Ring 2 | 210° | 66.69 | 71.50 |
| Ring 2 | 240° | 79.50 | 84.31 |
| Ring 2 | 270° | 97.00 | 89.00 |
| Ring 2 | 300° | 114.50 | 84.31 |
| Ring 2 | 330° | 127.31 | 71.50 |

The pattern has 19 holes in total (1 + 6 + 12), which matches the owner's photos. The closest pair of holes is 16.5 mm apart, centre to centre, leaving at least 8.5 mm of metal between holes. The pattern spans X = 58–136 mm and Y = 15–93 mm. The plate's centre line is at X = 96.5 mm, so the pattern is centred to within 0.5 mm. `scale_coupon` confirmed on 2026-11-16 that the plate holes sit where the parts put them: a strip laid between the side walls, with holes at X = 97 and 132, lines up with the centre hole and the 0° ring 2 hole. The version 1 figures further down (tray, shoulders, mouth clearances) were derived with the earlier widths and are kept as recorded.

### Mouth and tray extension

The mouth is where the release valve's water enters the tray. It stays the same between versions, and the tray must extend into it to capture that water. The mouth fit is also what centres the tray.

| Item | Value |
|---|---|
| Mouth depth (behind the machine face) | 32 mm, Y = −32 to Y = 0 |
| Tray extension into the mouth (no shoulders on this part) | 23 mm, from Y = −23 to Y = 0 |
| Tray stop | plastic bumpers at the back of the mouth (item 15 on the version 1 exploded diagram), press-fit in 4 mm holes and extending 8 mm. The 9 mm left behind the tray's rear end (32 − 23) leaves a 1 mm gap to the bumpers |
| Mouth drain grille | a slotted grille across the floor of the mouth, just behind the base plate's rear lip. It stops the mouth from acting as a tray when no tray is fitted: the water drains through it and ends up under the machine |
| Bumper positions | two 4 mm holes in the mouth's back wall, 33 mm in from each side of the mouth, i.e. 47 mm from the chassis' inner face (±56.5 mm from the centre line), 32 mm above the base plate floor. At that height the bumpers meet the tray's braces, under its rear slope. On the owner's machine, only the left bumper is fitted: the right one has been removed so its hole can take the scale cable |
| Tray fore-aft play | about 1 mm, between the bumpers (Y = −24) and the front lip's inner face (Y = 140) |
| Tray body over the plate | Y = 0 to 140 mm (163 mm outer length − 23 mm), ending right at the front lip's inner face |
| Mouth width | 179 mm measured (2026-11-18): across the mouth, 210 mm in all = 1.5 mm of sheet and a 14 mm return of the machine face on each side, plus the mouth; the 177 mm part of the tray inside it leaves 1 mm of clearance per side |
| Purge hole | the three-way solenoid valve's purge: at the end of the shot it releases the group's 9 bar through the outlet in a burst of a few tens of ms. A 5 × 9 mm silicone tube runs from the valve to a brass elbow: one leg is a barb for the tube, the other a G1/8 male thread bolted through the mouth's horizontal top, pointing straight down, so the water leaves through the brass fitting's bore, vertically, toward the tray (owner, 2026-11-18). Centre at Y ≈ −7, the owner's estimate from a photo of the mouth's top seen from inside the machine (2026-11-18), between the −4.85 assumed below and the replica's −9.5. The 9.7 mm is the thread's diameter (G1/8: 9.73), not the jet's; the bore is narrower. Centred in X; in Y, at the front edge of the mouth's top, against the machine face, so roughly Y = −9.7 to 0. The 23 mm tray extension catches it with about 13 mm to spare. The water falls about 34.5 mm, from the mouth's top (51 mm) to the tray's inside floor (16.5 mm) |
| Mouth height | top at 51 mm above the plate floor; 39 mm opening above the 12 mm rear lip (12–51 mm) |
| Tray body in the mouth | 15.5–47 mm above the plate (underside to top of the body wall): 3.5 mm clearance above the rear lip, 4 mm below the mouth's top |
| Perforated area offset from the grille's mouth edge | 26 mm |

The 7.5 mm of total vertical clearance in the mouth leaves room to tilt the tray: its front only needs to rise about 2 mm to clear the 17 mm front lip. Once the tray drops in, it is boxed in: about 1 mm of play fore and aft (bumpers and front lip), and about 1 mm per side (shoulder returns, with the mouth allowing 2 mm).

The purge outlet comes down through the mouth's top (the raised floor seen from inside the machine) at its front edge, centred on the machine width: the end of the three-way valve's brass elbow, fixed and pointing straight down. The water therefore falls vertically near Y = 0, over the front part of the tray's 23 mm extension.

Seen from the front, the mouth has a slotted drain grille on its floor, one bumper on each side of its back wall, and the base plate's rear lip with its two screws.

### Tray

| Item | Value |
|---|---|
| Sheet thickness | 1 mm |
| Body, inner | 172 (X) × 161 (Y) mm |
| Body, outer | 174 (X) × 163 (Y) mm |
| Opening between the shoulders' inner legs | 170 × 160 mm (172 − 2 × 1, 161 − 1) |
| Total, across shoulders | 210 mm in X (172 + 2 × (1 + 18)); 181 mm in Y (163 + 18) |
| Inside floor to top of shoulder | 31.5 mm |
| Inner depth (floor to underside of shoulder plate) | 30.5 mm |
| Outer height (underside to top of shoulder) | 32.5 mm |
| Underside above plate | 15.5 mm |
| Top of shoulder above plate | 48 mm (47 mm wall + 1 mm shoulder plate) |

#### Shoulder construction

The shoulders run along the left, right and front edges. The mouth end has none. Each one is a bent 1 mm plate:

1. It bends down 10 mm inside the tray, where it is soldered to the tray wall. These inner legs reduce the top opening from 172 × 161 mm to 170 × 160 mm.
2. It runs flat for 18 mm beyond the tray's outer wall. On the sides, this flat part rests on top of the base plate's side walls.
3. It bends down at the outer edge, 105 mm from the centre line. The leg's inner face is 104 mm from centre, 6 mm outside the side wall's outer face at 98 mm (half of the measured 196 mm).
4. A 6 mm return turns back inward at the bottom of the leg, ending 99 mm from centre. The two return tips are 210 − 2 × 6 = 198 mm apart, against the 196 mm base, leaving a 1 mm gap on each side (2 mm in total) with no contact. The returns limit side play and also act as a safety hem against cuts when carrying the tray.

The front shoulder extends from the front wall (Y = 140 mm) to Y = 158 mm, overhanging the front lip. The tray body has 9.75 mm of clearance to each side wall's inner face.

### Grille

| Item | Value |
|---|---|
| Size | 169 × 159 mm: 1 mm smaller than the 170 × 160 mm opening between the shoulders' inner legs |
| Sheet thickness | 1 mm |
| Height | 32 mm, standing on the tray floor; its top is 0.5 mm above the shoulder |
| Perforated area | 140 (X) × 120 (Y) mm, centred in X only |
| Perforated area offset from side edges | 14.5 mm |
| Perforated area offset from the mouth edge | 26 mm |
| Perforated area offset from the front edge | 13 mm (159 − 26 − 120) |
| Hole grid | 12 (X) × 11 (Y), 126 holes: the 2 holes next to the lift cut-outs and 4 at the front-right corner, where the "P" logo is, are omitted |
| Hole | 8.25 mm square |
| Hole gap | 3.6 mm (X), 2.6 mm (Y) |
| Hole pitch (centre to centre) | 11.85 mm (X), 10.85 mm (Y) |
| Grid span | 138.6 mm (X) × 116.75 mm (Y), centred in the 140 × 120 mm area (0.7 mm margin in X, 1.625 mm in Y) |
| Lift cut-outs | two half circles, r = 14 mm, on the east and west edges, centred on the middle row, 86 mm from the grille's mouth edge |

The gaps differ between X and Y (3.6 mm and 2.6 mm), as specified by the owner. With 8.25 mm squares, the 12 × 11 grid fits the 140 × 120 mm area in both directions.

Hole centres, measured from the area's south-west corner:

- X: 4.83, 16.68, 28.53, 40.38, 52.23, 64.08, 75.93, 87.78, 99.63, 111.48, 123.33, 135.18
- Y: 5.75, 16.60, 27.45, 38.30, 49.15, 60.00, 70.85, 81.70, 92.55, 103.40, 114.25

The middle row is at Y = 60.00, which lines up with the lift cut-outs. On that row, the outermost hole on each side is left out so that no hole sits too close to a cut-out.

#### STEP replica of the grille

A third-party STEP file is a replica of the version 1 grille, drawn flat (without the bent sides) to record where the holes are. Measured from the file:

| Item | Replica value |
|---|---|
| Plate | 169 × 158 mm, 1 mm thick |
| Holes | 8.5 mm squares on a 12 mm (X) × 11 mm (Y) pitch, so 3.5 mm and 2.5 mm gaps |
| Perforated span | 140.5 × 118.5 mm; 14 mm from the left edge, 14.5 mm from the right, 26 mm from the mouth edge and 13.5 mm from the front edge |
| Missing holes | the outer hole on each side of the middle row (beside the lift cut-outs) and 4 holes at the front-right corner (the "P" logo). The 2 holes just behind the logo are shortened to 8.0 mm |
| Lift cut-outs | Ø19 mm circles centred 6.5 mm in from each side edge, 85 mm from the mouth edge. Each cuts 16 mm into the plate and opens 13.9 mm along the edge |
| Purge hole | Ø15 mm, centred in X, 12 mm from the mouth edge |

The replica agrees with the owner's measurements to within a few tenths of a millimetre per hole. Over the full grid, the replica's spans are about 2 mm larger (140.5 × 118.5 mm against 138.6 × 116.75 mm). Measuring one full span with calipers, from the first hole's edge to the last hole's far edge, would settle which is right.

On the flat replica, each lift cut-out is a Ø19 mm circle. The owner measured r = 14 mm half circles on the real part, where the cut-out continues into the bent side, so the two may describe the same cut seen differently.

The purge hole's centre sits about 9.5 mm behind the machine face, assuming the grille's mouth edge is at Y ≈ −21.5. That suggests the purge outlet is slightly further back than the Y ≈ −4.85 centre assumed above.

### Tray capacity (reference)

| Item | Value |
|---|---|
| Gross cavity, full to the brim (172 × 161 × 30.5 mm) | 845 cm³ |
| Shoulders' inner legs | −4.5 cm³ |
| Grille side walls (1 mm sheet) | −20 cm³ |
| Net capacity, full to the brim | about 820 cm³ (0.82 L) |
| Net capacity, filled to 5 mm below the brim | about 687 cm³ (0.69 L) |

The 5 mm below-the-brim figure is the more realistic one to compare with version 2.

### Open points

None remain for the version 1 reference dimensions. Open points for the scale design are listed in its own section below. They matter for the version 2 tray, because the mouth fit is what centres it.

## Phase 2: drip tray scale (design brief)

The goal is a drip tray with a built-in scale, inspired by the La Marzocco design, so that a cup standing under the group head can be weighed while brewing. The parts are modelled with nurb in `print/parts/` (prefix `scale_`). This section describes the assembly and its constraints; the choices made on 2026-11-16 are under [Design decisions](#design-decisions-2026-11-16), and each part's card carries its own detail.

### Design direction: follow version 2, not version 1

- **Version 1** is a bent and soldered stainless box. Its metal-on-metal fit rattles, its full-height grille is heavy, and sheet metal limits the detail it can have. Do not copy its construction.
- **Version 2** is a molded plastic tray. It does not rattle, and molding allows small details: a ridge for the grille to rest on, an anti-splash ball under the purge hole and a deeper pocket in the mouth. That allows a lighter, simpler grille that lies on the ridge instead of standing on the floor.
- **Purge water:** version 2's molded ball under the purge hole is the preferred approach, because it is easier to clean than a chimney or hood. The third-party STL tray (see References) uses a hood instead.
- **Capacity:** the owner accepts a smaller water capacity than version 1's 0.69 L. That is the trade-off for an integrated scale.
- **The new tray** follows version 2: a plastic tray with molded details and grilles resting on ridges. Version 1's measurements are used only for the machine interfaces, listed under [Fixed interfaces](#fixed-interfaces).

### References

- La Marzocco drip tray with scales: the drip tray (1) and outer grille (2) have one opening per group. Each opening takes a rubber chimney grommet (3), a removable tower with magnets (4) and a separate cup grille (5). The scale modules (6) sit under the tray, one per group.
- La Marzocco scale module, exploded: the load cell (9) is mounted on a spacer (6), with a top block (5) and a top plate (2, 3) that receives the tower. The module also has an enclosure (10) and a PCB (17) on a bracket (19).
- Load cell: a 1 kg bar load cell, 12.7 × 12.7 × 75 mm, with four M4 through holes and four loose wires. The seller's drawing for this format gives hole spacings of 44 and 64 mm, centred on the 75 mm length: holes at 5.5, 15.5, 59.5 and 69.5 mm from one end. One end (holes at 5.5 and 15.5 mm) is the fixed end. The other end takes the load, in the direction of the arrow on its label. The same sheet gives 1.0 ± 0.1 mV/V, 1000 Ω and a 5 V recommended excitation, but neither the overload limits nor the deflection.
- Version 1 grille replica (STEP): a flat replica of the version 1 grille, giving exact hole positions. It is described under [STEP replica of the grille](#step-replica-of-the-grille).
- Third-party drip tray (STL): someone else's attempt at a tray. It is 192.5 mm wide, 169.3 mm deep and 49 mm tall overall, with a 2 mm floor and walls about 19 mm high. It sits directly on the base plate, which is not the approach wanted here, but it shows another way to handle the purge water:
  - A 6 mm thick shelf (Z = 13 to 19) reaches into the mouth, clearing the 12 mm rear lip by 1 mm.
  - On that shelf, a D-shaped hood (17 mm wide, 1 mm walls, about 30 mm long) rises to Z = 49, just 2 mm under the mouth's top, enclosing the purge outlet.
  - Inside the hood, a curved ramp catches the jet and turns it forward, down into the main tub. The water leaves under the hood's front wall, which stops at Z = 19.

  This works, but it is harder to clean than version 2's ball.

### Parts to design

All parts are printed: Bambu PETG Basic, except the soft parts in Bambu TPU 90A. A later version may have the two grilles cut from sheet metal (see decision 12).

| # | Part (`print/parts/`) | Material | Role |
|---|---|---|---|
| 1 | `scale_base` | PETG | One piece on the base plate floor: the raised pad that holds the load cell's fixed end, the landings for the overload stops, the bridge that limits upward travel, and the open-top box for the scale PCB. Its underside is flat. Screwed from below through three of the base plate's holes. |
| 1b | `scale_washer` (×3) | PETG | Stepped washer under the base plate: its collar fills an Ø8 hole and centres the M3 screw, and so `scale_base`. |
| 2 | `scale_lid` | PETG | Skirted lid of the PCB box. |
| 3 | `scale_adapter` | PETG | Bolted on the load cell's loaded end. Carries the seat and the weak magnets for the tower, and the two adjustable overload stop screws. |
| 4 | `scale_tower` | PETG | Carries the inner grille's load down through the tray window to the adapter. Weak magnets below, strong magnets above. |
| 5 | `scale_grille_inner` | PETG | Cup grille, 86 (X) × 92 (Y) mm, centred on the group head axis (97, 55); the rectangle only fits the right way round or turned half a turn. Solid over the tray's window kerb, rows of drain slots around it, a round drip ring underneath, two finger holes. |
| 6 | `scale_grille_outer` | PETG | Version 2 style: a flat plate lying on rails in the tray, with a cut-out for the inner grille, a purge opening, a pull hole at the south-east corner, drain slots, and a front wall that comes down in front of the tray's front wall to its underside and hides it. A notch in each side edge, level with the pull hole, drops over a tab on the tray's rail, so the grille cannot be pulled toward the user onto the cup grille. |
| 7 | `scale_tray` | PETG | Version 2 style. Hangs from the base plate's side walls by flanges bridged to skirts that hide the walls, and extends into the mouth. One flat floor at Z 20 over the scale, above the front lip, a round window for the tower in a kerb that rises above the highest water level, a 45° rear slope open underneath for the cable, a ridge on it under the purge outlet that splits the burst either side of the kerb, a brace from the bed under each bumper hole and a tower for the east bumper. Prints floor on the bed, without supports. |
| 8 | `scale_bumper` | TPU 90A | Hat over the tray's east tower, against the back of the mouth, in place of the machine's right bumper, whose hole now takes the cable. |
| 9 | `scale_catch_tray` | PETG | L-shaped tub standing loose on the base plate under the tray, west and south of the drain holes, 18 mm tall. It takes the tray's overflow (a tube open at Z 38 against the tray's west wall) and holds 161 cm³; past that its west leg's wall is lowered to 15 across a bottomless tower over the three westmost holes, so its own overflow drains under the machine instead of spreading toward `scale_base` (owner, 2026-11-20). Prints on the P2S. |
| 10 | `scale_assembly` | — | nurb assembly of all the parts on a model of the base plate and mouth, to check clearances. |

### How the assembly works

**Load path.** Cup → inner grille → strong magnets → tower → weak magnets → load cell's loaded end → load cell's fixed end → scale base → base plate. Nothing else may touch the load path. The tray, the gasket and the outer grille must all keep clear of the inner grille and the tower. Any contact or friction would carry part of the weight and make the reading wrong. The 1–2 mm gap between the grilles serves this purpose as well as preventing capillary bridging.

**Water path.** Drips fall on the inner grille and run off its skirt into the tray. The skirt overhangs the top of the tray's window kerb like an umbrella, so water does not run down the tower. The outer grille drains straight into the tray. The kerb is part of the tray and rises above the highest water level, keeping water away from the tower and the load cell without touching the tower. Two features keep water from forming a bridge between the grilles, which would carry part of the weight and spoil the reading:

- a 1–2 mm horizontal gap between the inner and outer grilles;
- the inner grille sitting 1–2 mm higher than the outer grille, as in the La Marzocco design.

**Removal and refitting.**

1. Lift the inner grille by its two finger holes. Because the grille-to-tower magnets are stronger than the tower-to-adapter magnets, the tower comes away with the grille. The weak bottom magnets keep the upward pull on the load cell below its limit.
2. Pull the tower off the grille by hand, to clean the grille.
3. Lift the outer grille straight off by its south-east hole: its notches come up off the rails' tabs.
4. Slide the tray toward the user, out of the mouth; its skirts run along the side walls and its floor passes over the front lip.

Refitting is the reverse. The tray window has to line up over the adapter so the tower can drop back onto its seat.

**Cable.** Four AWG 24 wires, about 15 cm, come from the combined board inside the machine through the right bumper hole (Ø4, in the mouth's back wall). They run down the gap behind the tray, over the rear lip in a saddle that is part of `scale_base`, east of the PCB box, then south along the box's east face and into the PCB box from below its lid's skirt. The wires get their ferrules after passing the hole and go into the PCB's screw terminal J1.

### Fixed interfaces

Coordinates for this section, in mm: X from the base plate's left inner wall face (the centre line is at X = 96.5); Y from the machine face, increasing toward the user (the mouth is at negative Y); Z from the top surface of the base plate floor. The plate's own figures (holes, and the scale base, box and cell that stand on it) were measured from its rear fold, 1 mm in front of the face: they are given here in the face's frame, so 1 mm more than as measured (`scale_tole_repli_y`).

| Interface | Value |
|---|---|
| Base plate floor | 193 (X) × 140 (Y) inside, 2 mm thick; 10 mm free space below it for screw heads |
| Base plate holes | Ø8 mm: centre hole at (97, 55); 6 holes on r = 20 starting at −45°; 12 holes on r = 35 every 30° (full table under [Hole placement in the base plate](#hole-placement-in-the-base-plate)) |
| Group head axis | X = 97, Y = 55 |
| Side walls | Z = 0 to 47, 2 mm thick, 197 mm across the outside, from the rear fold to Y = 144 (owner, 2026-11-18); a tray hangs from them |
| Front lip | Z = 0 to 17, folded past square toward the machine: its outer face runs from Y = 144 at the foot to 141 at the top, its top spans Y = 139 to 141 (owner, 2026-11-18). Nothing engages it: the tray's floor (Z 20) and the outer grille's front wall pass over it |
| Rear lip | Z = 0 to 12, against the machine face; its inside (the rear fold) is at Y = 1. Screws only |
| Mouth | X = 7 to 186 (179 wide, centred), Y = −32 to 0, opening Z = 12 to 51 |
| Purge hole | the three-way valve's purge, a burst at 9 bar for a few tens of ms at the end of the shot: a brass G1/8 elbow through the mouth's top (Z = 51), pointing straight down, centred in X, centre at Y ≈ −7 (estimate) (the thread's Ø9.7; the jet comes out of the narrower bore) |
| Mouth drain grille | the mouth's floor is slotted, so water drains under the machine when no tray is fitted |
| Left bumper | in the mouth's back wall (Y = −32) at X = 40, Z = 32, 8 mm proud: the tray's rear end can reach Y = −24 at most |
| Cable hole | the right bumper hole, Ø4, at X = 153, Z = 32 in the mouth's back wall |
| Group head footprint | the base plate's hole rosace: 78 mm across (ring radius 35 + hole radius 4), centred at (97, 55). The group head is centred on the tray in X but not in Y |
| Inner grille footprint | slightly larger than the rosace, centred at (97, 55). For example, a 100 mm square spans X = 47 to 147 and Y = 5 to 105, and a 90 mm square spans X = 52 to 142 and Y = 10 to 100 |
| Reference capacity | version 1 holds about 0.69 L when filled to 5 mm below the brim |

### Derived constraints and observations

1. **Load cell orientation.** The tower sits over the loaded end, so that end goes under the group head at (97, 55). The fixed end is then 55 mm away, and the cell's body spans the following area, depending on orientation:
   - Along X, fixed end to the right: the cell spans X = 87 to 162, and the fixed-end holes sit at X = 147 and 157, close to the cable hole.
   - Along X, fixed end to the left: the cell spans X = 32 to 107.
   - Along Y, fixed end toward the user: the cell spans Y = 45 to 120.
   - Toward the machine: not possible, because the fixed end would be in the mouth.
2. **Height under the tray.** The load cell is 12.7 mm tall before any mount. Version 1's underside is only 15.5 mm above the plate, and version 2 sits even lower. So the tray floor must be raised above the load cell, its tower adapter and the gasket's bottom lip.
3. **Insertion path.** The tray's floor (underside Z 20) stands above everything on the base plate: the scale (highest part 18.7), the front lip (17) and the rear lip (12). It slides straight in, tower off, and out the same way: nothing locks it toward the user (decision 9).
4. **Capacity.** The raised areas and the window's kerb both take volume, and the kerb's top caps the usable water level. A capacity below version 1's 0.69 L is accepted, but the design should still state its usable volume.
5. **Screws from below.** The base plate holes are Ø8 mm, and an M4 socket head is only 7 mm across, so it would pass through. Use washers of at least 12 mm, or larger heads, within the 10 mm under the plate. The base plate's own two rear screws come horizontally out of the rear lip: Ø7 heads, 4 mm proud (Y = 0 to 4), axis 5 mm above the floor, 50 mm each side of the centre line (measured in August 2026, `print/measurements.toml`). Nothing may sit there. The base plate's hole spacing does not match the load cell's 10 mm hole spacing. So the load cell bolts to the scale base, and the scale base bolts to the plate.
6. **Load cell protection.** The free end needs a small gap underneath it to deflect. A printed overload stop under it (and possibly over it) would protect the 1 kg cell. Weight budget: a mug of 100–250 g plus under 100 g of coffee, so at most 350 g, plus the inner grille, tower and magnets. That stays well within the 1 kg rating, leaving margin for someone pressing on the grille.
7. **Magnets.** The grille-to-tower pull-off force must be higher than the tower-to-cell pull-off force. The tower-to-cell force must be well below the load cell's upward overload limit. Alignment features, such as a cone or pins, make the tower re-seat in the same place every time. Magnets in stock, both round and N48:
   - Ø8 × 3 mm: pull force not stated.
   - Ø5 × 2 mm: rated 7 N.
8. **Tray stop.** With the right bumper removed, only the left bumper stops the tray at the back. Settled by decision 11: a brace under the tray's rear slope bears on the left bumper, and an east tower carries a TPU hat against the back of the mouth.
9. **Purge water next to the inner grille.** The purge hole drops water at Y ≈ −9.7 to 0, just behind the inner grille. A 100 mm inner grille starts at Y = 4, so with the 1–2 mm gap, the outer grille keeps only a 2–3 mm strip between the purge opening and the inner grille's cut-out. A 90 mm inner grille (starting at Y = 9) leaves about 7–8 mm. The tray needs a splash feature under the purge hole: version 2's molded ball is preferred. The outer grille needs an opening above it; version 1's grille has a Ø15 mm round hole there.
10. **Wet area.** The scale base and the PCB enclosure sit in the area that collects any leaks and splashes, and that drains through the base plate holes. The PCB enclosure needs to be protected against water, and the cable needs a drip loop.

### Design decisions (2026-11-16)

These settle the former open points. Values are the modelling defaults; each is a parameter of its part, and the part's card records any later change. Coordinates as in [Fixed interfaces](#fixed-interfaces). That frame (X from the left wall, Y toward the user, Z up) is left-handed: the parts are modelled in it and each ends with a reversal of Y (`scale_frame` in `print/system.py`), so that the printed object is not the mirror image of the intended one. In the viewer the machine is therefore at the top (north) and the user at the bottom.

1. **Load cell along X, fixed end to the right.** The tower axis is midway between the loaded end's two holes, so the cell spans X = 86.5 to 161.5 at Y = 55 ± 6.35, with the loaded-end holes at X = 92 and 102 and the fixed-end holes at X = 146 and 156. Reasons: the whole scale stays behind Y = 73, which leaves the front of the tray free for a full-width well; the fixed end, where the cell's wires come out, is next to the PCB box and the cable hole. Along Y, the cell would cut the well in two and put the PCB far from the cable.

2. **Vertical stack**, Z above the base plate floor:

   | Level | Z (mm) |
   |---|---|
   | `scale_base` floor (nut bosses up to 4) | 0 to 2 |
   | Fixed-end pad, so cell underside (1 mm gap under the rest of the cell) | 3.0 |
   | Cell top | 15.7 |
   | Upward-stop bridge over the cell (0.3 mm gap) | 16.0 to 18.4 |
   | PCB box with lid (PCB underside at 6.0, terminal blocks up to 16.0) | up to 18.6 |
   | Adapter seat / top of its centring boss | 18.2 / 21.2 |
   | Tray floor, underside / top | 20.0 / 22.5 |
   | Highest usable water level | 43.5 |
   | Window kerb top | 45.0 |
   | Rails, so outer grille underside | 46.0 |
   | Side walls of the base plate (tray shoulders rest on them) | 47.0 |
   | Inner grille underside (its drip ring hangs down to 43.0) | 47.5 |
   | Outer grille top (3 mm plate, 2 mm under the mouth's top) | 49.0 |
   | Inner grille top | 51.0 (2.0 mm above the outer grille; 50.0 came out flush on the machine, 2026-11-26) |
   | Mouth top | 51.0 |

   The PCB box fits under the tray: the highest parts of the scale (the bridge beam and the adapter's flat top) reach 18.7 at most, the box 18.6, and the tray floor's underside is 1.3 above them at Z = 20 (decision 9).

3. **Base fixing (revised 2026-11-16).** `scale_base` has a flat underside, so it prints floor down, and three Ø3.4 clearance holes through its 2 mm floor and a Ø10 boss topped at Z 4 around each, over base plate holes: (102.18, 34.68) and (111.14, 68.14) on ring 1, (127.31, 36.50) on ring 2 (Y from the rear fold, as in the hole table). Each boss has a hex pocket, 2 mm deep in its top, for an M3 locknut (5.4 mm across flats, 4 mm tall), which keeps the nut from turning. Under the plate, each hole takes a `scale_washer`: a Ø14 × 1.5 mm flange with a Ø7.7 × 1.8 mm collar that fills the Ø8 hole, so the washer centres the screw and the screw locates the base. An M3 × 10 flat-head screw goes up through washer, plate and boss into the nut: 1.5 + 2 + 2 + 4 = 9.5 mm, so the screw's end stands 0.5 mm above the nut, through its nylon ring, 6.5 mm above the plate. That is why no hole is under the cell, which is 1 mm above the floor; the centre hole (97, 55) of the first model is not used. Nothing is screwed into the plastic, so the base comes off and goes back as often as needed. Spigots under the base were dropped: they would lift the base off the print bed.

4. **Cell fixing**, with the screws in stock (M4 × 10 countersunk, M4 × 8 set screws).
   - Fixed end: two M4 × 10 countersunk from under `scale_base`, through the 5 mm pad, so 5 mm of thread in the cell. The cell is mounted on the bench before the base goes into the machine.
   - Loaded end: one M4 × 10 countersunk from above, in the inner hole (X = 102), holds `scale_adapter`. The adapter straddles the cell's sides, so one screw is enough to keep it square. The outer hole (X = 92) stays empty: the hex key hole of the adapter above it takes the tower's dowel, 1 mm deep, so the grille can tip a little as it comes off (2.5 mm, tried on 2026-11-26, made it come off only along the dowel's axis; back to 1 mm on 2026-12-09).

5. **Overload stops.** The 1 kg cell is the weak part: pressing on the grille with a hand exceeds 1 kg easily.
   - **Down:** a landing on `scale_base`, one 0.2 mm layer proud of the floor under the cell's loaded end, leaves 0.8 mm of travel: the cell lands at about 1.25 kg centred (0.64 mm/kg at the tip hole, `scale_cellule_fleche`). The gap is four layers within one print, so it prints as drawn. It replaced (2026-11-26) an M4 × 8 set screw in the tip hole, set by the display: the screw crept down in use, touched the floor and took part of the load (an off-centre 100 g read 65 g; bare on the base, 320 counts/g then −32 g). Locking it would have needed threadlocker bought for the purpose and a new setting each time; changing the landing is a reprint.
   - **Up:** a bridge, part of `scale_base`, crosses over the cell at X = 116 to 119, just clear of the tower's foot (which reaches X = 115 and sits lower than the beam's top), with a 0.3 mm gap (0.1 did not let the cell in on a coupon): a whole number of 0.2 mm layers from the pad's top, so the slicer prints it as drawn. The cell slides under it lengthwise at assembly. It is the cell's real upward protection: the tower-to-adapter magnets are estimated to hold over 2 kg (to be measured), more than the cell's rating, so they cannot be relied on to let go first. The force at which the beam takes over is read on the scale itself: lift the adapter gently until the negative reading stops falling.

6. **Magnets.** Both joints seat plastic on plastic; the magnets never touch.
   - Tower to adapter (weak): two pairs of Ø5 × 2 mm, 1.0 mm apart. Rated 7 N each in contact, about a third of that at 1 mm, so about 5 N in total, half of the cell's 1 kg rating. The gap is a parameter of `scale_tower`: a wider gap weakens the joint.
   - Grille to tower (strong): two pairs of Ø8 × 3 mm, 0.5 mm apart, several times stronger.
   - Eight magnets in total, four of each size. Two per joint is what fits beside the clamp screw and the stop screw's access hole on the adapter. Wells open toward the joint; a drop of varnish over each magnet protects it from water.
   - In a sheet-metal version, a ferritic (magnetic) stainless grille would need no magnets of its own. JLCCNC offers only austenitic stainless (201, 304), which is not magnetic, so the printed part under the sheet keeps the magnets.

7. **Tower, seats and tipping.** A cup is rarely centred. 350 g at 25 mm off the axis is a tipping moment of 0.086 N·m, and at the grille's edge (45 mm) 0.15 N·m. A slim tower held by weak magnets would tip off the adapter, so:
   - the tower is wide, Ø36 at its foot and top (seat radius 18 mm), and hollow;
   - both joints seat on a square truncated pyramid (24 mm at its base, 30° flanks, 3 mm high): a boss on the adapter under a socket in the tower's foot, and a boss under the grille in a socket in the tower's top. The pyramid centres, sets the angle so the square grille stays parallel to its cut-out, has no play, and resists tipping without relying on the magnets.

8. **Window and kerb.** The tray window is a Ø42 circle on the tower axis: 3 mm all round the Ø36 tower. A round kerb, part of the tray, 2 mm thick (outer Ø46), surrounds the window and rises from the floor to Z 45.0, 1.5 mm above the highest usable water level, so no joint under water leads to the scale. The inner grille's drip ring follows the kerb 2.5 mm out, and the grille stays solid over it to 1 mm beyond; together they cover the kerb like an umbrella, with 2.5 mm between the kerb top and the grille, against less than 0.5 mm of cell travel. Until 2026-11-27 the kerb stopped at 35.5 under a TPU sleeve (`scale_chimney`, 1.6 mm thick) that rose to 45.0, and the drip ring followed the sleeve, 1.6 mm further out; between 35.5 and the water level only its press fit kept water off the scale, and a single part suits a tray made by JLCCNC in nylon later (owner).

9. **Tray.** One flat floor, underside at Z 20 (1.3 over the highest part of the scale), printed floor on the bed (owner, 2026-11-17). It replaces a tray printed standing on its front wall, whose well, ramps and pointed window existed only for that stance. It is drawn pushed home, its west brace on the left bumper, so its Y are the machine's (owner, 2026-11-18).
   - Width: the plate's full inner width less 0.5 mm per wall from Y = 7 forward, as version 2; behind it, the 179 mm mouth less 1 mm per side. Y = 7 clears the two screw heads in the machine face at the plate's top corners (out to Y 6, axis Z 29); there are no screws on the side walls. The full-width walls locate the tray, never the mouth. Above Z 31.5 a 45° shoulder leans 7.5 mm inward to the rails; the rails and the grille's guide faces stay at X 12 / 181, so the outer grille keeps its width whatever the mouth.
   - Corner plugs: above the screws, the notch between the full-width part and the mouth is closed back to Y 1 by a 1.6 mm platform flush with the rim, on a 45° underside.
   - Support: a 2 mm flange on each side wall's top, flush with the rim (Z 49.0), bridged to a 2 mm skirt that comes down outside the wall to the bed, 1 mm off it. The flange prints as a bridge between two walls instead of an overhang, whose strands sagged 0.5 mm on a first print. The skirts are open at the machine's end, so the tray slides onto the walls.
   - Front: the front wall stands at Y 141.5 to 144, its outer face over the front lip's foot, against the outer grille's front wall, which comes down in front of it to the floor's underside and hides it. Each side of the grille's front wall a cheek comes forward from 144 to 146, flush with the grille's front face; inside it the skirt's channel runs on round the plate wall and closes on the wall's front end at 144, as the west brace meets the bumper.
   - Stops: toward the machine, the west brace on the west bumper, the east cap on the back of the mouth and the cheeks' closures on the plate walls' front ends. Toward the user nothing locks the tray: the clip that took the front lip (2026-11-18) was removed the same day, and the tray slides out that way.
   - Rear: a 45° slope across the mouth, from a 3 mm vertical return at Y = −23 and a 3.5 mm land at the rails' level (Z 46), where the outer grille lies, down to the floor at Y 4. Under it there is no wall and no floor: the cable from the east bumper hole (Z 32) has 22 mm before the slope at its height, where the vertical rear wall of 2026-11-18 left it 8 mm to turn down in, tighter than it bends, with the risk of pushing the tray out of the mouth (owner, 2026-11-20). The slope costs 8 cm³ of water (545 cm³). The outlet is on the tower's X: on a plain slope the three-way valve's burst (9 bar for a few tens of ms at the end of the shot, then the headspace air) would run into the kerb head-on and climb it toward the cup grille's drip ring, weighed, as the final weight is read. So under the outlet a ridge stands on the slope: two faces falling at 45° toward south-west and south-east meet along a ridge falling at 35°, which rises out of the slope toward the user and runs out on the floor at Y 15.5; the water leaves it either side of the kerb. Cut in a solid on the slope, the ridge is not the thin crest ruled out on 2026-11-18. Fallback if it splits the burst badly: a triangle with vertical faces at the slope's foot, its point toward the outlet (owner, 2026-11-20). The outlet's Y (−7) is an estimate from a photo; the v1 grille test with absorbent paper settles it. No splash ball: in FDM its top, where the jet lands, prints flat.
   - Rails for the outer grille along both sides, at Z = 46.0; none at the rear. Each rail carries a tab against its guide face, 1 mm tall, level with the outer grille's pull hole (Y 122), that a 3 × 5 mm notch in the grille's side edge drops over, with 0.3 mm of play: the grille cannot be pulled toward the user onto the cup grille, 2 mm away. Until 2026-11-27 a lug under the grille dropped into a notch in the rail (owner, 2026-11-19); a notch in the edge holds a 1 mm sheet grille as well (owner, 2026-11-27). The rails are far from the purge jet, unlike the front wall.
   - Size: 203 mm across the skirts, for the 256 mm bed (P2S).
   - Capacity and print figures are on the part's card.

10. **Grilles.** Inner grille 86 × 92 mm (X = 54 to 140, Y = 9 to 101): a rectangle, so it cannot go in a quarter turn off, which would put its strong magnets across the tower's (its 92 meets the cut-out's 90). The cut-out's rear edge is 6 mm from the purge opening, enough since the purge is a downward jet. Rows of drain slots from the drip ring to a 3 mm border, about 1400 mm² of slots. Gap to the outer grille's cut-out: 2 mm east and west, 3 mm north and south, where the tray's place against its bumpers varies (2026-11-26). Both printed top face down; the inner grille is 2.5 mm thick, the outer one 3 mm (2026-11-20, for stiffness: its top rose to Z 49.0, 2 mm under the mouth's top, the rails stayed at 46.0, the tray's rim followed). The outer grille's cut-out has its top edges chamfered 1 mm, so its straight faces and the inner grille's (chamfered underneath) do not face each other at any height. Outer grille: purge opening Ø16 centred in X, pull hole 19.5 mm square at the south-east corner, and drain slots 3 mm wide at a pitch of 7 in the three bands around the cut-out, each running from the band's support to the cut-out (along X beside the rails, along Y in front of the cut-out), only in front of the machine face: 47 slots, about 4000 mm². They replace the 8 mm square holes copied from Profitec's grille. Along its front, a wall comes down in front of the tray's front wall to the tray's underside (the clip round the front lip was removed on 2026-11-18). It fits the 180 mm bed (168.4 × 169.0 × 29.0).

11. **Rear stop and rattle.** The cable bundle is 3.7 mm in a Ø4 hole, so nothing else fits in that hole. Under the tray's rear slope a 10 mm brace stands from the floor's underside (the print bed) under each bumper hole, its rear face at Y −23: the west one bears directly on the machine's remaining (left) bumper. The east one stands 14 mm west of the cable hole (X 139), so the cable heads east to its saddle with nothing in the way (owner, 2026-11-20); behind it a 10 mm square tower up to Z 37 carries `scale_bumper`, a TPU hat (an end plate and three walls, open underneath), which ends 8 mm behind the tray's rear like the bumper it replaces, against the back of the mouth. The tray is drawn with both in contact. Round pegs out of a rear slope, the first design, needed supports (owner, 2026-11-18); the braces do not. The cable comes down under the slope. No TPU pads under the shoulders for now: printed PETG on steel does not ring as version 1's steel on steel does. Pads can be added later without changing the tray.

12. **Sheet metal later.** The two grilles are flat plates with cut openings and at most one straight bend (the outer grille's front wall); the inner grille's drip ring and seat would become a separate printed part under a flat sheet. The tray stays printed or molded. The supplier, the construction and the figures are under [Sheet-metal grilles](#sheet-metal-grilles-jlccnc-checked-2026-11-17).

13. **PCB box.** For the 19.3 × 24.7 mm board of `pcb/scale`.
   - Mounting: two M2 × 3 heat-set inserts under the board's two holes, along the box's machine-side wall, (`add_heat_insert_against` and `INSERT_M2` from `print/system.py`), M2 × 5 screws. The inserts need 3.6 mm, so the board's underside is 4 mm above the box floor, as in the combined board's box. A ledge along the user-side wall and a rib under each short edge, beneath the terminal blocks, carry the rest of the board; the ribs reach 1.2 mm under it, short of the terminal pads 2.5 mm in.
   - Room: 10 mm in front of each terminal block (J2, load cell, on one short side; J1, bus, on the other) for the ferrules, which stand 5 mm out of the blocks, and the wire bend. J1 (bus) is at the right end, on the side where the bus cable comes in, and J2 (load cell) at the left: the cell's 20 cm wires come from its fixed end on the right and run along the box, held by two cable tie arches in the corridor between box and cell. That keeps the I2C cable short. The terminal screws are reached from above with the lid off and the tray out.
   - Lid: `scale_lid` is a cap whose skirt comes down the full height of the box and holds by a snug fit, without screws; the tray above keeps it from lifting. The wires enter through notches at the bottom of the skirt, 5 mm wide for the four loose wires (a piece of heat-shrink around them can tighten the entry later). Water falling on the lid runs off.
   - No vents: the board dissipates about 40 mW (7.7 mA at 5 V), and a vent would only let water in.

### Sheet-metal grilles (JLCCNC, checked 2026-11-17)

The grilles are printed for now. This records what was found so the question does not need a new search. A first STEP for a test order, the outer grille in 1 mm sheet with its one fold and its edge notches over the rails' tabs, is `scale_grille_outer_sheet` (2026-11-21).

**What JLCCNC's sheet-metal service offers** (their capability and materials pages, 2026-11-17):

- Laser cutting (±0.1 mm), press-brake bending (±0.3 mm, ±1°), welding (laser and TIG/argon arc stations), riveting, PEM self-clinching fasteners, finishes; brushing is offered on stainless only. Multi-part assemblies are delivered assembled.
- Stainless 201 and 304, 0.5 / 0.8 / 1.0 / 1.2 / 1.5 / 2.0 / 2.5 / 3.0 mm and up; 304 is the choice for hot water and coffee. No ferritic grade (430), so no magnetic stainless.
- Not published: the thinnest weldable sheet and the price of a welded assembly. Ask in the quote if it ever matters.
- Fasteners ([fastening methods article](https://jlccnc.com/blog/sheet-metal-fastening-methods-fasteners)): self-clinching studs, clinch nuts, rivet nuts, weld studs and blind rivets. The article gives no stud catalogue, sheet thickness or edge distance; JLCCNC says it checks the fastener type, hole size, edge distance and installation order at the quote, so those come from the order review and from PEM's datasheet. Its comparative figures put a self-clinching stud at 4 000–7 000 N in tension, far beyond anything a cup grille sees. Tapping screws in thin sheet and rivets are ruled out by the article itself (threads that do not last, joints that cannot be serviced), and it confirms that welding thin sheet warps it.
- Press-brake bends are straight lines only. Rolling or curving a strip is not in the online offer.

**The order form, as tried on 2026-11-21** with `scale_grille_outer_sheet`:

- Upload the STEP. The viewer reads it back: for that part 19 224 mm³, 42 549 mm², 27.00 × 168.00 × 168.40 mm, the fold recognised. These are the figures nurb gives.
- Material: aluminium, stainless steel (304 or 201) or steel alloy. Choose 304.
- Finish, optional: powder coating (several colours, matte or glossy), brushing (parts up to 1000 × 360 mm), silkscreen, laser marking. For a grille under the cups, brushed 304 is the choice. Powder coating chips under cups and hot water, and it is not food contact.
- Threads and tapped holes: a drawing (PDF, DWG, DXF, JPG or PNG) checked by a person. Nothing to send for a grille without them. PEM studs, as on the inner grille, would go through the same route.
- "Submit request": the quote comes back by e-mail in 3 to 4 h on working days. No price is shown before that.

**The order, 2026-11-27.** The form now prices a part directly, with no quote, when it has no threads: 8.76 USD for the outer grille and 4.85 USD for the inner grille before its studs, one of each. Settings for the outer grille: 304, 1.0 mm, finish brushing, threads "No", quantity 1. The inner grille also needs threads "Yes" and the drawing `print/build/scale_grille_inner_sheet_pem.pdf` (`print/drawing_scale_grille_inner_sheet.py`); without them the price leaves the studs out. Upload the STEPs freshly exported from `print/build/`: the viewer kept showing a 21 November upload until the files were sent again.

The customs product description ("Product Desc") has a category and, under "others", a text of 30 characters at most:

| Part | Category | Text under "others" |
|---|---|---|
| `scale_grille_outer_sheet` | Sheet Metal Bending/Welding Category → others | `Stainless steel drip grille` |
| `scale_grille_inner_sheet` | Sheet Metal Flat Category → others | `Stainless steel cup grille` |

None of the listed products (bracket, guide rail, connector, plate…) is a grille; all of them map to HS 7326.90, as "others" does for these.

Remark, outer grille:

```
Brushed on the top face (outside of the fold). Deburr all edges and slots.
Bend per STEP; standard tooling radius is fine.
Keep the two 3x5 mm edge notches as drawn.
Food contact part: no oil or coating left on it.
```

Remark, inner grille:

```
Brushed on the top face. Deburr all edges and slots.
4x FHS-M3-6 (your fasteners chart) per attached drawing, heads flush
on the brushed top face.
Food contact part: no oil or coating left on it.
```

Ordered 2026-11-27 as W2026112721316564: both grilles, 13.61 USD before the studs' price from the file review, plus 26.84 USD shipping.

The tray waits for the outer grille: its fold's real radius and angle, its width between the guide faces and the notches over the tabs are measured on the part, and the PETG tray is adjusted and printed again before the nylon order (owner). Ordering it with the grilles would have saved one shipping (26.84 USD) against a 70 USD tray whose kerb and rail tabs have not been printed yet (owner: no, 2026-11-27).

**Received 2026-12-08** (owner). Both grilles came as ordered, the cup grille with its four M3 studs flush in the top face; the stud test above passed: tightened gently, no stud turns (owner, 2026-12-08). The brushing is coarser than on Profitec's grille, and the edges feel sharp. Profitec's grille comes under a protective film printed "… Solution for LASER …", so it is laser cut too: its softer edges come from deburring after the cut, not from punching, and the sheet's 1 mm is not the cause. Hand deburring (a deburring tool on the round holes, a fine abrasive pad or rubber polishing points in the slots, stainless-only tools, low speed against heat tint) is the plan; electropolishing would do it but costs far more than the grille. On the tray as printed for the 3 mm grille, the sheet lies 2 mm under the rim. Its width between the guide faces is fine; the notches grip the tabs. The notch measures 4.8 × 3.1 against 5 × 3 drawn, its fold-side edge 19.4 from the fold's inside face (19.5 drawn), so its machine-side edge is 24.2 from the fold: with the fold against the tray's front wall, that is exactly the tab's end, no play left at the one end that stops the grille. Upside down, the fold up and free, it does not grip. The tray's variant `scale_tray_sheet` (`print/export_scale_tray.py --sheet`) answers both: rails still at 46 so the fold, cut 27 mm tall, still reaches the tray's underside; flanges 1.2 thick (JLC3DP's least MJF wall is 1.0; they rest on the wall they bridge), so the rim comes down to 48.2; instead of a 1 mm step, a bevel from the grille's top to the rim along the guide faces and over the cheeks, 45° in the mouth and over the corner plugs' half against the machine face, 13° (one 0.2 layer every 0.84 mm, 5.0 wide) from Y 4 forward; cheeks to Y 145, the sheet fold's front face; tabs shortened at their stop to play against the notch as cut, 0.5 at each end for MJF. Printed in PETG and validated with the sheet grille (owner, 2026-12-09), then at 1.0 flanges and 0.3 / 0.4 of tab play. The cup grille stays at 51, 4 mm over the sheet: more than decision 2's 1–2 mm, which only helps against bridging, and nothing else depends on it (owner, 2026-12-08). The printed grille keeps the default tray; PETG or sheet for the outer grille is still open.

Found 2026-11-27, to fix before the PETG reprint: the sheet grille's fold, rounded inside, meets the square top front edge of the tray's front wall (Y 143 to 144, Z 45 to 46 in the machine frame, the whole width between the cheeks). The overlap is 36 mm³ at the modelled 1 mm inside radius, 145 at 2 mm and 314 at 3 mm, and it lifts the grille off the rails by about 0.4 × the radius. A 45° chamfer of size c on that edge clears a fold of inside radius up to about 1.7 c; 3 mm clears up to 5 mm, and the printed grille's solid corner only leaves a small gap over it. A ±1° error in the fold's angle moves the front wall's foot ±0.45 mm, against 0.3 mm of play each way between the notches and the tabs.

**Inner grille: 304 plate with PEM studs, the rest printed (owner, 2026-11-17).**

- A flat 304 plate, laser cut: the 86 × 92 outline, the slots and the finger holes. The slots (pitch 5.5) and webs stay wider than the sheet, which is what laser cutting needs.
- Flush-head PEM studs, pressed in from the top face: the head sinks flush into the top and the threaded shank stands out under the plate. The stud must be harder than the sheet, so not every flush-head stud suits 304 sheet (PEM FH bulletin, read 2026-11-21):
  - FHS (300-series stainless) is for steel or aluminium sheet up to HRB 70. It is too soft for 304 sheet. This document named it by mistake until 2026-11-21.
  - FH4 (400-series) installs in 304, but PEM rules it out for anything exposed to corrosion or above 149 °C. Hot water and coffee rule it out here.
  - FHP (precipitation-hardened stainless, for stainless sheet up to HRB 92, "foodservice" in PEM's words) is the one. FHP-M3: sheet 1 to 2.4 mm, hole Ø3.0 +0.08 (that, not 3.3, is what the STEP carries), head Ø4.6 flush, at least 5.6 mm from the hole's centre to any edge (slots and finger holes included), unthreaded up to 2.1 mm under the head, lengths 6 / 8 / 10 / 12 / 15 / 18 / 20 / 25 (the last figure of the reference, e.g. FHP-M3-8). The attached part takes holes up to Ø3.3.
  - On the top face the head stays visible as a flush disc with PEM's small dimple. Underneath, FH4/FHP press against an anvil with a raised ring, which leaves a ring mark around the shank.
  - **Ordered with FHS-M3-6 (owner, 2026-11-27).** JLCCNC installs only the studs of its [fasteners chart](https://jlccnc.com/help/article/sheet-metal-fasteners-chart) (their sheet-metal desk, 2026-11-27): in stainless, FHS only, M3 lengths 6 / 7 / 8 / 10 / 11 / 12 / 14 / 15 / 16 / 18 / 20 / 25 / 35 / 40, with the same hole (Ø3.0), head (Ø4.6), least edge distance (5.6) and least sheet (1 mm) as FHP-M3, so the STEP is unchanged. Against PEM's HRB 70 limit the clinch in 304 may be weaker, and a stud may turn under its nut; the loads are a PETG disc clamped by four lightly tightened M3 nuts, and the test is on receipt: tighten each nut gently and watch the stud. If one turns, order the same sheet without studs and press in genuine FHP-M3-6, whose hole is the same. Fasteners are priced after a person reviews the drawing; the cart shows the sheet alone until then.
  - Before that answer: JLCCNC publishes no hardware catalogue. Give the reference and the side in a PDF drawing ("threads and tapped holes" in the form), e.g. "4× PEM FHP-M3-6, insert from the top face, head flush, no substitution with FHS / FH4", and repeat it in the order notes. If they only have equivalents (FHS-type clones are the common ones in China), the quote has to say so before ordering.
  - Finish order: ask in the request. If the studs go in after brushing, the heads keep their own finish, as small discs in the brushed face. If they go in before, the heads are brushed with the sheet, but the shanks stand out under the sheet as it is brushed.
- A printed PETG part under it carries the seat boss with the strong magnets and the round drip ring, held by nuts on the studs. No glue, no weld, and it comes apart for cleaning.
- Modelled 2026-11-27: `scale_grille_inner_sheet` (1 mm, owner: Profitec's own grille is 1 mm and stiff enough), `scale_grille_inner_mount` (the PETG part) and `scale_grille_inner_sheet_assembly`. Four FHS-M3-6 studs (FHP-M3-6 planned, see above), 16.5 mm out on the X and Y axes through the tower axis, just off the seat's neck: close to the drip ring for a flat clamp, with a plain M3 washer and ISO 4032 nut each, driven with a standard 5.5 driver (owner). Their tips and nuts go into the tower's top, so the tower takes notches round them (`scale_tower_studs`). Details on the parts' cards.
- Rejected: welding the drip ring under the plate. The ring needs a rolled strip that the online offer does not make, and the weld bead on a 1.5 mm sheet would mark or warp the face the cup stands on. A rectangular skirt would avoid the rolling (three press-brake bends and a seam) but not the weld under the cup face; it would also be a 4.5 mm band, very short for a press brake, and a rectangle around the round ring takes back the band of slots it frees (decision 8). Machining the whole grille from a 304 block is possible at JLCCNC but far dearer.
- Mass of the plate alone: 48 g at 1.0 mm as modelled (6.0 cm³), 72 at 1.5, 95 at 2.0. With 1 mm, the 7 g mount, studs and nuts, about 60 g for the grille; with 1.5 mm and the printed part it was estimated at about 130 g on the cell, against about 72 g for the all-PETG grille, tower and adapter. With a 200 g cup and 100 g of coffee the cell then carries about 430 g, well inside the 1 kg cell; the tare takes out the fixed part.
- The plate is thinner than the 2.5 mm PETG grille. The inner grille's top must stay at Z 51.0, 2.0 above the outer grille (decision 2): the printed part under the sheet takes up the difference.

**Outer grille: a 304 plate with one bend.**

- The front wall is a single fold along the front edge, which one press-brake bend makes; its inner radius would meet the tray's square front wall top edge. The clip round the front lip that briefly replaced it (2026-11-18), two walls and a solid fill, is gone. The lugs under the side edges, which would have needed a printed part or PEM studs, gave way on 2026-11-27 to notches in the side edges over tabs on the tray's rails, which the laser cuts with the rest.
- If the sheet is thinner than 3 mm, the outer grille's top drops below Z 49.0 unless the rails rise by the difference.
- Mass, about 18 600 mm² of metal with the former apron: about 150 g at 1.0 mm, 220 g at 1.5. It rests on the tray, not on the cell.

### Materials beyond PETG (discussed 2026-11-21)

Nothing is ordered yet. The PETG prototypes settle the design first. What the owner wants from another material is durability: no mould and real watertightness, which FDM's layer lines cannot guarantee. Acetone vapour smoothing of ASA is ruled out (owner).

**Grilles: 304 stainless, once the design is settled.** The outer grille is a 1 mm sheet with one fold, `scale_grille_outer_sheet`, quoted through JLCCNC's form (above). The inner grille is a flat 1 mm sheet with PEM FHP-M3 studs. The drip ring, the seat and the magnets go on a printed part screwed under it: the ring cannot be made in sheet.

**Tray: JLC3DP MJF PA12S-HP, dyed black, was the lead (75.32 USD, 2026-11-21); the order was cancelled on 2026-12-14 (below), the tray stays in PETG.** The tray sees about 100 ml at over 70 °C for 2 to 3 minutes. The floor's stress under water is about 0.1 to 0.8 MPa, the order of the HDT test load (0.45 MPa): above its HDT the floor would creep, cycle after cycle, toward the scale 1.3 mm below and onto the load path. The material therefore needs an HDT well above 80 °C.

| Option | HDT at 0.45 MPa | Verdict |
|---|---|---|
| PETG (FDM, current) | ~70 °C | marginal on heat, layer lines |
| ASA (FDM, P2S) | ~95 °C | better on heat, same layer lines, warps on a 203 mm floor |
| SLA, JLC Black Resin / Swiss3D Standard | 54–70 °C | ruled out: too low |
| SLA, JLC Temp Resin (38.92 USD) | 101 °C | possible, but brittle and faint yellow, darkening with heat |
| MJF PA12, Swiss3D | 145 °C | grey, rough (Ra ~5–10 µm); vapour smoothing on offer but 339 CHF |
| **MJF PA12S, JLC3DP, dyed black** | **175 °C** | **watertight as printed at 2.5 mm walls (published pressure tests to 10 bar), about twice as smooth as PA12 (Ra ~3–5 µm), still grainier than a moulded part; elongation 12 % (XY), 6 % (Z)** |

Before ordering in MJF: the tolerance is ±0.3 mm up to 100 mm, then ±0.4 % (±0.8 over the tray's width). The wall clearances (0.5 per wall) still fit. The rails' tabs (0.3 play to the outer grille's notches) may come out tight: `scale_tray_sheet`, the variant for MJF, has 0.5 at each end (2026-12-09). JLC3DP recommends walls over 1.0 mm; the variant's thinnest, the flanges, are 1.2. On delivery, fill the tray to the overflow and leave it overnight on paper towel to check that it is watertight.

**Ordered 2026-12-13** (owner): `scale_tray_sheet`, as a 3MF exported from the current model, at 72.05 USD for the part and 90.05 USD with shipping. Settings: MJF (Nylon), PA12S-HP Nylon, colour Black with the Dyeing / Dyed Black finish, threads "No", JLC3DP logo box, quantity 1; Product Desc "others", `coffee machine drip tray`. The form priced it at 73.34 USD. After payment the site flagged the file for a manual review without naming any error, though the mesh is one closed body (203 × 173.5 × 28.2 mm, 189 cm³).

**Review, 2026-12-14** (order D2026121415500054): JLC3DP's engineers flagged a high risk of warping, in their generic wording for long, flat or frame-like parts, thin edges and enclosures without internal ribs, and asked either to accept the risk in writing or to replace the file. The margin that matters is the 1.3 mm under the floor, over the tower adapter on the load path; the 1.2 mm flanges are the thin edges. Thickening the floor would help less than ribs on its top: MJF warps from uneven cooling of the powder cake, so uniform walls and ribs are what HP's design rules ask for. Asked which zone they flagged, they answered that they cannot predict where or how the part will deform, and that accepting the risk means taking the part as it comes. **Cancelled (owner, 2026-12-14):** the risk is not zero, a warped part would likely bother, aesthetically or functionally, and could not be returned; 90 USD is not worth it while the PETG tray works and water rarely stands in it more than 2 to 3 minutes. No redesign for MJF: the PETG tray stays, reprinted every three months or so against mould.

**Tray in 304 sheet: not ruled out, much more work.** A bent tray is only watertight with welded corners: the two front corners and both sides of the 45° slope. In sheet it would have one width, the mouth's 177 mm, with printed "rail + wing" parts bridging to the plate walls (about −45 cm³). Those parts would be held by PEM FHP studs pressed in from inside, above the highest water level, with nuts in hex pockets. The window's kerb would become a TPU grommet gripping the sheet edge (as La Marzocco's), and the purge splitter a separate 304 part. The plastic wings carry the tray easily (about 1 kg in all, bearing flat on the plate walls). Only metal-on-metal contact must be avoided, as it made version 1 rattle.

**Set aside: a shallow tray draining at once into a 304 catch tray.** The scale and the plate holes limit the catch tray to its L. Raised to Z 33, it would hold about 330 cm³ against 567 today, and it would have to be emptied daily from under the tray.

### Flat floor (adopted 2026-11-17)

The tray has one flat floor over its whole width and prints floor on the bed. The window is a vertical round hole; the kerb web and the chimney's notch are gone. The owner accepts 0.4 to 0.5 L.

Capacity from the models, up to Z 43.5 (the rails' underside), minus the rails and the kerb's column, with the 23 mm extension into the mouth:

| Tray | Floor underside (Z) | Usable capacity |
|---|---|---|
| Version 1 (reference) | — | 0.69 L (5 mm below the brim) |
| With a front well, printed standing (replaced) | 2.0 to 20.0 | 0.65 L (649 cm³) |
| Flat, at the mouth's width | 20.0 | 0.48 L (477 cm³) |
| Flat, full width in front of the machine face (2026-11-17) | 20.0 | 0.51 L (508 cm³) |
| Flat, front wall at Y 136, mouth part 177 wide, full-width 45° rear slope (2026-11-18) | 20.0 | 0.50 L (499 cm³) |
| Vertical rear wall, 50 mm purge ramp falling toward the user (2026-11-18) | 20.0 | 0.53 L (532 cm³) |
| Vertical rear wall, purge ramp falling west (2026-11-18) | 20.0 | 0.54 L (538 cm³) |
| Vertical rear wall, purge ramp falling south-west, filled to the rear wall (2026-11-18) | 20.0 | 0.53 L (525 cm³) |
| Same, front wall moved over the front lip (2026-11-18), recounted 2026-11-20 | 20.0 | 0.55 L (553 cm³) |
| 45° rear slope across the mouth, open underneath, purge splitter (2026-11-20) | 20.0 | 0.55 L (545 cm³) |
| **Same, kerb up to Z 45 in place of the TPU sleeve (`scale_tray`, 2026-11-27)** | **20.0** | **0.55 L (545 cm³)** |

The flat tray loses the 177 cm³ of the well and the lower west zone; above the floor both have the same section, about 23.6 cm³ per mm of water.

The forward stop, left open here on 2026-11-17, was briefly the outer grille's clip on the front lip (2026-11-18); there is none now (decision 9).

### Assembly

Hardware: three M4 × 10 countersunk screws, three M3 × 10 flat-head screws and three M3 nylon-insert locknuts, two M2 × 3 heat-set inserts, two M2 × 5 screws, four Ø5 × 2 and four Ø8 × 3 magnets, three cable ties 2.5 mm wide.

On the bench:

1. `scale_base`: set the two M2 inserts in the box's bosses.
2. Slide the load cell in from the right, under the bridge, its wires at the fixed end (right) and its arrow pointing down at the left. Fix it with two M4 × 10 from under the base.
3. Leave the cell's outermost hole at the loaded end empty: the landing under the cell's nose is its downward stop.
4. Put `scale_adapter` over the loaded end and fix it with one M4 × 10 from above, in the inner hole.
5. Press the magnets in: two Ø5 × 2 in the adapter's top, two in the tower's foot, so that the two parts attract; two Ø8 × 3 in the tower's top, two under the inner grille, likewise. A drop of varnish over each.
6. Screw the PCB in the box, J1 at the right end, toward the cell's fixed end. Run the cell's wires along the box to J2 at the left end, tie them to the two arches between box and cell, and wire them to J2.

On the machine:

7. Pass the four wires from the combined board through the right bumper hole, crimp the ferrules.
8. Set the base on the base plate, its three holes over the plate's holes, and drop an M3 nut in each hex pocket. Tip the machine, push a `scale_washer` into each of those three plate holes from below, collar first, and drive an M3 × 10 through each into its nut, holding the nut with a finger from above if it lifts.
9. Lay the wires in the saddle (the notched post at the base's rear edge, which holds them clear of the rear lip's edge) and tie them to it through its window. Wire them to J1 and press `scale_lid` on.
10. Check the scale (decision 5): zero, then 100 g at the centre of the cup grille and at its west edge, both reading 100 g; a lower reading off-centre means something under the cell touches. Bench results so far, the calibration and stop procedure and its script are in `../pcb/scale/scale_design.md`, "Bench results".
11. Push `scale_bumper` on the tray's right tower. Slide the tray in until its west brace meets the left bumper, then lower the outer grille between the cheeks until its notches drop over the rails' tabs, then the tower and the inner grille.

### Settled with the owner (2026-11-16)

- Tray floor: a well at the front; the tray printed standing on its front wall, with ramps and a pointed window (owner's proposal). Replaced on 2026-11-17 by one flat floor printed on the bed.
- Screws: what is in stock, see decision 4.
- Base plate: 193 mm inside, 197 mm outside, 2 mm sheet.
- Load cell: the seller's drawing, see References. No overload figure, hence the adjustable stop.
- Cable: four loose wires, 3.7 mm as a bundle, ferrules at the terminal block.
- Magnets: Ø8 × 3 and Ø5 × 2 from stock are enough. The owner can also buy Ø5 × 10, Ø10 × 4, 6 × 3 × 2 blocks and 5 mm cubes (N42) if a joint needs to be stronger.

## Notes

- The version 1 dimensions are as supplied by the owner. They were checked against each other for consistency, not measured again. Values marked "derived" or listed under open points should be measured on the part.
- The ring angles can't be checked from the owner's photos to better than about 10°, because of perspective.
