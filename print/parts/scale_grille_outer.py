from nurb import *

from system import AMIN, CMIN, scale_flip, scale_frame, scale_layout

CUTOUT_CORNER_CHAMFER = 5.0

DRAIN_HOLE = 8.0
DRAIN_WEB = 3.5
# Solid plate kept along the rails and the rear edge, and around the other openings.
RAIL_BORDER = 6.0
# Along the tray's front wall: 0.5 under RAIL_BORDER, which lets the row
# 69 mm in front of the tower axis in.
FRONT_BORDER = 5.5
OPENING_BORDER = 4.0


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _outline(layout):
    """Plate extent in the machine frame: (x0, x1, y0, y1).

    The rear edge lies over the tray's rear wall, flush with its outer face;
    the front edge is the front wall's outer face."""
    tray, grille = layout.tray, layout.grille_outer
    return (tray.guide_x0 + grille.play, tray.guide_x1 - grille.play,
            tray.y_rear, grille.front_wall_y1)


def _drain_grid(layout):
    """Columns and rows of the drain hole grid: symmetric about the tray's
    centre line, rows lined up on the tower axis, kept off the rails, the
    rear edge and the front wall."""
    tray = layout.tray
    x0, x1, y0, _ = _outline(layout)
    half = DRAIN_HOLE / 2.0
    pitch = DRAIN_HOLE + DRAIN_WEB
    x_min, x_max = x0 + RAIL_BORDER + half, x1 - RAIL_BORDER - half
    y_min = y0 + RAIL_BORDER + half
    y_max = tray.y_front - tray.wall - FRONT_BORDER - half
    columns = [layout.centre_x + k * pitch for k in range(-20, 21)
               if x_min <= layout.centre_x + k * pitch <= x_max]
    rows = [layout.axis[1] + k * pitch for k in range(-20, 21)
            if y_min <= layout.axis[1] + k * pitch <= y_max]
    return columns, rows


def _pull_hole_box(layout):
    """(x0, x1, y0, y1) of the square pull hole in the front-right corner: it
    takes the place of the grid's last two columns by its last two rows, so
    its edges line up with the drain holes around it."""
    columns, rows = _drain_grid(layout)
    half = DRAIN_HOLE / 2.0
    return columns[-2] - half, columns[-1] + half, rows[-2] - half, rows[-1] + half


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


def _drain_hole_centres(layout):
    """Centres of the whole drain holes on the grid, each kept clear of the
    other openings; the pull hole takes four of the grid's places."""
    grille = layout.grille_outer
    half = DRAIN_HOLE / 2.0
    axis_x, axis_y = layout.axis
    cutout_reach_x = grille.cutout_width / 2.0 + OPENING_BORDER + half
    cutout_reach_y = grille.cutout_length / 2.0 + OPENING_BORDER + half
    purge_reach = grille.purge_diameter / 2.0 + OPENING_BORDER
    px0, px1, py0, py1 = _pull_hole_box(layout)

    def clear(x, y):
        # Behind the machine face the plate is under the mouth's top, where
        # nothing drips but the purge, which has its own opening.
        if y - half < 0.0:
            return False
        if abs(x - axis_x) < cutout_reach_x and abs(y - axis_y) < cutout_reach_y:
            return False
        if px0 < x < px1 and py0 < y < py1:
            return False
        # Nearest point of the hole's square to the purge opening's centre.
        near_x = min(max(layout.centre_x, x - half), x + half)
        near_y = min(max(grille.purge_y, y - half), y + half)
        return (near_x - layout.centre_x) ** 2 + (near_y - grille.purge_y) ** 2 >= purge_reach ** 2

    columns, rows = _drain_grid(layout)
    return [(x, y) for x in columns for y in rows if clear(x, y)]


def _drain_holes(layout, centres):
    grille = layout.grille_outer
    underside = grille.top - grille.thickness
    hole = Box(DRAIN_HOLE, DRAIN_HOLE, grille.thickness, align=CMIN)
    return Compound([Pos(x, y, underside) * hole for x, y in centres])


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
def scale_grille_outer(edge_chamfer=1.0, draft=False):
    """
    Outer grille: a plate on the tray's rails with a cut-out for the cup grille and a front wall down to the tray's underside.

    edge_chamfer: size of the chamfer on the outline and the front wall's front edges
    """
    layout = scale_layout()
    centres = _drain_hole_centres(layout)
    body = _plate_with_front_wall(layout) + _lugs(layout) - _openings(layout) - _drain_holes(layout, centres)
    if not draft:
        body = polish(body, _polish_edges(body, layout), edge_chamfer)
    return scale_flip(scale_frame(body))
