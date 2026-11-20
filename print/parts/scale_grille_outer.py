from nurb import *

from system import AMIN, CMIN, scale_flip, scale_frame, scale_layout

CUTOUT_CORNER_CHAMFER = 5.0

# Solid plate kept along the rails, and around the openings.
RAIL_BORDER = 6.0
# Along the tray's front wall's inner face.
FRONT_BORDER = 5.5
OPENING_BORDER = 4.0
PULL_HOLE = 19.5


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _outline(layout):
    """Plate extent in the machine frame: (x0, x1, y0, y1).

    The rear edge lies over the tray's rear wall, flush with its outer face;
    the front edge is the front wall's outer face."""
    tray, grille = layout.tray, layout.grille_outer
    return (tray.guide_x0 + grille.play, tray.guide_x1 - grille.play,
            tray.y_rear, grille.front_wall_y1)


def _cutout_box(layout):
    """(x0, x1, y0, y1) of the cup grille's cut-out."""
    grille = layout.grille_outer
    axis_x, axis_y = layout.axis
    return (axis_x - grille.cutout_width / 2.0, axis_x + grille.cutout_width / 2.0,
            axis_y - grille.cutout_length / 2.0, axis_y + grille.cutout_length / 2.0)


def _slot_zones(layout):
    """The three bands of solid plate the slots cut, each from its support to
    the cut-out: west and east from the rails, front from the tray's front
    wall. Returns (west, east, front) as (x0, x1, y0, y1)."""
    tray = layout.tray
    x0, x1, _, _ = _outline(layout)
    cx0, cx1, cy0, cy1 = _cutout_box(layout)
    front_limit = tray.y_front - tray.wall - FRONT_BORDER
    # Behind the machine face the plate is under the mouth's top, where
    # nothing drips but the purge, which has its own opening.
    west = (x0 + RAIL_BORDER, cx0 - OPENING_BORDER, 0.0, front_limit)
    east = (cx1 + OPENING_BORDER, x1 - RAIL_BORDER, 0.0, front_limit)
    front = (cx0, cx1, cy1 + OPENING_BORDER, front_limit)
    return west, east, front


def _pull_hole_box(layout):
    """(x0, x1, y0, y1) of the square pull hole, centred in the front-right
    corner between the east and front bands."""
    _, east, front = _slot_zones(layout)
    centre_x = (east[0] + east[1]) / 2.0
    centre_y = (front[2] + front[3]) / 2.0
    half = PULL_HOLE / 2.0
    return centre_x - half, centre_x + half, centre_y - half, centre_y + half


def _plate_with_front_wall(layout):
    """The plate on the rails and, along its front, a wall down to the
    tray's underside, against the tray's front wall."""
    grille = layout.grille_outer
    x0, x1, y0, y1 = _outline(layout)
    underside = grille.top - grille.thickness
    plate = _block(x0, x1, y0, y1, underside, grille.top)
    front_wall = _block(x0, x1, grille.front_wall_y0, y1, grille.front_wall_bottom, underside)
    return plate + front_wall


def _lugs(layout):
    """A lug under each side edge, flush with it, that drops into the notch
    in the rail below: its vertical faces stop the grille being pulled toward
    the user."""
    grille = layout.grille_outer
    x0, x1, _, _ = _outline(layout)
    underside = grille.top - grille.thickness
    y0 = grille.lug_y - grille.lug_length / 2.0
    y1 = y0 + grille.lug_length
    bottom = underside - grille.lug_height
    return (_block(x0, x0 + grille.lug_width, y0, y1, bottom, underside)
            + _block(x1 - grille.lug_width, x1, y0, y1, bottom, underside))


def _openings(layout):
    """Cut-out for the cup grille, purge opening and pull hole, as cutters."""
    grille = layout.grille_outer
    underside = grille.top - grille.thickness
    cutout = Pos(*layout.axis, underside) * Box(
        grille.cutout_width, grille.cutout_length, grille.thickness, align=CMIN)
    cutout = chamfer(cutout.edges().filter_by(Axis.Z), CUTOUT_CORNER_CHAMFER)
    purge = Pos(layout.centre_x, grille.purge_y, underside) * Cylinder(
        grille.purge_diameter / 2.0, grille.thickness, align=CMIN)
    px0, px1, py0, py1 = _pull_hole_box(layout)
    pull = _block(px0, px1, py0, py1, underside, grille.top)
    return cutout + purge + pull


def _slot_centres(first, last, origin, pitch, slot_width):
    """Centre lines on a grid lined up on `origin`, whose slots stay within
    first..last."""
    half = slot_width / 2.0
    steps = range(-40, 41)
    return [origin + k * pitch for k in steps
            if first + half <= origin + k * pitch <= last - half]


