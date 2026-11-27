from nurb import *

from system import (AMIN, CMIN, SCALE_GRILLE_OUTER_CUTOUT_CHAMFER, scale_flip, scale_frame,
                    scale_grille_outer_cutout, scale_grille_outer_edge_notches,
                    scale_grille_outer_outline, scale_grille_outer_pull_hole,
                    scale_grille_outer_slots, scale_layout)


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _plate_with_front_wall(layout):
    """The plate on the rails and, along its front, a wall down to the
    tray's underside, against the tray's front wall."""
    grille = layout.grille_outer
    x0, x1, y0, y1 = scale_grille_outer_outline(layout)
    underside = grille.top - grille.thickness
    plate = _block(x0, x1, y0, y1, underside, grille.top)
    front_wall = _block(x0, x1, grille.front_wall_y0, y1, grille.front_wall_bottom, underside)
    return plate + front_wall


def _notch_ceiling(grille):
    return grille.top - grille.thickness + grille.tab_height + grille.tab_play


def _edge_notches(layout):
    """A notch in each side edge, open at the edge and underneath, that
    drops over the tab on the tray's rail: its ends stop the grille being
    pulled toward the user. It stops tab_play over the tab, so the top face
    stays whole and hides the tab."""
    grille = layout.grille_outer
    underside = grille.top - grille.thickness
    past = 0.5
    (west_x0, west_x1, y0, y1), (east_x0, east_x1, _, _) = scale_grille_outer_edge_notches(layout)
    z0, z1 = underside - past, _notch_ceiling(grille)
    return _block(west_x0 - past, west_x1, y0, y1, z0, z1) + _block(east_x0, east_x1 + past, y0, y1, z0, z1)


def _openings(layout):
    """Cut-out for the cup grille, purge opening and pull hole, as cutters."""
    grille = layout.grille_outer
    underside = grille.top - grille.thickness
    cutout = Pos(*layout.axis, underside) * Box(
        grille.cutout_width, grille.cutout_length, grille.thickness, align=CMIN)
    cutout = chamfer(cutout.edges().filter_by(Axis.Z), SCALE_GRILLE_OUTER_CUTOUT_CHAMFER)
    purge = Pos(layout.centre_x, grille.purge_y, underside) * Cylinder(
        grille.purge_diameter / 2.0, grille.thickness, align=CMIN)
    px0, px1, py0, py1 = scale_grille_outer_pull_hole(layout)
    pull = _block(px0, px1, py0, py1, underside, grille.top)
    return cutout + purge + pull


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
    cx0, cx1, cy0, cy1 = scale_grille_outer_cutout(layout)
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
    none along the front wall's foot, which meets the tray's front wall
    flush,
    none in the front wall's ends, which nest square between the cheeks, and
    none on its back, against the tray, and none in the edge notches, whose
    ends bear square on the rails' tabs."""
    grille = layout.grille_outer
    x0, x1, y0, y1 = scale_grille_outer_outline(layout)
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
        in_notch = box.max.Z < _notch_ceiling(grille) + 1e-3 and any(
            box.min.Y > ny0 - 1e-3 and box.max.Y < ny1 + 1e-3
            for _, _, ny0, ny1 in scale_grille_outer_edge_notches(layout))
        on_rear = abs(box.min.Y - y0) < 1e-3 and abs(box.max.Y - y0) < 1e-3
        end_top = flat_at(grille.top) and (on_front or on_rear)
        return (edge.geom_type == GeomType.LINE and on_outline and not on_front_wall_end and not in_notch
                and (end_top or not flat_at(grille.top)) and not flat_at(underside)
                and not flat_at(grille.front_wall_bottom)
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
    body = _plate_with_front_wall(layout) - _edge_notches(layout) - _openings(layout)
    body = _chamfer_cutout_top(body, layout, cutout_edge_chamfer)
    body = body - _slot_cutters(layout, scale_grille_outer_slots(layout, slot_width, slot_web), slot_width)
    if not draft:
        body = polish(body, _polish_edges(body, layout), edge_chamfer)
    return scale_flip(scale_frame(body))
