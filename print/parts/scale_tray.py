import math

from nurb import *

from system import (AMIN, CMIN, faces_by_edge, scale_circle, scale_frame, scale_layout,
                    scale_tray_rail_tabs)

# Thickness of the ledges the outer grille lies on.
RAIL_THICKNESS = 2.5

# Least air between the floor's underside and the highest part of the scale
# under it, and below the mouth's ceiling for the rim: the tray comes in
# tilted and must clear both.
SCALE_CLEARANCE = 1.3
MOUTH_CEILING_CLEARANCE = 2.0
# Least air between the floor's underside and the base plate's front lip,
# which the tray slides over on its way in.
FRONT_LIP_CLEARANCE = 1.0
# Least air between the corner plugs' underside and the top of the screws in
# the machine face, wherever the plug can come over them. The guard takes
# that top (the screw's plate) out to the heads' front, though the plate only
# stands in its first 1.5 mm, where the underside is about 5 mm higher: a
# small figure is enough.
SCREW_CLEARANCE = 0.3

# Least distance, along the slope, from the purge outlet's axis to the land's
# edge and to the slope's foot, for the outlet's bore and the uncertainty on
# where it is.
JET_MARGIN = 5.0
# Far enough from the ridge's origin for the splitter's faces to reach the
# floor and both side walls.
SPLITTER_REACH = 200.0
# Overflow: how far the water stands over the tube's top while it carries
# 10 ml/s over about 40 mm of edge (weir formula, 2.7 mm, rounded up), and
# the least air left between that level and the cup grille's drip ring,
# which is weighed.
OVERFLOW_HEAD = 3.0
OVERFLOW_RING_CLEARANCE = 1.0

# Printed floor on the bed, the tray grows upward.
PRINT_UP = Vector(0.0, 0.0, 1.0)


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _section_prism(section, x0, x1):
    """A section drawn with sketch x as Y and sketch y as Z, extruded along X from x0 to x1."""
    return Pos(x0, 0, 0) * extrude(Plane.YZ * section, x1 - x0, dir=(1, 0, 0))


def _profile_along_y(points, y0, y1):
    """A profile drawn in (X, Z), extruded from Y = y0 to y1."""
    face = Plane.XZ * Polygon(*points, align=None)
    return Pos(0, y0, 0) * extrude(face, y1 - y0, dir=(0, 1, 0))


def _mirrored_pair(left, centre_x):
    """A west-side feature and its twin across the tray's centre plane."""
    return left + mirror(left, Plane.YZ.offset(centre_x))


def _wide_x(tray, plate_width):
    """Outer faces of the full-width part's side walls, one side_play inside the plate's walls."""
    return tray.side_play, plate_width - tray.side_play


def _floor_top(tray):
    return tray.underside + tray.floor


def _land_edge_y(tray):
    """Y where the slope's land at the rails' level ends and its top face starts falling."""
    return tray.y_rear + tray.slope_land


def _slope_foot_y(tray):
    """Y where the slope's top face meets the floor's top."""
    return _land_edge_y(tray) + tray.rail_top - _floor_top(tray)


def _slope_outer_foot_y(tray):
    """Y where the slope's outer face, falling at 45° from the return's foot, meets the bed."""
    return tray.y_rear + tray.rail_top - tray.slope_return - tray.underside


def _rear_slope(tray):
    """The rear across the mouth's width: a vertical return at y_rear, the
    land at the rails' level the outer grille lies on, then the top face
    falling at 45° to the floor; the outer face falls at 45° from the
    return's foot to the bed, in front of the top face's foot."""
    floor_top = _floor_top(tray)
    return_foot = tray.rail_top - tray.slope_return
    foot = _slope_foot_y(tray)
    section = Polygon((tray.y_rear, return_foot), (tray.y_rear, tray.rail_top),
                      (_land_edge_y(tray), tray.rail_top), (foot, floor_top),
                      (foot, tray.underside), (_slope_outer_foot_y(tray), tray.underside), align=None)
    return _section_prism(section, tray.x0, tray.x1)


