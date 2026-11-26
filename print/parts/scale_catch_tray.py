from nurb import *

from system import AMIN, faces_by_edge, scale_frame, scale_layout

# The drip tray's overflow carries up to this flow; the catch tray's own
# overflow must pass it once the catch tray is full.
OVERFLOW_FLOW = 10e-6  # m³/s, 10 ml/s
# Sharp-crested weir: flow = WEIR_COEFFICIENT * length * head^1.5, in SI.
WEIR_COEFFICIENT = 1.84
# Least air between the water standing over the weir and the catch tray's rim.
RIM_FREEBOARD = 0.3


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _l_prism(catch, inset, z0, z1):
    """The L's outline moved `inset` inward, extruded from z0 to z1: the
    west leg along the plate's west wall, the south leg along the front lip."""
    d = inset
    outline = Polygon((catch.x0 + d, catch.y0 + d), (catch.leg_x1 - d, catch.y0 + d),
                      (catch.leg_x1 - d, catch.leg_y0 + d), (catch.x1 - d, catch.leg_y0 + d),
                      (catch.x1 - d, catch.y1 - d), (catch.x0 + d, catch.y1 - d), align=None)
    return Pos(0, 0, z0) * extrude(outline, z1 - z0)


def _tub(catch, screw_notch):
    """The L-shaped tub: walls and floor, with the west leg's north-east
    corner cut away over its full height to clear a screw in the machine's
    face. The walls close round the notch, so the tub still holds water to
    the weir."""
    notch_x0, notch_y1 = screw_notch
    notch = _block(notch_x0, catch.leg_x1 + 1.0, catch.y0 - 1.0, notch_y1, -1.0, catch.rim + 1.0)
    around_notch = _block(notch_x0 - catch.wall, catch.leg_x1 + 1.0, catch.y0 - 1.0,
                          notch_y1 + catch.wall, -1.0, catch.rim + 2.0)
    cavity = _l_prism(catch, catch.wall, catch.floor, catch.rim + 1.0) - around_notch
    return _l_prism(catch, 0.0, 0.0, catch.rim) - cavity - notch


def _overflow_tower(catch, spill_height):
    """Three walls outside the west leg's east wall, from the bed to the rim,
    round the three westmost holes; open underneath. The leg's wall is cut
    down to spill_height across the tower's inside: that is the weir."""
    walls = _block(catch.leg_x1, catch.tower_x1 + catch.wall,
                   catch.tower_y0 - catch.wall, catch.tower_y1 + catch.wall, 0.0, catch.rim)
    inside = _block(catch.leg_x1, catch.tower_x1, catch.tower_y0, catch.tower_y1, -1.0, catch.rim + 1.0)
    weir = _block(catch.leg_x1 - catch.wall - 1.0, catch.leg_x1 + 1.0,
                  catch.tower_y0, catch.tower_y1, spill_height, catch.rim + 1.0)
    return walls - inside, inside + weir


def _weir_head(catch):
    """Height the water stands over the weir while it passes OVERFLOW_FLOW, mm."""
    length = (catch.tower_y1 - catch.tower_y0) / 1000.0
    return 1000.0 * (OVERFLOW_FLOW / (WEIR_COEFFICIENT * length)) ** (2.0 / 3.0)


def _refuse_misfit(layout, spill_height, screw_notch):
    catch, tray = layout.catch, layout.tray
    notch_x0, notch_y1 = screw_notch
    if notch_x0 - catch.wall < catch.x0 + catch.wall + 5.0:
        reject("the screw notch leaves under 5 mm of the west leg's north end",
               param="screw_notch_from_west")
    if notch_y1 + catch.wall > catch.tower_y0 - catch.wall:
        reject("the screw notch reaches into the overflow tower", param="screw_notch_reach")
    head = _weir_head(catch)
    if spill_height + head > catch.rim - RIM_FREEBOARD:
        reject(f"at 10 ml/s the water stands {head:.1f} mm over the weir at {spill_height}, within "
               f"{RIM_FREEBOARD} mm of the rim ({catch.rim}): lower the spill height",
               param="spill_height")
    if spill_height < catch.floor + 5.0:
        reject(f"spill height {spill_height} leaves under 5 mm of water over the floor",
               param="spill_height")
    under_tray = tray.underside - 1.3
    if catch.rim > under_tray:
        reject(f"rim {catch.rim} comes within 1.3 mm of the drip tray's underside ({tray.underside})")
    # The drip tray's overflow bore must fall inside the west leg.
    bore_y0 = tray.overflow_y - tray.overflow_length / 2.0 + tray.wall
    bore_y1 = tray.overflow_y + tray.overflow_length / 2.0 - tray.wall
    if (tray.overflow_x1 - tray.wall > catch.leg_x1 - catch.wall
            or bore_y0 < catch.y0 + catch.wall or bore_y1 > catch.y1 - catch.wall):
        reject("the drip tray's overflow bore does not fall inside the catch tray's west leg")


def _polish_edges(body):
    """Straight convex edges off the bed."""
    return [edge for edge, faces in faces_by_edge(body).items()
            if edge.geom_type == GeomType.LINE
            and len(faces) == 2
            and is_convex(edge, faces[0], faces[1])
            and edge.bounding_box().max.Z > 1e-3]


@part
def scale_catch_tray(spill_height=15.0, screw_notch_from_west=40.0, screw_notch_reach=10.0,
                     edge_chamfer=1.0, draft=False):
    """
    L-shaped catch tray standing loose on the base plate under the drip tray: it takes the drip tray's overflow and spills its own into a bottomless tower over three of the plate's holes.

    spill_height: height of the weir into the overflow tower, above the plate; the catch tray holds water up to it
    screw_notch_from_west: where the notch for the screw in the machine's face starts, from the tray's west edge; it runs east to the west leg's end
    screw_notch_reach: how far the notch reaches out from the machine's face
    edge_chamfer: size of the 45° chamfer on the exposed edges
    """
    layout = scale_layout()
    catch = layout.catch
    screw_notch = (catch.x0 + screw_notch_from_west, screw_notch_reach)
    _refuse_misfit(layout, spill_height, screw_notch)
    tower, cuts = _overflow_tower(catch, spill_height)
    body = _tub(catch, screw_notch) + tower - cuts
    if not draft:
        body = polish(body, _polish_edges(body), edge_chamfer)
    return scale_frame(body)
