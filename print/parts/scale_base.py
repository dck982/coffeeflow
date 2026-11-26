from nurb import *

from system import (
    AMIN, CMIN, INSERT_M2, add_heat_insert_against, cable_tie_tower, scale_frame, scale_layout,
)

CHAMFER = 1.0
# How far the pilot holes and cutters overshoot a face so the cut is clean.
OVERSHOOT = 1.0
# Plastic round the lid's nut pockets, and play round the lid's pads in
# their recesses in the floor.
NUT_WALL = 1.2
PAD_PLAY = 0.2
# The trench under the cell: floor left under it, and where it starts along
# X, east of the adapter's flat (109.5), clear of the nose landing. The resin
# on the cell starts at about X 118.
TRENCH_FLOOR = 1.0
TRENCH_X0 = 110.0
# How much wider than the cell the pad, and the trench in line with it, are
# each side.
PAD_MARGIN = 3.0


def block(x0, x1, y0, y1, z0, z1):
    """Axis-aligned box from its six faces, in the machine frame."""
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _vertical_corners(solid):
    """The vertical edges of a box-like solid, which get the 1 mm corner chamfer."""
    return solid.edges().filter_by(Axis.Z)


def nut_size():
    """Across flats and across corners of the M3 locknut's hex pocket."""
    flats = measured("scale_ecrou_plats") + 0.3
    return flats, flats * 2.0 / 3.0 ** 0.5


def lid_pads(layout):
    """Footprints (x0, x1, y0, y1) of the lid's two nut towers, the one beside
    the PCB box and the one south of the cell, each `NUT_WALL` round the hex
    (corners along X). The one beside the box stops at the skirt's inner face,
    clear of the box wall."""
    x = layout.box
    flats, corners = nut_size()
    reach_x, reach_y = corners / 2.0 + NUT_WALL, flats / 2.0 + NUT_WALL
    skirt_inner = x.inner_y1 + x.wall + x.lid_play
    return tuple(
        (hole_x - reach_x, hole_x + reach_x, max(hole_y - reach_y, skirt_inner), hole_y + reach_y)
        for hole_x, hole_y in layout.base.lid_screw_holes
    )


def lid_pad_levels(layout):
    """Bottom of the lid's pads (in the floor's recess) and top (the nut's)."""
    b = layout.base
    nut_bottom = b.nut_boss_top - b.nut_pocket_depth
    return b.floor_top - b.lid_pad_recess, nut_bottom + measured("scale_ecrou_hauteur")


def _pad_recesses(layout):
    """The floor's recess under each of the lid's pads, `PAD_PLAY` round it,
    except toward the PCB box, whose wall must keep its footing."""
    b, x = layout.base, layout.box
    box_y1 = x.inner_y1 + x.wall
    bottom, _ = lid_pad_levels(layout)
    return [
        block(x0 - PAD_PLAY, x1 + PAD_PLAY, max(y0 - PAD_PLAY, box_y1), y1 + PAD_PLAY,
              bottom, b.floor_top + OVERSHOOT)
        for x0, x1, y0, y1 in lid_pads(layout)
    ]


def _base_nuts(layout):
    """The screw holes whose nut sits in the base, not in the lid."""
    b = layout.base
    return [hole for hole in b.screw_holes if hole not in b.lid_screw_holes]


def _floor_plate(layout, draft):
    """Floor slab, reaching back to the rear lip east of `rear_x0` where it
    carries the cable saddle, chamfered on every convex edge except the bed
    face and the concave corner of the step."""
    b = layout.base
    outline = [
        (b.x0, b.y0), (b.rear_x0, b.y0), (b.rear_x0, b.rear_y0),
        (b.x1, b.rear_y0), (b.x1, b.y1), (b.x0, b.y1),
    ]
    plate = extrude(Polygon(*outline, align=None), b.floor_top)
    if draft:
        return plate
    concave = concave_edges(plate)

    def exposed_edge(edge):
        return edge.bounding_box().max.Z > b.floor_top / 2.0 and edge not in concave

    return polish(plate, plate.edges().filter_by(exposed_edge), CHAMFER)


def _cable_saddle(layout, notch_width, draft):
    """Post with a groove across its top, along Y, for the bus cable, and a
    window through it along X under the groove for a cable tie, which goes
    round the cable at right angles to it."""
    b = layout.base
    chamfer = CHAMFER
    outline = [
        (b.saddle_x0 + chamfer, b.saddle_y0), (b.saddle_x1 - chamfer, b.saddle_y0),
        (b.saddle_x1, b.saddle_y0 + chamfer), (b.saddle_x1, b.saddle_y1),
        (b.saddle_x0, b.saddle_y1), (b.saddle_x0, b.saddle_y0 + chamfer),
    ]
    post = extrude(Polygon(*outline, align=None), b.saddle_top)
    if draft:
        post = block(b.saddle_x0, b.saddle_x1, b.saddle_y0, b.saddle_y1, 0.0, b.saddle_top)

    centre_x = (b.saddle_x0 + b.saddle_x1) / 2.0
    groove = block(
        centre_x - notch_width / 2.0, centre_x + notch_width / 2.0,
        b.saddle_y0 - OVERSHOOT, b.saddle_y1 + OVERSHOOT,
        b.saddle_top - b.saddle_notch_depth, b.saddle_top + OVERSHOOT,
    )
    centre_y = (b.saddle_y0 + b.saddle_y1) / 2.0
    tie_window = block(
        b.saddle_x0 - OVERSHOOT, b.saddle_x1 + OVERSHOOT,
        centre_y - b.saddle_tie_width / 2.0, centre_y + b.saddle_tie_width / 2.0,
        b.saddle_tie_bottom, b.saddle_tie_bottom + b.saddle_tie_height,
    )
    return post - groove - tie_window