def _under_slope(tray):
    """Everything under the slope's outer face, from y_rear forward, across
    the mouth's width and down past the bed: the cable's room."""
    below = tray.underside - 1.0
    return_foot = tray.rail_top - tray.slope_return
    section = Polygon((tray.y_rear, below), (tray.y_rear, return_foot),
                      (tray.y_rear + return_foot - below, below), align=None)
    return _section_prism(section, tray.x0 - 1.0, tray.x1 + 1.0)


def _bumper_braces(tray):
    """Under each bumper, the room under the slope filled from the bed,
    bumper_tower_width wide: its rear face at y_rear meets the bumper."""
    half = tray.bumper_tower_width / 2.0
    above_bed = _block(-1000, 1000, -1000, 1000, tray.underside, tray.rail_top)
    return sum((_under_slope(tray) & above_bed & _block(x - half, x + half, -1000, 1000, -1000, 1000)
                for x in (tray.bumper_west[0], tray.bumper_x)), start=Compound([]))


def _below_falling_plane(origin, heading):
    """The space under a plane through `origin` falling at 45° toward
    `heading` degrees east of due south (+Y), SPLITTER_REACH around it.
    Drawn falling toward +X, then turned."""
    reach = SPLITTER_REACH
    wedge = _profile_along_y(((-reach, reach), (reach, -reach), (-reach, -reach)), -reach, reach)
    return Pos(*origin) * (Rot(0, 0, 90.0 - heading) * wedge)


def _purge_splitter(tray):
    """Under the purge outlet, a ridge standing on the slope: two faces
    falling at 45°, splitter_heading either side of due south, from the
    land's edge at the outlet's X. They meet along a ridge that falls more
    gently than the slope, so the ridge rises out of it toward the user and
    runs out on the floor. Sunk half a floor into the floor; nothing of it
    under the slope's outer face."""
    origin = (tray.purge[0], _land_edge_y(tray), tray.rail_top)
    roof = (_below_falling_plane(origin, tray.splitter_heading)
            & _below_falling_plane(origin, -tray.splitter_heading))
    sunk = _floor_top(tray) - tray.floor / 2.0
    tub = _block(tray.x0 + tray.wall, tray.x1 - tray.wall, _land_edge_y(tray), 1000, sunk, tray.rail_top)
    return roof & tub - _under_slope(tray)


def _envelope(tray, plate_width):
    """The tub's outer solid, square at the rear wall and at the rim: the
    mouth's width from the rear end, the plate's full width from wide_y0."""
    narrow = _block(tray.x0, tray.x1, tray.y_rear, tray.y_front, tray.underside, tray.rim_top)
    wide_x0, wide_x1 = _wide_x(tray, plate_width)
    wide = _block(wide_x0, wide_x1, tray.wide_y0, tray.y_front, tray.underside, tray.rim_top)
    return narrow + wide


def _rail_corbel_foot(tray):
    """(X, Z) where the west rail's 45° corbel meets the side wall's inner face."""
    inner_x0 = tray.x0 + tray.wall
    ledge_end = tray.guide_x0 + tray.rail_width
    return inner_x0, tray.rail_top - RAIL_THICKNESS - (ledge_end - inner_x0)


def _wide_cavity_profile(tray, plate_width):
    """(X, Z) outline of the full-width part's inside: its side walls rise
    from the floor, then a 45° shoulder leans inward and meets the rail's
    corbel in one line, so the outer grille keeps its width. Above the
    shoulder the part is solid up to the rim."""
    wide_x0, wide_x1 = _wide_x(tray, plate_width)
    inner_x0 = wide_x0 + tray.wall
    rail_x0, shoulder_top = _rail_corbel_foot(tray)
    shoulder_foot = shoulder_top - (rail_x0 - inner_x0)
    below = tray.underside - 1.0
    return ((inner_x0, below), (inner_x0, shoulder_foot), (rail_x0, shoulder_top),
            (plate_width - rail_x0, shoulder_top), (plate_width - inner_x0, shoulder_foot),
            (plate_width - inner_x0, below))


