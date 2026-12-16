from math import atan, degrees

from nurb import *

from system import scale_layout

# purge_tray's slope_height: how far each wing sticks out past the floor, at 45°.
TRAY_WING = 15.0


def tray_rim_half_width():
    """Half of purge_tray's width across the wings at the rim, before its chamfer."""
    return scale_layout().grille_inner.width / 2.0 + TRAY_WING


def _in_xz(points, length):
    """A section drawn in XZ, run backwards along Y from the front face."""
    return extrude(Plane.XZ * Polygon(*points, align=None), length, dir=(0, 1, 0))


def _lower_plate_and_rails(half, rail_face, bottom, depth, rail_height, rail_reach,
                           rail_relief, rail_rounding):
    """The plate under the shelf and the two rails. Each rail's inner face is at 45°,
    parallel to the tray's wing, down to `rail_reach`, then drops straight to the rail's
    foot. The face's tip at the plate is cut back square by `rail_relief`, so the gap
    above the tray's rim has no acute corner."""
    foot = bottom - rail_height
    inner = rail_face - rail_reach
    relief = bottom - rail_relief
    lower = _in_xz([
        (-half, 0.0), (half, 0.0), (half, foot), (inner, foot), (inner, bottom - rail_reach),
        (rail_face - rail_relief, relief), (rail_face, relief), (rail_face, bottom),
        (-rail_face, bottom), (-rail_face, relief), (-rail_face + rail_relief, relief),
        (-inner, bottom - rail_reach), (-inner, foot), (-half, foot)], depth)
    outer_feet = lower.edges().filter_by(Axis.Y).filter_by(
        lambda edge: abs(abs(edge.center().X) - half) < 0.01
        and abs(edge.center().Z - foot) < 0.01)
    return fillet(outer_feet, rail_rounding)


def _upper_plate(half, top, plate_thickness, depth, grip):
    """The plate over the shelf, its outer corners chamfered down to the wood, tilted
    about its front inner edge so the back sits `grip` lower."""
    upper = _in_xz([
        (-half, top), (half, top), (half - plate_thickness, top + plate_thickness),
        (-half + plate_thickness, top + plate_thickness)], depth)
    tilt = degrees(atan(grip / depth))
    return Pos(0.0, 0.0, top) * Rot(-tilt, 0, 0) * Pos(0.0, 0.0, -top) * upper


def _front_face(half, bottom, top, plate_thickness):
    """The face over the shelf's edge, with the upper plate's chamfered corners."""
    return _in_xz([
        (-half, bottom), (half, bottom), (half, top),
        (half - plate_thickness, top + plate_thickness),
        (-half + plate_thickness, top + plate_thickness), (-half, top)], plate_thickness)


def _lead_in(body, rail_face, bottom, rail_height, rail_reach, rail_relief, lead_in):
    """Chamfer the bed edges the tray passes as it goes in: the lower plate's underside
    and the rails' inner faces. Cut as the tray's passage, widened by `lead_in` on the
    bed and narrowing back over twice that height, so the chamfer stays at 27° from the
    vertical and prints without support."""
    # Print frame: use Z becomes -Y. The passage runs on past the rails' feet.
    underside = -bottom
    inner = rail_face - rail_reach
    beyond = underside + rail_height + 2.0 * lead_in
    relief = underside + rail_relief
    passage = Polygon(
        (-rail_face, underside), (rail_face, underside), (rail_face, relief),
        (rail_face - rail_relief, relief), (inner, underside + rail_reach), (inner, beyond),
        (-inner, beyond), (-inner, underside + rail_reach), (-rail_face + rail_relief, relief),
        (-rail_face, relief), align=None)
    widened = offset(passage, lead_in, kind=Kind.INTERSECTION)
    height = 2.0 * lead_in
    return body - extrude(widened, height, taper=degrees(atan(lead_in / height)))


@part
def purge_tray_hanger(shelf_thickness=measured("tablette_epaisseur"), plate_thickness=3.0,
                      depth=100.0, grip=0.4, rail_height=10.0, rail_wall=5.0,
                      rail_reach=4.0, rail_relief=1.5, rail_rounding=5.0, rail_clearance=0.5,
                      lead_in=1.0,
                      draft=False):
    """
    Clip pushed onto the front edge of the shelf above the machine, with two rails
    underneath that hold purge_tray by its wings; the tray slides in from the front.
    Prints on its front face: the plates and the rails rise as walls.

    shelf_thickness: thickness of the shelf the clip pinches
    plate_thickness: thickness of the front face and of the plates above and under the shelf
    depth: how far the clip reaches back over and under the shelf
    grip: how much narrower than the shelf the opening is at the back, for the pinch
    rail_height: how far the rails hang below the lower plate
    rail_wall: thickness of the rails' outer wall
    rail_reach: how far each rail's 45° face reaches in under the tray's wing
    rail_relief: how far below the plate the 45° face starts, its tip cut back square
    rail_rounding: rounding of the rails' outer lower corners
    rail_clearance: sideways play between the tray's wings and the rails
    lead_in: depth of the chamfer at the front where the tray goes in
    """
    if not 0.0 <= grip < shelf_thickness / 4.0:
        reject(f"grip {grip} must be between 0 and a quarter of the shelf", param="grip")
    if not 0.0 < rail_height <= TRAY_WING - 3.0:
        reject(f"rail_height {rail_height} must stay above the tray's fold, at most "
               f"{TRAY_WING - 3.0}", param="rail_height")
    if not 0.0 < rail_reach < rail_height:
        reject(f"rail_reach {rail_reach} must be between 0 and rail_height {rail_height}",
               param="rail_reach")
    if not 0.0 <= rail_relief < rail_reach - 1.0:
        reject(f"rail_relief {rail_relief} must leave at least 1 of 45° face above "
               f"rail_reach {rail_reach}", param="rail_relief")
    if not 0.0 < rail_rounding < min(rail_height, rail_wall + rail_reach):
        reject(f"rail_rounding {rail_rounding} must be smaller than the rail's foot",
               param="rail_rounding")

    # Use frame: X across, Y from the front face backwards, Z up, shelf underside at Z 0.
    rail_face = tray_rim_half_width() + rail_clearance
    half = rail_face + rail_wall
    bottom = -plate_thickness
    top = shelf_thickness
    body = (_lower_plate_and_rails(half, rail_face, bottom, depth, rail_height, rail_reach,
                                   rail_relief, rail_rounding)
            + _upper_plate(half, top, plate_thickness, depth, grip)
            + _front_face(half, bottom, top, plate_thickness))
    # Print frame: the front face on the bed, the back edges up.
    body = Rot(90, 0, 0) * body
    body = Pos(0.0, 0.0, -body.bounding_box().min.Z) * body
    if draft:
        return body
    body = _lead_in(body, rail_face, bottom, rail_height, rail_reach, rail_relief, lead_in)
    # Concave edges stay sharp: a chamfer in the corner behind the front face would
    # hold the shelf's square edge off the front face.
    bed = body.bounding_box().min.Z
    concave = concave_edges(body)
    exposed = body.edges().filter_by(
        lambda edge: edge.bounding_box().min.Z > bed + 0.01
        and not any(edge.is_same(other) for other in concave))
    return polish(body, exposed, 1.0)
