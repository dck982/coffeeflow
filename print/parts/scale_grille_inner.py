from nurb import *

from system import (scale_flip, scale_frame, scale_grille_inner_drip_ring,
                    scale_grille_inner_finger_holes, scale_grille_inner_seat_boss,
                    scale_grille_inner_slot_cutters, scale_grille_inner_slots, scale_layout)


def _plate(axis, width, length, z0, thickness, corner_chamfer, edge_chamfer, draft):
    """The rectangular plate, its underside rim chamfered; the top face stays flat for the bed."""
    plate = Pos(axis[0], axis[1], z0) * Box(width, length, thickness, align=(Align.CENTER, Align.CENTER, Align.MIN))
    plate = chamfer(plate.edges().filter_by(Axis.Z), corner_chamfer)
    if draft:
        return plate
    underside_rim = plate.edges().filter_by(
        lambda edge: edge.bounding_box().max.Z < z0 + 0.01)
    return polish(plate, underside_rim, edge_chamfer)


@part
def scale_grille_inner(slot_width=3.0, slot_web=2.5, max_slot_length=25.0,
                       corner_chamfer=4.0, underside_chamfer=1.0, draft=False):
    """
    Cup grille that sits on the tower's magnets; solid over the kerb, rows of drain slots around it.

    slot_width: width of each drain slot
    slot_web: solid strip between two slots, side by side or end to end
    max_slot_length: longest slot before it is split in two with a web between
    corner_chamfer: size of the chamfer on the plate's four vertical corners
    underside_chamfer: chamfer along the plate's underside outline
    """
    layout = scale_layout()
    axis_x, axis_y = layout.axis
    grille = layout.grille_inner
    underside = grille.top - grille.thickness

    body = _plate(layout.axis, grille.width, grille.length, underside, grille.thickness,
                  corner_chamfer, underside_chamfer, draft)

    # No push-out hole over the magnets: the plate's top is where the water
    # runs. The magnets stay for good.
    body += scale_grille_inner_seat_boss(layout, underside)
    body += scale_grille_inner_drip_ring(layout, underside)

    # Drain slots and finger holes cut through the plate only.
    slots = scale_grille_inner_slots(grille, corner_chamfer, slot_width, slot_web, max_slot_length)
    body -= scale_grille_inner_slot_cutters(layout.axis, underside - 0.01, grille.thickness + 0.02, slot_width, slots)
    finger_x, finger_y = scale_grille_inner_finger_holes(grille)
    for sign in (-1.0, 1.0):
        body -= Pos(axis_x + sign * finger_x, axis_y - sign * finger_y, underside - 0.01) * Cylinder(
            grille.finger_hole_diameter / 2.0, grille.thickness + 0.02, align=(Align.CENTER, Align.CENTER, Align.MIN))

    return scale_flip(scale_frame(body))