def _cavity(tray, plate_width):
    """The tub's inside, open above the rim between the rails' walls."""
    floor_top = _floor_top(tray)
    above_rim = tray.rim_top + 2.0 * tray.wall
    narrow = _block(tray.x0 + tray.wall, tray.x1 - tray.wall, tray.y_rear + tray.wall,
                    tray.y_front - tray.wall, floor_top, above_rim)
    wide_x0, wide_x1 = _wide_x(tray, plate_width)
    wide = _profile_along_y(_wide_cavity_profile(tray, plate_width), tray.wide_y0 + tray.wall,
                            tray.y_front - tray.wall) & _block(
        wide_x0, wide_x1, tray.wide_y0, tray.y_front, floor_top, above_rim)
    return narrow + wide


def _end_wall_cuts(tray):
    """Lower the front and rear walls to the rails, between the grille's
    guide faces: the outer grille lies flat over both."""
    return sum((_block(tray.guide_x0, tray.guide_x1, y0, y0 + tray.wall, tray.rail_top, tray.rim_top)
                for y0 in (tray.y_rear, tray.y_front - tray.wall)), start=Compound([]))


def _fold_relief(tray):
    """The 45° chamfer along the front wall's top front edge, and the rails'
    front ends, between the guide faces: the inside of a sheet grille's fold
    passes over it. The wall's top is cut flat where the chamfer leaves it
    `fold_relief_land` thick, rather than to a knife edge."""
    size, overshoot = tray.fold_relief, 0.5
    land_y = tray.y_front - tray.wall + tray.fold_relief_land
    land_z = tray.rail_top - size + (tray.y_front - land_y)
    section = Polygon((tray.y_front - tray.wall - overshoot, tray.rail_top + overshoot),
                      (tray.y_front + overshoot, tray.rail_top + overshoot),
                      (tray.y_front + overshoot, tray.rail_top - size - overshoot),
                      (land_y, land_z),
                      (tray.y_front - tray.wall - overshoot, land_z), align=None)
    return _section_prism(section, tray.guide_x0, tray.guide_x1)


def _rails(tray, centre_x, envelope):
    """Ledges for the outer grille along the side walls, on a 45° corbel,
    from the front wall back to where the rear slope cuts them. Above each
    ledge the guide face stands up to the rim; between it and the side wall
    the rail is solid."""
    inner_x0, corbel_foot = _rail_corbel_foot(tray)
    ledge_end = tray.guide_x0 + tray.rail_width
    under = tray.rail_top - RAIL_THICKNESS
    side = _profile_along_y(((inner_x0, tray.rim_top), (tray.guide_x0, tray.rim_top),
                             (tray.guide_x0, tray.rail_top), (ledge_end, tray.rail_top),
                             (ledge_end, under), (inner_x0, corbel_foot)),
                            tray.y_rear, tray.y_front - tray.wall)
    return _mirrored_pair(side, centre_x) & envelope


def _rail_tabs(layout):
    """A tab on each rail's ledge, against its guide face, that the notch in
    the outer grille's side edge drops over."""
    top = layout.tray.rail_top + layout.grille_outer.tab_height
    return sum((_block(x0, x1, y0, y1, layout.tray.rail_top, top)
                for x0, x1, y0, y1 in scale_tray_rail_tabs(layout)), start=Compound([]))


def _guide_chamfer_section(tray, run, overshoot):
    """(X, Z) of the cutter that bevels the west guide face's top edge from
    the grille's top up to the rim, `run` mm outward per mm up. Inside the
    guide face it stays above the grille's top, clear of the tabs."""
    size, rim, guide_x = tray.guide_chamfer, tray.rim_top, tray.guide_x0
    return ((guide_x, rim - size), (guide_x + overshoot, rim - size),
            (guide_x + overshoot, rim + overshoot), (guide_x - (size + overshoot) * run, rim + overshoot))


