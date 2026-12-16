from nurb import *

from system import scale_layout


def _outer_body(width, length, height, slope_height):
    """The tray's outside as a solid: a section in XZ, vertical up to the
    slope then flaring at 45° east and west, run along Y."""
    half = width / 2.0
    vertical_height = height - slope_height
    section = Polygon(
        (-half, 0.0), (half, 0.0), (half, vertical_height), (half + slope_height, height),
        (-half - slope_height, height), (-half, vertical_height), align=None)
    return extrude(Plane.XZ * section, length / 2.0, both=True)


@part
def purge_tray(wall=2.0, height=40.0, slope_height=15.0, corner_radius=12.0,
               slope_rounding=6.0, draft=False):
    """
    Small cup set on the cup grille to catch a short purge, so the drip tray stays empty.
    Floor as wide and long as the cup grille; east and west walls flare at 45° into two wings to lift it by.

    wall: thickness of the floor and the walls
    height: total height, floor included
    slope_height: height of the 45° part of the east and west walls, which is also how far each wing sticks out
    corner_radius: rounding of the four corners, seen from above
    slope_rounding: rounding of the fold where the east and west walls turn from vertical to 45°
    """
    if not 0.0 < slope_height < height:
        reject(f"slope_height {slope_height} must be between 0 and height {height}",
               param="slope_height")
    grille = scale_layout().grille_inner
    body = _outer_body(grille.width, grille.length, height, slope_height)

    folds = body.edges().filter_by(Axis.Y).filter_by(
        lambda edge: abs(edge.center().Z - (height - slope_height)) < 0.01)
    body = fillet(folds, slope_rounding)
    corners = body.edges().filter_by(
        lambda edge: abs(abs(edge.center().Y) - grille.length / 2.0) < 0.01
        and 0.01 < edge.center().Z < height - 0.01)
    body = fillet(corners, corner_radius)

    opening = body.faces().sort_by(Axis.Z)[-1]
    tray = offset(body, amount=-wall, openings=opening)
    if draft:
        return tray
    rim = tray.edges().filter_by(lambda edge: edge.bounding_box().min.Z > height - 0.01)
    return polish(tray, rim, 1.0)
