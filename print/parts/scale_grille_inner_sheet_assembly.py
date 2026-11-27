from nurb import *

from system import (CMIN, scale_flip, scale_frame, scale_grille_inner_stud_tip_z,
                    scale_grille_inner_studs, scale_layout)


def _stud(layout, x, y):
    """An FHS-M3 shank under the sheet, down to the lowest its tip can
    reach. The head, flush inside the sheet, is not drawn."""
    tip = scale_grille_inner_stud_tip_z(layout)
    underside = layout.grille_inner.top - layout.grille_inner_sheet.thickness
    return Pos(x, y, tip) * Cylinder(1.5, underside - tip, align=CMIN)


def _washer_and_nut(layout, x, y):
    """A plain M3 washer and an ISO 4032 M3 nut, tightened against the
    mount's underside."""
    grille = layout.grille_inner
    mount_underside = grille.top - grille.thickness
    washer_thickness = measured("rondelle_m3_epaisseur")
    washer = Pos(x, y, mount_underside - washer_thickness) * (
        Cylinder(measured("rondelle_m3_diametre") / 2.0, washer_thickness, align=CMIN)
        - Cylinder(measured("rondelle_m3_trou") / 2.0, washer_thickness, align=CMIN))
    nut_height = measured("ecrou_m3_epaisseur")
    nut_face = RegularPolygon(measured("ecrou_m3_plats") / 2.0, 6, major_radius=False) - Circle(1.5)
    nut = Pos(x, y, mount_underside - washer_thickness - nut_height) * extrude(nut_face, amount=nut_height)
    return washer, nut


@assembly
def scale_grille_inner_sheet_assembly(explode=0.0, show_tower=True, show_tray=False):
    """The sheet cup grille on its printed mount, with the four PEM studs and
    their washers and nuts drawn as obstacles, in the machine frame as the
    parts leave `scale_frame`.

    explode: lifts the sheet off the mount, in mm
    show_tower: draws the tower, with its notches for the studs and nuts, under the mount
    show_tray: draws the drip tray, to see the nuts over the window's kerb
    """
    explode = float(explode)
    if explode < 0.0:
        reject(f"explode {explode} is negative: raise it to 0 or more", param="explode")
    layout = scale_layout()
    parts = [
        Pos(0, 0, explode) * use("scale_grille_inner_sheet"),
        scale_flip(use("scale_grille_inner_mount")),
    ]
    for x, y in scale_grille_inner_studs(layout):
        washer, nut = _washer_and_nut(layout, x, y)
        parts += [obstacle(scale_frame(Pos(0, 0, explode) * _stud(layout, x, y)), "a PEM stud"),
                  obstacle(scale_frame(washer), "an M3 washer"),
                  obstacle(scale_frame(nut), "an M3 nut")]
    if show_tower:
        parts.append(use("scale_tower", stud_notches=True))
    if show_tray:
        parts.append(use("scale_tray"))
    return tuple(parts)
