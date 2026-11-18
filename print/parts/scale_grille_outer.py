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
    """Plate extent in the machine frame: (x0, x1, y0, clip's inner face).

    The rear edge stands `play` in front of the tray's sloping rear wall,
    measured where the plate's underside meets the slope's inner face; that
    face rises 45° toward the rear and reaches the rim at the tray's rear end."""
    tray, grille = layout.tray, layout.grille_outer
    slope_y = tray.y_rear + (tray.rim_top - tray.rail_top)
    return (tray.guide_x0 + grille.play, tray.guide_x1 - grille.play,
            slope_y + grille.play, grille.clip_y0)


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


def _plate_with_clip(layout):
    """The plate on the rails and, along its front, the clip: two walls down
    each side of the base plate's front lip, filled between them above it."""
    grille = layout.grille_outer
    x0, x1, y0, clip_y0 = _outline(layout)
    underside = grille.top - grille.thickness
    plate = _block(x0, x1, y0, grille.clip_y1, underside, grille.top)
    inner_wall = _block(x0, x1, clip_y0, clip_y0 + grille.clip_wall, grille.clip_inner_bottom, underside)
    outer_wall = _block(x0, x1, grille.clip_y1 - grille.clip_wall, grille.clip_y1, grille.clip_bottom, underside)
    fill = _block(x0, x1, clip_y0, grille.clip_y1, grille.clip_fill_bottom, underside)
    return plate + inner_wall + outer_wall + fill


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
    """Convex straight edges of the outline and of the clip's front face, but
    none in the top face (the bed once flipped) except its front edge, which
    carries the tray cheeks' chamfer across, none in the underside that rests
    on the rails, none in the clip's ends, which nest square between the
    cheeks, and none inside the clip or behind it."""
    grille = layout.grille_outer
    x0, x1, y0, clip_y0 = _outline(layout)
    underside = grille.top - grille.thickness
    concave = concave_edges(body)

    def keep(edge):
        box = edge.bounding_box()
        flat_at = lambda z: abs(box.min.Z - z) < 1e-3 and abs(box.max.Z - z) < 1e-3
        flat_x = lambda x: abs(box.min.X - x) < 1e-3 and abs(box.max.X - x) < 1e-3
        in_clip = box.max.Y > clip_y0 + 1e-3
        on_front = box.min.Y > grille.clip_y1 - 1e-3
        on_outline = on_front or (not in_clip and (
            abs(box.min.X - x0) < 1e-3 or abs(box.max.X - x1) < 1e-3 or abs(box.min.Y - y0) < 1e-3))
        in_clip_end = on_front and (flat_x(x0) or flat_x(x1))
        front_top = flat_at(grille.top) and on_front
        return (edge.geom_type == GeomType.LINE and on_outline and not in_clip_end
                and (front_top or not flat_at(grille.top)) and not flat_at(underside)
                and not any(edge.is_same(other) for other in concave))

    return [edge for edge in body.edges() if keep(edge)]


def _clip_lead_in_edges(body, layout):
    """The two edges along X at the mouth of the clip's slot, where the lip
    comes in: the inner wall's and the outer wall's tips, slot side."""
    grille = layout.grille_outer
    mouths = ((grille.clip_y0 + grille.clip_wall, grille.clip_inner_bottom),
              (grille.clip_y1 - grille.clip_wall, grille.clip_bottom))

    def at(edge, y, z):
        box = edge.bounding_box()
        return (abs(box.min.Y - y) < 1e-3 and abs(box.max.Y - y) < 1e-3
                and abs(box.min.Z - z) < 1e-3 and abs(box.max.Z - z) < 1e-3)

    return [edge for edge in body.edges() if any(at(edge, y, z) for y, z in mouths)]


@part
def scale_grille_outer(edge_chamfer=1.0, clip_lead_in=0.8, draft=False):
    """
    Outer grille: a plate on the tray's rails with a cut-out for the cup grille and a front clip.

    edge_chamfer: size of the chamfer on the outline and the clip's front edges
    clip_lead_in: chamfer at the mouth of the clip's slot, which guides the lip in
    """
    layout = scale_layout()
    if clip_lead_in + edge_chamfer >= layout.grille_outer.clip_wall:
        reject(f"lead-in {clip_lead_in} and edge chamfer {edge_chamfer} eat the whole "
               f"{layout.grille_outer.clip_wall} mm tip of the clip's outer wall", param="clip_lead_in")
    centres = _drain_hole_centres(layout)
    body = _plate_with_clip(layout) - _openings(layout) - _drain_holes(layout, centres)
    body = chamfer(_clip_lead_in_edges(body, layout), clip_lead_in)
    if not draft:
        body = polish(body, _polish_edges(body, layout), edge_chamfer)
    return scale_flip(scale_frame(body))