def _guide_slope_ramp(tray, overshoot):
    """(Y, Z) of the room the west gentle slope may take: everything above
    a plane rising toward the machine at the slope's own angle, from the
    grille's top at guide_slope_y0, so the slope fades into the 45° chamfer
    instead of ending on a vertical face."""
    size, rim, run, y_full = tray.guide_chamfer, tray.rim_top, tray.guide_slope_run, tray.guide_slope_y0
    y_end = tray.cheek_y1 + overshoot
    return Polygon((y_full - (size + overshoot) * run, rim + overshoot), (y_full, rim - size),
                   (y_full, rim - size - overshoot), (y_end, rim - size - overshoot),
                   (y_end, rim + overshoot), align=None)


def _guide_chamfers(tray, centre_x):
    """Over a sheet grille, which lies under the rim: instead of a step, a
    45° chamfer along each guide face's top edge from the rear to the
    cheeks' front, and the gentler slope over it, full from guide_slope_y0
    forward and fading out toward the machine."""
    overshoot = 1.0
    chamfer = _profile_along_y(_guide_chamfer_section(tray, 1.0, overshoot),
                               tray.y_rear - overshoot, tray.cheek_y1 + overshoot)
    slope_section = _guide_chamfer_section(tray, tray.guide_slope_run, overshoot)
    slope = _profile_along_y(slope_section, tray.y_rear - overshoot, tray.cheek_y1 + overshoot)
    xs = [x for x, _ in slope_section]
    slope &= _section_prism(_guide_slope_ramp(tray, overshoot), min(xs) - overshoot, max(xs) + overshoot)
    return _mirrored_pair(chamfer + slope, centre_x)


def _shoulders(tray, centre_x):
    """Flanges resting on the base plate's side walls, carried back over the
    corner plugs, and the skirts that come down outside the walls to the
    floor's underside: each flange bridges its side wall and its skirt."""
    flange = _block(tray.shoulder_x0, tray.side_play, tray.corner_y0, tray.cheek_y1,
                    tray.shoulder_underside, tray.shoulder_underside + tray.shoulder_thickness)
    skirt = _block(tray.shoulder_x0, tray.skirt_x1, tray.corner_y0, tray.cheek_y1,
                   tray.underside, tray.shoulder_underside)
    return _mirrored_pair(flange + skirt, centre_x)


def _corner_plug_underside_z(tray, y):
    """Z of the plug's 45° underside at Y, falling from corner_y0 to wide_y0."""
    return tray.rim_top - tray.corner_platform - (y - tray.corner_y0)


def _corner_plugs(tray, centre_x):
    """Close the notch between the full-width part and the mouth above the
    machine face's screws: a platform flush with the rim back to corner_y0,
    on a 45° underside rising from the full-width part toward the machine.
    It runs into the narrow part's side wall to fuse with it."""
    section = Polygon((tray.corner_y0, tray.rim_top - tray.corner_platform),
                      (tray.corner_y0, tray.rim_top), (tray.wide_y0, tray.rim_top),
                      (tray.wide_y0, _corner_plug_underside_z(tray, tray.wide_y0)), align=None)
    plug = _section_prism(section, tray.side_play, tray.x0 + tray.wall)
    return _mirrored_pair(plug, centre_x)


def _cheeks(tray, centre_x):
    """Each side of the outer grille's front wall, the tray comes forward
    from its own front wall to the grille's front face, from the skirt's
    outer face to the grille's guide face: the grille's front wall nests
    between the two cheeks. The plate wall runs on inside each cheek in the
    skirt's channel, which the cheek closes round the wall's front end."""
    cheek = _block(tray.shoulder_x0, tray.guide_x0, tray.y_front, tray.cheek_y1,
                   tray.underside, tray.rim_top)
    channel = _block(tray.skirt_x1, tray.side_play, tray.y_front - 1.0, tray.skirt_closure_y0,
                     tray.underside - 1.0, tray.shoulder_underside)
    return _mirrored_pair(cheek - channel, centre_x)


