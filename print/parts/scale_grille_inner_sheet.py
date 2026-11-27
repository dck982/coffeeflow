import math

from nurb import *

from system import (scale_frame, scale_grille_inner_finger_holes, scale_grille_inner_slot_cutters,
                    scale_grille_inner_slots, scale_grille_inner_studs, scale_layout)


def _plate(layout, corner_chamfer):
    """The flat sheet, as wide and long as the printed grille, its top where
    the printed grille's is."""
    grille, sheet = layout.grille_inner, layout.grille_inner_sheet
    underside = grille.top - sheet.thickness
    plate = Pos(*layout.axis, underside) * Box(
        grille.width, grille.length, sheet.thickness, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return chamfer(plate.edges().filter_by(Axis.Z), corner_chamfer), underside


def _refuse_studs_near_edges(layout, slots, slot_width, corner_chamfer):
    """Each stud's hole must keep PEM's least distance from its centre to any
    edge: the outline, the finger holes and the slots."""
    grille = layout.grille_inner
    least = measured("pem_fhp_m3_bord_min")
    axis_x, axis_y = layout.axis
    finger_x, finger_y = scale_grille_inner_finger_holes(grille)
    for stud_x, stud_y in scale_grille_inner_studs(layout):
        x, y = stud_x - axis_x, stud_y - axis_y
        room = [grille.width / 2.0 - abs(x), grille.length / 2.0 - abs(y),
                (grille.width / 2.0 + grille.length / 2.0 - corner_chamfer - abs(x) - abs(y)) / math.sqrt(2.0)]
        for sign in (-1.0, 1.0):
            room.append(math.hypot(x - sign * finger_x, y + sign * finger_y) - grille.finger_hole_diameter / 2.0)
        for slot_x, slot_y, length, along_y in slots:
            half = length / 2.0 - slot_width / 2.0
            along, across = (y - slot_y, x - slot_x) if along_y else (x - slot_x, y - slot_y)
            room.append(math.hypot(max(abs(along) - half, 0.0), across) - slot_width / 2.0)
        if min(room) < least:
            reject(f"the stud at ({stud_x:.1f}, {stud_y:.1f}) is {min(room):.1f} mm from an edge of the "
                   f"sheet; PEM asks {least} from the hole's centre")


@part
def scale_grille_inner_sheet(slot_width=3.0, slot_web=2.5, max_slot_length=25.0, corner_chamfer=4.0):
    """
    Cup grille in 1 mm stainless sheet: the printed grille's plate, laser cut, with four holes for PEM studs; the drip ring and the seat are on scale_grille_inner_mount under it.

    slot_width: width of each drain slot
    slot_web: solid strip between two slots, side by side or end to end
    max_slot_length: longest slot before it is split in two with a web between
    corner_chamfer: size of the chamfer on the plate's four vertical corners
    """
    layout = scale_layout()
    grille, sheet = layout.grille_inner, layout.grille_inner_sheet
    axis_x, axis_y = layout.axis
    body, underside = _plate(layout, corner_chamfer)
    through = (underside - 0.5, sheet.thickness + 1.0)

    slots = scale_grille_inner_slots(grille, corner_chamfer, slot_width, slot_web, max_slot_length)
    _refuse_studs_near_edges(layout, slots, slot_width, corner_chamfer)
    body -= scale_grille_inner_slot_cutters(layout.axis, *through, slot_width, slots)
    finger_x, finger_y = scale_grille_inner_finger_holes(grille)
    for sign in (-1.0, 1.0):
        body -= Pos(axis_x + sign * finger_x, axis_y - sign * finger_y, through[0]) * Cylinder(
            grille.finger_hole_diameter / 2.0, through[1], align=(Align.CENTER, Align.CENTER, Align.MIN))
    for stud_x, stud_y in scale_grille_inner_studs(layout):
        body -= Pos(stud_x, stud_y, through[0]) * Cylinder(
            measured("pem_fhp_m3_trou_tole") / 2.0, through[1], align=(Align.CENTER, Align.CENTER, Align.MIN))
    return scale_frame(body)