def _pad(layout):
    """Raised pad under the cell's fixed end."""
    b, c = layout.base, layout.cell
    return block(b.pad_x0, c.x1 + 2.0, c.y0 - PAD_MARGIN, c.y1 + PAD_MARGIN, b.floor_top - 0.5, c.z0)


def _nose_landing(layout, travel, length):
    """The cell's downward stop: a landing on the floor under the cell's loaded
    end, from 1 mm past its tip over `length` toward the fixed end, as wide as
    the pad, its top `travel` under the cell. The cell comes down onto it at
    about 1.25 kg (0.64 mm/kg at the tip hole) with 0.8 of travel."""
    b, c = layout.base, layout.cell
    return block(c.x0 - 1.0, c.x0 - 1.0 + length, c.y0 - PAD_MARGIN, c.y1 + PAD_MARGIN,
                 b.floor_top - 0.5, c.z0 - travel)


def _cell_trench(layout):
    """The floor thinned to `TRENCH_FLOOR` under the cell, from `TRENCH_X0`
    to the pad, as wide as the pad: the resin over the
    gauges stands about 1 mm proud of the cell's underside, the 1 mm the cell
    stands over the floor, and touched it at rest."""
    b, c = layout.base, layout.cell
    return block(TRENCH_X0, b.pad_x0, c.y0 - PAD_MARGIN, c.y1 + PAD_MARGIN,
                 TRENCH_FLOOR, b.floor_top + OVERSHOOT)


def _countersinks(layout):
    """Cutters for the two M4 countersunk screws, entering from the bed face:
    head 0.3 mm below flush, 90 degree cone, clearance hole above it."""
    c = layout.cell
    head = measured("vis_fraisee_m4_tete")
    clearance = 4.5
    sunk = 0.3
    cone_height = (head - clearance) / 2.0
    cutters = []
    for x in c.fixed_xs:
        y = layout.axis[1]
        shaft = Pos(x, y, -OVERSHOOT) * Cylinder(clearance / 2.0, c.z0 + 2 * OVERSHOOT, align=CMIN)
        well = Pos(x, y, -OVERSHOOT) * Cylinder(head / 2.0, sunk + OVERSHOOT, align=CMIN)
        cone = Pos(x, y, sunk) * Cone(head / 2.0, clearance / 2.0, cone_height, align=CMIN)
        cutters += [shaft, well, cone]
    return cutters


def _nut_bosses(layout, draft):
    """Round boss around each nut the base holds, top rim chamfered. It rises
    from the bed and is cut to the floor's outline, so a boss near the
    floor's edge fills the floor's chamfer instead of overhanging it."""
    b = layout.base
    radius = b.nut_boss_diameter / 2.0
    footprint = block(b.x0, b.x1, b.y0, b.y1, 0.0, b.nut_boss_top)
    bosses = []
    for x, y in _base_nuts(layout):
        boss = footprint & (Pos(x, y, 0.0) * Cylinder(radius, b.nut_boss_top, align=CMIN))
        if not draft:
            # Only the round rim: a straight top edge would end against the
            # floor's chamfer, where a chamfer leaves slivers.
            boss = polish(boss, boss.edges().filter_by(
                lambda e: e.bounding_box().min.Z > b.nut_boss_top - 0.01
                and e.geom_type == GeomType.CIRCLE), CHAMFER)
        bosses.append(boss)
    return bosses


def _screw_holes(layout):
    """Cutters for the three M3 screws: clearance through the floor, and for
    the one whose nut the base holds, through its boss with a hex pocket in
    the boss's top that holds the nut while the screw is driven from under
    the plate. The other two nuts sit in the lid."""
    b = layout.base
    clearance = measured("vis_passage")
    hex_face = RegularPolygon(nut_size()[0] / 2.0, 6, major_radius=False)
    pocket_bottom = b.nut_boss_top - b.nut_pocket_depth
    cutters = []
    for x, y in b.screw_holes:
        cutters.append(Pos(x, y, -OVERSHOOT) * Cylinder(clearance / 2.0, b.nut_boss_top + 2 * OVERSHOOT, align=CMIN))
    for x, y in _base_nuts(layout):
        cutters.append(Pos(x, y, pocket_bottom) * extrude(hex_face, b.nut_pocket_depth + OVERSHOOT))
    return cutters