def _shoulder_x_at(tray, z):
    """X of the full-width part's west inner face at height z: the side
    wall up to the shoulder's foot, then the 45° line the shoulder and the
    rail's corbel share."""
    corbel_x0, corbel_foot = _rail_corbel_foot(tray)
    return max(_wide_x(tray, 0.0)[0] + tray.wall, corbel_x0 + z - corbel_foot)


def _overflow_bore_x0(tray):
    """West face of the overflow's bore: clear of the shoulder up to a
    millimetre over the tube's top, so the bore opens into the tub."""
    return _shoulder_x_at(tray, tray.overflow_top + 1.0) + 0.5


def _overflow_tube(tray):
    """A rectangular tube against the west wall, open at overflow_top on
    its three free edges, its bore through the floor. West of the bore the
    tube is solid and runs up into the shoulder, so no slot is left between
    its top and the shoulder's face. Returns the tube and its bore."""
    inner_x0 = _shoulder_x_at(tray, _floor_top(tray))
    y0 = tray.overflow_y - tray.overflow_length / 2.0
    y1 = tray.overflow_y + tray.overflow_length / 2.0
    sunk = _floor_top(tray) - tray.floor / 2.0
    bore_x0 = _overflow_bore_x0(tray)
    tube = (_block(inner_x0, tray.overflow_x1, y0, y1, sunk, tray.overflow_top)
            + _block(inner_x0, bore_x0, y0, y1, sunk, tray.overflow_top + 2.0))
    bore = _block(bore_x0, tray.overflow_x1 - tray.wall, y0 + tray.wall, y1 - tray.wall,
                  tray.underside - 1.0, tray.overflow_top + 1.0)
    return tube, bore


def _kerb_radius(tray):
    return tray.window_diameter / 2.0 + tray.kerb_wall


def _window_and_kerb(tray):
    """The round kerb standing on the floor and the window cut through floor and kerb."""
    floor_top = _floor_top(tray)
    kerb = Pos(0, 0, floor_top) * extrude(scale_circle(_kerb_radius(tray)), tray.kerb_top - floor_top)
    window = Pos(0, 0, tray.underside) * extrude(
        scale_circle(tray.window_diameter / 2.0), tray.kerb_top - tray.underside)
    return kerb, window


def _bumper_tower_x(tray):
    half = tray.bumper_tower_width / 2.0
    return tray.bumper_x - half, tray.bumper_x + half


def _bumper_tower(tray):
    """East rear stop: a tower behind the east brace, from the bed up, that
    carries the TPU cap against the back of the mouth. It runs half a wall
    into the brace to fuse with it."""
    return _block(*_bumper_tower_x(tray), tray.y_rear - tray.bumper_tower_length,
                  tray.y_rear + tray.wall / 2.0, tray.underside, tray.bumper_tower_top)


def build_tray(layout):
    """The unpolished tray in the machine frame."""
    tray = layout.tray
    envelope = _envelope(tray, layout.plate_width)
    cavity = _cavity(tray, layout.plate_width)
    body = envelope - cavity - _end_wall_cuts(tray)
    body += _rails(tray, layout.centre_x, envelope) + _shoulders(tray, layout.centre_x)
    body += _rail_tabs(layout)
    body += _corner_plugs(tray, layout.centre_x) + _cheeks(tray, layout.centre_x)
    if tray.guide_chamfer > 0.0:
        body -= _guide_chamfers(tray, layout.centre_x)
    body = body - _under_slope(tray) + _rear_slope(tray) - _fold_relief(tray)
    body += _bumper_braces(tray) + _bumper_tower(tray) + _purge_splitter(tray)
    kerb, window = _window_and_kerb(tray)
    tube, bore = _overflow_tube(tray)
    return body + kerb + tube - window - bore


