from nurb import *

from system import (AMIN, CMIN, SCALE_GRILLE_OUTER_CUTOUT_CHAMFER, scale_frame,
                    scale_grille_outer_cutout, scale_grille_outer_edge_notches,
                    scale_grille_outer_outline,
                    scale_grille_outer_pull_hole, scale_grille_outer_slots, scale_layout)


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _folded_sheet(layout, thickness, bend_radius):
    """The plate on the rails and its front wall, one sheet with one 90° fold:
    the wall's back face against the tray's front wall, down to the tray's
    underside."""
    grille = layout.grille_outer
    x0, x1, y0, _ = scale_grille_outer_outline(layout)
    # The printed grille's underside: the rails, left where they are.
    underside = grille.top - grille.thickness
    top = underside + thickness
    wall_y0 = grille.front_wall_y0
    wall_y1 = wall_y0 + thickness
    outer = bend_radius + thickness
    bend_y, bend_z = wall_y1 - outer, top - outer
    plate = _block(x0, x1, y0, bend_y, underside, top)
    wall = _block(x0, x1, wall_y0, wall_y1, grille.front_wall_bottom, bend_z)
    ring = (Pos(x0, bend_y, bend_z) * Rot(0, 90, 0)
            * (Cylinder(outer, x1 - x0, align=CMIN) - Cylinder(bend_radius, x1 - x0, align=CMIN)))
    quarter = _block(x0, x1, bend_y, wall_y1, bend_z, top)
    return plate + (ring & quarter) + wall, underside, top


def _cutters(layout, z0, z1, slot_width, slot_web):
    """Cup grille cut-out, purge opening, pull hole, drain slots and edge
    notches, the same as the printed grille's, through the sheet."""
    grille = layout.grille_outer
    height = z1 - z0
    cx0, cx1, cy0, cy1 = scale_grille_outer_cutout(layout)
    cutout = _block(cx0, cx1, cy0, cy1, z0, z1)
    cutout = chamfer(cutout.edges().filter_by(Axis.Z), SCALE_GRILLE_OUTER_CUTOUT_CHAMFER)
    purge = Pos(layout.centre_x, grille.purge_y, z0) * Cylinder(
        grille.purge_diameter / 2.0, height, align=CMIN)
    px0, px1, py0, py1 = scale_grille_outer_pull_hole(layout)
    pull = _block(px0, px1, py0, py1, z0, z1)
    slots = [Pos(x, y, z0) * Rot(0, 0, 90.0 if along_y else 0.0)
             * extrude(SlotOverall(length, slot_width), amount=height)
             for x, y, length, along_y in scale_grille_outer_slots(layout, slot_width, slot_web)]
    (west_x0, west_x1, ny0, ny1), (east_x0, east_x1, _, _) = scale_grille_outer_edge_notches(layout)
    notches = (_block(west_x0 - 0.5, west_x1, ny0, ny1, z0, z1)
               + _block(east_x0, east_x1 + 0.5, ny0, ny1, z0, z1))
    return cutout + purge + pull + Compound(slots) + notches


@part
def scale_grille_outer_sheet(thickness=1.0, bend_radius=1.0, slot_width=3.0, slot_web=4.0):
    """
    Outer grille in stainless sheet: a flat plate with one fold down to the front wall, for a sheet-metal quote.

    thickness: sheet thickness
    bend_radius: inner radius of the fold
    slot_width: width of the drain slots
    slot_web: solid sheet left between two drain slots
    """
    layout = scale_layout()
    body, underside, top = _folded_sheet(layout, thickness, bend_radius)
    body = body - _cutters(layout, underside - 0.5, top + 0.5, slot_width, slot_web)
    return scale_frame(body)