def _slots(layout, slot_width, slot_web):
    """Drain slots, each running from its band's support toward the cut-out,
    so the webs between them span the same way the plate bends. Rows lined
    up on the tower axis in the side bands, columns on it in the front band.
    Returned as (centre_x, centre_y, length, along_y)."""
    axis_x, axis_y = layout.axis
    pitch = slot_width + slot_web
    west, east, front = _slot_zones(layout)
    _, _, pull_y0, _ = _pull_hole_box(layout)
    slots = []
    for x0, x1, y0, y1 in (west, (east[0], east[1], east[2], pull_y0 - OPENING_BORDER)):
        slots += [((x0 + x1) / 2.0, y, x1 - x0, False)
                  for y in _slot_centres(y0, y1, axis_y, pitch, slot_width)]
    x0, x1, y0, y1 = front
    slots += [(x, (y0 + y1) / 2.0, y1 - y0, True)
              for x in _slot_centres(x0, x1, axis_x, pitch, slot_width)]
    return slots


def _slot_cutters(layout, slots, slot_width):
    grille = layout.grille_outer
    underside = grille.top - grille.thickness
    cutters = [Pos(x, y, underside) * Rot(0, 0, 90.0 if along_y else 0.0)
               * extrude(SlotOverall(length, slot_width), amount=grille.thickness)
               for x, y, length, along_y in slots]
    return Compound(cutters)


def _chamfer_cutout_top(body, layout, size):
    """Chamfer the cut-out's top edges, facing the cup grille's chamfered
    underside: their straight faces no longer face each other, and the gap
    at the top opens to 2 mm plus the chamfer, against water bridging."""
    grille = layout.grille_outer
    cx0, cx1, cy0, cy1 = _cutout_box(layout)
    eps = 1e-3

    def on_cutout_top(edge):
        box = edge.bounding_box()
        return (abs(box.min.Z - grille.top) < eps and abs(box.max.Z - grille.top) < eps
                and box.min.X > cx0 - eps and box.max.X < cx1 + eps
                and box.min.Y > cy0 - eps and box.max.Y < cy1 + eps)

    return chamfer([edge for edge in body.edges() if on_cutout_top(edge)], size)


def _polish_edges(body, layout):
    """Convex straight edges of the outline and of the front wall's front
    face, but none in the top face (the bed once flipped) except its front
    and rear edges, which carry across the chamfers of the tray's cheeks and
    of its rear wall's ends, none in the underside that rests on the rails,
    none in the front wall's ends, which nest square between the cheeks, and
    none on its back, against the tray, and none on the lugs, which seat
    square in the rails' notches."""
    grille = layout.grille_outer
    x0, x1, y0, y1 = _outline(layout)
    underside = grille.top - grille.thickness
    concave = concave_edges(body)

    def keep(edge):
        box = edge.bounding_box()
        flat_at = lambda z: abs(box.min.Z - z) < 1e-3 and abs(box.max.Z - z) < 1e-3
        flat_x = lambda x: abs(box.min.X - x) < 1e-3 and abs(box.max.X - x) < 1e-3
        in_front_wall = box.max.Y > grille.front_wall_y0 + 1e-3
        on_front = box.min.Y > y1 - 1e-3
        on_outline = on_front or (not in_front_wall and (
            abs(box.min.X - x0) < 1e-3 or abs(box.max.X - x1) < 1e-3 or abs(box.min.Y - y0) < 1e-3))
        on_front_wall_end = on_front and (flat_x(x0) or flat_x(x1))
        on_lug = box.max.Z < underside + 1e-3 and not in_front_wall
        on_rear = abs(box.min.Y - y0) < 1e-3 and abs(box.max.Y - y0) < 1e-3
        end_top = flat_at(grille.top) and (on_front or on_rear)
        return (edge.geom_type == GeomType.LINE and on_outline and not on_front_wall_end and not on_lug
                and (end_top or not flat_at(grille.top)) and not flat_at(underside)
                and not any(edge.is_same(other) for other in concave))

    return [edge for edge in body.edges() if keep(edge)]


@part
def scale_grille_outer(edge_chamfer=1.0, cutout_edge_chamfer=1.0, slot_width=3.0, slot_web=4.0,
                       draft=False):
    """
    Outer grille: a plate on the tray's rails with a cut-out for the cup grille and a front wall down to the tray's underside.

    edge_chamfer: size of the chamfer on the outline and the front wall's front edges
    cutout_edge_chamfer: size of the chamfer on the cut-out's top edges, facing the cup grille
    slot_width: width of the drain slots
    slot_web: solid plate left between two drain slots
    """
    layout = scale_layout()
    body = _plate_with_front_wall(layout) + _lugs(layout) - _openings(layout)
    body = _chamfer_cutout_top(body, layout, cutout_edge_chamfer)
    body = body - _slot_cutters(layout, _slots(layout, slot_width, slot_web), slot_width)
    if not draft:
        body = polish(body, _polish_edges(body, layout), edge_chamfer)
    return scale_flip(scale_frame(body))