def _scale_tops(layout):
    """Top of each part of the scale that stands under the floor, by name."""
    box = layout.box
    return {
        "the adapter": layout.adapter.top,
        "the PCB box lid and its bar over the cell": box.wall_top + box.lid_plate,
    }


def _refuse_misfit(layout):
    """Refuse a layout that would not go into the machine or would sit on the scale."""
    tray = layout.tray
    if tray.wide_y0 < measured("scale_vis_facade_saillie"):
        reject(f"the full-width part starts at Y {tray.wide_y0}, on the machine face's screw heads "
               f"(out to Y {measured('scale_vis_facade_saillie')})")
    # Pushed past home, the tray travels until the flanges meet the machine
    # face, corner_y0: the plug's underside that then stands over the heads'
    # front is the one drawn corner_y0 further from the face.
    screw_top = measured("scale_vis_facade_plaque_haut") + SCREW_CLEARANCE
    over_heads = _corner_plug_underside_z(tray, measured("scale_vis_facade_saillie") + tray.corner_y0)
    if over_heads < screw_top:
        reject(f"pushed in until the flanges meet the machine face, the corner plugs' underside "
               f"comes down to Z {over_heads} over the screws (top "
               f"{measured('scale_vis_facade_plaque_haut')}) plus {SCREW_CLEARANCE}: "
               "thin the platform or bring corner_y0 closer to the face")
    if tray.floor != tray.wall:
        reject(f"floor {tray.floor} and wall {tray.wall} differ: the tub is one section offset "
               "by a single thickness, so set them equal")
    ceiling = measured("scale_bouche_plafond")
    if tray.rim_top > ceiling - MOUTH_CEILING_CLEARANCE:
        reject(f"rim top {tray.rim_top} leaves under {MOUTH_CEILING_CLEARANCE} mm below the mouth's "
               f"ceiling at {ceiling}: lower it to {ceiling - MOUTH_CEILING_CLEARANCE} or less")
    highest, top = max(_scale_tops(layout).items(), key=lambda item: item[1])
    lowest = top + SCALE_CLEARANCE
    if tray.underside < lowest:
        reject(f"floor underside {tray.underside} would rub {highest} (top at "
               f"{top}): raise it to {lowest} or more")
    front_lip = measured("scale_tole_rebord_avant") + FRONT_LIP_CLEARANCE
    if tray.underside < front_lip:
        reject(f"floor underside {tray.underside} would catch the front lip on the way in: "
               f"raise it to {front_lip} or more")
    half_mouth = measured("scale_bouche_largeur") / 2.0
    if tray.x0 < layout.centre_x - half_mouth or tray.x1 > layout.centre_x + half_mouth:
        reject(f"tray body X {tray.x0}..{tray.x1} is wider than the {2 * half_mouth} mm mouth")
    rear_reach = -measured("scale_bouche_profondeur") + measured("scale_taquet_saillie")
    if tray.y_rear < rear_reach:
        reject(f"tray rear at Y {tray.y_rear} runs into the left bumper at Y {rear_reach}")
    cap_end = tray.y_rear - tray.bumper_tower_length - tray.bumper_cap
    if cap_end < -measured("scale_bouche_profondeur"):
        reject(f"the east cap ends at Y {cap_end}, past the back of the mouth: "
               "shorten the tower")
    _refuse_slope_inside_out(layout)
    _refuse_splitter_off_jet(layout)
    _refuse_kerb_off_floor(layout)
    _refuse_overflow_misfit(layout)


def _refuse_overflow_misfit(layout):
    """The overflow must hold the water under the cup grille's drip ring
    while it runs, and keep a bore."""
    tray = layout.tray
    ring = layout.grille_inner.drip_ring_bottom
    if tray.overflow_top + OVERFLOW_HEAD > ring - OVERFLOW_RING_CLEARANCE:
        reject(f"overflow top {tray.overflow_top} plus {OVERFLOW_HEAD} mm of head leaves under "
               f"{OVERFLOW_RING_CLEARANCE} mm to the drip ring (Z {ring}): lower it")
    if tray.overflow_x1 - tray.wall <= _overflow_bore_x0(tray):
        reject(f"overflow tube out to X {tray.overflow_x1} leaves no bore east of the shoulder "
               f"(X {_overflow_bore_x0(tray)}): widen it")