def _pcb_box_outer(layout, draft):
    """Outer shell of the PCB box, vertical corners chamfered."""
    x = layout.box
    outer = block(
        x.inner_x0 - x.wall, x.inner_x1 + x.wall, x.inner_y0 - x.wall, x.inner_y1 + x.wall,
        x.floor_top, x.wall_top,
    )
    return outer if draft else polish(outer, _vertical_corners(outer), CHAMFER)


def _wire_notches(layout):
    """U-shaped notch through each X-end wall, round at the bottom."""
    x = layout.box
    radius = x.notch_width / 2.0
    centre_z = x.notch_bottom + radius
    x0, x1 = x.inner_x0 - x.wall - OVERSHOOT, x.inner_x1 + x.wall + OVERSHOOT
    slot = block(x0, x1, x.notch_y - radius, x.notch_y + radius, centre_z, x.wall_top + OVERSHOOT)
    round_bottom = Pos(x0, x.notch_y, centre_z) * Rot(0, 90, 0) * Cylinder(radius, x1 - x0, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return slot + round_bottom


def _pcb_box(layout, ledge_depth, ledge_length, rib_outside, draft):
    """Open-top box: walls, wire notches, two M2 insert bosses under the PCB's
    -Y edge, a ledge under its +Y edge and a rib under each short edge, below
    the terminal blocks."""
    x = layout.box
    outer = _pcb_box_outer(layout, draft)
    cavity = block(x.inner_x0, x.inner_x1, x.inner_y0, x.inner_y1, x.floor_top, x.wall_top + OVERSHOOT)
    walls = outer - cavity - _wire_notches(layout)

    boss_height = x.pcb_underside - x.floor_top
    for hole_x, hole_y in x.pcb_holes:
        walls = add_heat_insert_against(
            walls, outer, hole_x, hole_y, (hole_x, x.inner_y0), x.floor_top, boss_height, INSERT_M2
        )

    pcb_middle_x = (x.pcb_x0 + x.pcb_x1) / 2.0
    ledge = block(
        pcb_middle_x - ledge_length / 2.0, pcb_middle_x + ledge_length / 2.0,
        x.inner_y1 - ledge_depth, x.inner_y1 + x.wall / 2.0,
        x.floor_top - 0.5, x.pcb_underside,
    )
    # The terminal pads start 2.5 mm in from each short edge: the rib only
    # reaches ledge_depth under the board.
    pcb_middle_y = (x.pcb_y0 + x.pcb_y1) / 2.0
    y0, y1 = pcb_middle_y - ledge_length / 2.0, pcb_middle_y + ledge_length / 2.0
    ribs = [
        block(x.pcb_x0 - rib_outside, x.pcb_x0 + ledge_depth, y0, y1, x.floor_top - 0.5, x.pcb_underside),
        block(x.pcb_x1 - ledge_depth, x.pcb_x1 + rib_outside, y0, y1, x.floor_top - 0.5, x.pcb_underside),
    ]
    return walls + ledge + ribs[0] + ribs[1]


def _tie_towers(layout):
    """Two cable tie arches that hold the cell's wires along the corridor
    between the PCB box and the cell, on their way to J2."""
    b = layout.base
    towers = [cable_tie_tower(x, y, b.tie_tower_height + 0.5, b.floor_top - 0.5)
              for x, y in b.tie_towers]
    return towers[0] + towers[1]


@part
def scale_base(
    ledge_depth=1.2,
    ledge_length=10.0,
    rib_outside=2.0,
    saddle_groove_width=5.0,
    nose_travel=0.8,
    nose_landing_length=12.0,
    draft=False,
):
    """Base of the drip tray scale: floor on the base plate, pad for the load
    cell, the landing under the cell's nose (its downward stop), the PCB box
    and the cable saddle. Prints upright. The cell's upward stop is the lid's bar.

    ledge_depth: how far the PCB's rest ledge and the two ribs reach under the board
    ledge_length: length of the ledge and of each rib, centred on the PCB
    rib_outside: how far each rib under a terminal block extends past the board's edge
    saddle_groove_width: width of the groove across the cable saddle's top
    nose_travel: how far the cell's loaded end can go down before it lands (whole 0.2 mm layers under the cell's 1 mm)
    nose_landing_length: how far the landing under the cell's nose reaches from its tip toward the fixed end
    """
    layout = scale_layout()
    body = _floor_plate(layout, draft)
    body += _cable_saddle(layout, saddle_groove_width, draft)
    body += _pad(layout)
    body += _nose_landing(layout, nose_travel, nose_landing_length)
    body += _pcb_box(layout, ledge_depth, ledge_length, rib_outside, draft)
    body += _tie_towers(layout)
    for boss in _nut_bosses(layout, draft):
        body += boss
    body -= _cell_trench(layout)
    for cutter in _countersinks(layout) + _screw_holes(layout) + _pad_recesses(layout):
        body -= cutter
    return scale_frame(body)
