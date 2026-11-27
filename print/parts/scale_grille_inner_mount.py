from nurb import *

from system import (scale_circle, scale_flip, scale_frame, scale_grille_inner_drip_ring,
                    scale_grille_inner_ring_radii, scale_grille_inner_seat_boss,
                    scale_grille_inner_studs, scale_layout)

# A 5.5 mm nut driver's shank, the widest thing that comes down on a nut.
NUT_DRIVER_DIAMETER = 8.0


def _levels(layout):
    """(top, underside) of the mount's disc: its top against the sheet's
    underside, its underside where the printed grille's plate ends, so the
    seat boss, the neck and the drip ring stay where they were."""
    grille = layout.grille_inner
    return grille.top - layout.grille_inner_sheet.thickness, grille.top - grille.thickness


def _refuse_nuts_on_neck(layout):
    """The washer and the nut driver round each stud must clear the seat's
    square neck under the disc, so a plain nut and a plain driver do."""
    axis_x, axis_y = layout.axis
    half_neck = layout.seat.base / 2.0
    reach = max(measured("rondelle_m3_diametre"), NUT_DRIVER_DIAMETER) / 2.0
    for stud_x, stud_y in scale_grille_inner_studs(layout):
        offset = max(abs(stud_x - axis_x), abs(stud_y - axis_y))
        if offset - reach < half_neck:
            reject(f"the nut driver round the stud at ({stud_x:.1f}, {stud_y:.1f}) reaches the seat's "
                   f"neck ({half_neck} from the axis): move `stud_radius` out in scale_layout()")


@part
def scale_grille_inner_mount():
    """
    Printed part under the sheet cup grille: a disc against the sheet, the drip ring round it, the seat boss with the strong magnets under it, four holes for the sheet's PEM studs.
    """
    layout = scale_layout()
    _refuse_nuts_on_neck(layout)
    top, underside = _levels(layout)
    _, ring_outer = scale_grille_inner_ring_radii(layout)

    body = Pos(0, 0, underside) * extrude(scale_circle(ring_outer), amount=top - underside)
    body += scale_grille_inner_drip_ring(layout, underside)
    body += scale_grille_inner_seat_boss(layout, underside)
    for stud_x, stud_y in scale_grille_inner_studs(layout):
        body -= Pos(stud_x, stud_y, underside - 0.5) * Cylinder(
            measured("pem_fhp_m3_trou_piece") / 2.0, top - underside + 1.0,
            align=(Align.CENTER, Align.CENTER, Align.MIN))
    return scale_flip(scale_frame(body))