def _refuse_slope_inside_out(layout):
    """The slope's outer face must reach the bed behind the top face's foot."""
    tray = layout.tray
    if _slope_outer_foot_y(tray) > _slope_foot_y(tray):
        reject(f"the slope's outer face reaches the bed at Y {_slope_outer_foot_y(tray)}, in front of "
               f"its top face's foot ({_slope_foot_y(tray)}): lengthen the land or shorten the return")


def _refuse_splitter_off_jet(layout):
    """The purge outlet's axis must fall on the slope, JET_MARGIN or more
    from the land's edge, where the ridge starts, and from the slope's foot."""
    tray = layout.tray
    outlet_y = tray.purge[1]
    if outlet_y - _land_edge_y(tray) < JET_MARGIN or _slope_foot_y(tray) - outlet_y < JET_MARGIN:
        reject(f"the purge outlet's axis (Y {outlet_y}) falls within {JET_MARGIN} mm of the land's "
               f"edge ({_land_edge_y(tray)}) or the slope's foot ({_slope_foot_y(tray)})")


def _refuse_kerb_off_floor(layout):
    """The window's kerb must stand on the flat floor, clear of the slope,
    the splitter and the side walls."""
    tray = layout.tray
    reach = _kerb_radius(tray)
    axis_x, axis_y = layout.axis
    flat_rear = max(_slope_foot_y(tray), _purge_splitter(tray).bounding_box().max.Y)
    inner_x0, inner_x1 = tray.x0 + tray.wall, tray.x1 - tray.wall
    if axis_y - reach < flat_rear or axis_x - reach < inner_x0 or axis_x + reach > inner_x1:
        reject(f"the window's kerb (radius {reach} on the axis) leaves the floor's flat "
               f"(X {inner_x0}..{inner_x1}, Y from {flat_rear})")


def _chamfer_faces_down_in_print(edge, faces):
    """True if a chamfer on this edge would look more than 45° downward once
    the tray lies on its floor."""
    point = edge.center()
    bisector = (faces[0].normal_at(point) + faces[1].normal_at(point)).normalized()
    return -bisector.dot(PRINT_UP) > math.sin(math.radians(45.0)) + 1e-6


def _acute(edge, faces):
    """True where the two faces meet at under 90° of material: a chamfer
    there leaves a sliver thinner than the knife it was meant to blunt."""
    point = edge.center()
    return faces[0].normal_at(point).dot(faces[1].normal_at(point)) < -1e-6


def _flat_in(low, high, value):
    return abs(low - value) < 1e-3 and abs(high - value) < 1e-3


