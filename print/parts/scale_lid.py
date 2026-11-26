from nurb import *

from parts.scale_base import CHAMFER, OVERSHOOT, block, lid_pad_levels, lid_pads, nut_size
from system import CMIN, scale_flip, scale_frame, scale_layout

# Layer height the lid prints at.
LAYER = 0.2


def _outline(layout, margin):
    """The PCB box's outer footprint grown by `margin` all round: (x0, x1, y0, y1)."""
    x = layout.box
    return (
        x.inner_x0 - x.wall - margin, x.inner_x1 + x.wall + margin,
        x.inner_y0 - x.wall - margin, x.inner_y1 + x.wall + margin,
    )


def _wire_slots(layout, gap, slot_height):
    """Slot through each X-end skirt, from the skirt's bottom edge, in line
    with the box's wall notches."""
    x = layout.box
    outer_x0, outer_x1, _, _ = _outline(layout, gap + x.lid_skirt)
    inner_x0, inner_x1, _, _ = _outline(layout, gap)
    half = x.notch_width / 2.0
    z0, z1 = x.lid_skirt_bottom - OVERSHOOT, x.notch_bottom + slot_height
    west = block(outer_x0 - OVERSHOOT, inner_x0 + OVERSHOOT, x.notch_y - half, x.notch_y + half, z0, z1)
    east = block(inner_x1 - OVERSHOOT, outer_x1 + OVERSHOOT, x.notch_y - half, x.notch_y + half, z0, z1)
    return west + east


def _skirt_inner_y(layout):
    """Y of the inner face of the lid's +Y skirt."""
    x = layout.box
    return x.inner_y1 + x.wall + x.lid_play


def _roof(layout, top):
    """A plate `lid_roof` thick, its top flush with the lid's, from the lid's
    +Y skirt over the cell to the far nut tower, as wide as from the bar to
    the towers' east faces. It lies on the bed with the lid's plate as printed."""
    x = layout.box
    towers = lid_pads(layout)
    x1 = max(tower[1] for tower in towers)
    y1 = max(tower[3] for tower in towers)
    return block(x.bar_x0, x1, _skirt_inner_y(layout), y1, top - x.lid_roof, top)


def _bar(layout, top):
    """The cell's upward stop: a bar under the roof, across its whole length,
    `bar_gap` over the cell's top."""
    x, c = layout.box, layout.cell
    roof_y1 = max(tower[3] for tower in lid_pads(layout))
    return block(x.bar_x0, x.bar_x1, _skirt_inner_y(layout), roof_y1, c.z1 + x.bar_gap, top)


def _resin_pocket(layout, top, depth, margin):
    """Pocket in the roof's underside over the resin on the cell's top, from
    the bar's east face out through the roof's east end: the roof keeps its
    full thickness only at the bar, and the resin, which spills over the
    cell's edges, gets `margin` of room each side in Y."""
    x, c = layout.box, layout.cell
    x1 = max(tower[1] for tower in lid_pads(layout))
    underside = top - x.lid_roof
    return block(x.bar_x1, x1 + OVERSHOOT, c.y0 - margin, c.y1 + margin,
                 underside - OVERSHOOT, underside + depth)


def _towers(layout, top):
    """The two nut towers, from the pads standing in the base's recesses up
    to the lid's top: as printed, they rise straight from the bed."""
    pad_bottom, _ = lid_pad_levels(layout)
    return [block(x0, x1, y0, y1, pad_bottom, top) for x0, x1, y0, y1 in lid_pads(layout)]


def _nut_well(x, y, nut_bottom, pad_bottom, top):
    """Hex well from the nut's seat up through the top, so the nut drops in
    from above, and the screw's clearance down through the tower's floor.
    The floor prints upside down, as a bridge over the well: its two layers
    next to the nut are a slot along X, then a slot along Y across it, so
    each layer bridges only what the one before laid (the stepped bridge)."""
    flats, corners = nut_size()
    half = measured("vis_passage") / 2.0
    hex_face = RegularPolygon(flats / 2.0, 6, major_radius=False)

    def hex_between(z0, z1):
        return Pos(x, y, z0) * extrude(hex_face, z1 - z0)

    first_z, second_z = nut_bottom - LAYER, nut_bottom - 2 * LAYER
    first = hex_between(first_z, nut_bottom) & block(
        x - corners / 2.0, x + corners / 2.0, y - half, y + half, first_z, nut_bottom)
    second = hex_between(second_z, first_z) & block(
        x - half, x + half, y - flats / 2.0, y + flats / 2.0, second_z, first_z)
    shaft = Pos(x, y, pad_bottom - OVERSHOOT) * Cylinder(
        half, second_z - pad_bottom + OVERSHOOT, align=CMIN)
    return hex_between(nut_bottom, top + OVERSHOOT) + first + second + shaft


def _nut_wells(layout, top):
    """The wells of the lid's two nuts, one per tower."""
    b = layout.base
    pad_bottom, _ = lid_pad_levels(layout)
    nut_bottom = b.nut_boss_top - b.nut_pocket_depth
    return [_nut_well(x, y, nut_bottom, pad_bottom, top) for x, y in b.lid_screw_holes]


def _roof_corners(body, layout):
    """The vertical edges at the roof's two free corners, away from the box."""
    x = layout.box
    towers = lid_pads(layout)
    corners = [(x.bar_x0, max(t[3] for t in towers)), (max(t[1] for t in towers), max(t[3] for t in towers))]

    def at_corner(edge):
        centre = edge.center()
        return any(abs(centre.X - cx) < 0.01 and abs(centre.Y - cy) < 0.01 for cx, cy in corners)

    return body.edges().filter_by(Axis.Z).filter_by(at_corner)


@part
def scale_lid(fit_gap=None, slot_height=4.0, resin_pocket_depth=0.4, resin_pocket_margin=3.0, draft=False):
    """Cap over the scale's PCB box: a plate with a skirt that slips over the
    box walls, and a roof over the load cell with a bar under it, the cell's
    upward stop. Two hollow towers hold the nuts of the base's two east
    screws, which hold the lid down. Prints upside down on its plate.

    fit_gap: gap between the box walls and the skirt, per side (default: layout lid_play)
    slot_height: how far the wire slots rise above the box's wall notch bottom
    resin_pocket_depth: how much thinner the roof is over the resin on the cell (whole 0.2 mm layers)
    resin_pocket_margin: room the pocket leaves each side of the cell for resin spilling over its edges
    """
    layout = scale_layout()
    x = layout.box
    gap = x.lid_play if fit_gap is None else fit_gap
    top = x.wall_top + x.lid_plate

    x0, x1, y0, y1 = _outline(layout, gap + x.lid_skirt)
    cap = block(x0, x1, y0, y1, x.lid_skirt_bottom, top)
    if not draft:
        cap = polish(cap, cap.edges().filter_by(Axis.Z), CHAMFER)

    inner_x0, inner_x1, inner_y0, inner_y1 = _outline(layout, gap)
    hollow = block(inner_x0, inner_x1, inner_y0, inner_y1, x.lid_skirt_bottom - OVERSHOOT, x.wall_top)
    body = cap - hollow - _wire_slots(layout, gap, slot_height)
    body += _roof(layout, top) + _bar(layout, top)
    for tower in _towers(layout, top):
        body += tower
    if not draft:
        body = polish(body, _roof_corners(body, layout), CHAMFER)
    body -= _resin_pocket(layout, top, resin_pocket_depth, resin_pocket_margin)
    for cutter in _nut_wells(layout, top):
        body -= cutter
    return scale_flip(scale_frame(body))