def _mating(edge, layout, kerb_box):
    """Edges lying in a face another part bears on or slides along: shoulder
    undersides, the outer faces of the side walls that locate the tray between
    the plate's walls, rail and front wall tops, the inner top edges that
    guide the outer grille in, the rail tabs the grille's notches drop over,
    the bumper tower under its cap, and the kerb
    and window."""
    tray, plate_width = layout.tray, layout.plate_width
    tab_height = layout.grille_outer.tab_height
    box = edge.bounding_box()
    tower_x0, tower_x1 = _bumper_tower_x(tray)
    if (box.max.Y <= tray.y_rear + 1e-3 and box.max.Z <= tray.bumper_tower_top + 1e-3
            and box.min.X >= tower_x0 - 1e-3 and box.max.X <= tower_x1 + 1e-3):
        return True
    if any(box.min.X >= x0 - 1e-3 and box.max.X <= x1 + 1e-3
           and box.min.Y >= y0 - 1e-3 and box.max.Y <= y1 + 1e-3
           and box.min.Z >= tray.rail_top - 1e-3 and box.max.Z <= tray.rail_top + tab_height + 1e-3
           for x0, x1, y0, y1 in scale_tray_rail_tabs(layout)):
        return True
    if any(_flat_in(box.min.Z, box.max.Z, z) for z in (tray.shoulder_underside, tray.rail_top)):
        return True
    if any(_flat_in(box.min.X, box.max.X, x) for x in (tray.side_play, plate_width - tray.side_play)):
        return True
    guides_x = (tray.guide_x0, tray.guide_x1)
    on_guide = any(_flat_in(box.min.X, box.max.X, x) for x in guides_x)
    if on_guide and _flat_in(box.min.Z, box.max.Z, tray.rim_top):
        return True
    # Over a sheet grille, every edge of the guide faces' chamfers and slopes: a second
    # chamfer on them would bite into the guide face under the grille's top.
    size = tray.guide_chamfer
    width = size * tray.guide_slope_run
    in_chamfer_band = any(box.min.X >= x0 - 1e-3 and box.max.X <= x1 + 1e-3
                          for x0, x1 in ((tray.guide_x0 - width, tray.guide_x0),
                                         (tray.guide_x1, tray.guide_x1 + width)))
    if size > 0.0 and in_chamfer_band and box.min.Z >= tray.rim_top - size - 1e-3:
        return True
    # The cheeks' inner faces, square against the grille's front wall's ends,
    # and the notch's sides in the rear wall, square beside the grille's corners.
    if on_guide and (box.min.Y >= tray.y_front - 1e-3 or box.max.Y <= tray.y_rear + tray.wall + 1e-3):
        return True
    return (box.min.Z >= tray.underside - 1e-3 and box.max.Z <= tray.kerb_top + 1e-3
            and box.min.X >= kerb_box.min.X - 1e-3 and box.max.X <= kerb_box.max.X + 1e-3
            and box.min.Y >= kerb_box.min.Y - 1e-3 and box.max.Y <= kerb_box.max.Y + 1e-3)


def _thins_corner_plug(edge, tray, size):
    """The corner plug's platform edge against the machine face, where a
    chamfer of `size` would leave the plug's end under 1 mm thick between it
    and the 45° underside: over a sheet grille the platform is 1.3 tall."""
    box = edge.bounding_box()
    return (tray.corner_platform - size < 1.0
            and _flat_in(box.min.Y, box.max.Y, tray.corner_y0)
            and _flat_in(box.min.Z, box.max.Z, tray.rim_top))


def _polish_edges(body, layout, size):
    """Straight convex edges that no part bears on, that do not lie in the
    floor's underside (the bed), and whose chamfer of `size` prints without
    thinning the part. Curved edges are all mating (window, kerb)."""
    tray = layout.tray
    kerb_box = scale_circle(_kerb_radius(tray)).bounding_box()
    return [edge for edge, faces in faces_by_edge(body).items()
            if edge.geom_type == GeomType.LINE
            and len(faces) == 2
            and not _thins_corner_plug(edge, tray, size)
            and is_convex(edge, faces[0], faces[1])
            and not _flat_in(edge.bounding_box().min.Z, edge.bounding_box().max.Z, tray.underside)
            and not _mating(edge, layout, kerb_box)
            and not _acute(edge, faces)
            and not _chamfer_faces_down_in_print(edge, faces)]


@part
def scale_tray(edge_chamfer=1.0, sheet_grille=False, draft=False):
    """
    Drip tray of the scale: one flat floor over the scale, a 45° rear slope open underneath for the cable, a ridge splitting the purge either side of the window's kerb, rails for the outer grille.

    edge_chamfer: size of the 45° chamfer on the exposed outer edges
    sheet_grille: for the 1 mm stainless outer grille instead of the printed one
    """
    layout = scale_layout(outer_sheet=sheet_grille)
    _refuse_misfit(layout)
    body = build_tray(layout)
    if not draft:
        body = polish(body, _polish_edges(body, layout, edge_chamfer), edge_chamfer)
    return scale_frame(body)
