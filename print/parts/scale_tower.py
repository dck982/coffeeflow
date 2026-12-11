import math

from nurb import *

from system import (CMIN, magnet_well_cutter, push_out_hole_cutter, scale_frame,
                    scale_grille_inner_stud_tip_z, scale_grille_inner_studs, scale_layout,
                    scale_seat, small_magnet_well_cutter)

LIGHT_JOINT_GAP = scale_layout().adapter.weak_magnet_gap
STRONG_JOINT_GAP = scale_layout().tower.strong_magnet_gap


def _top_rim(body, top):
    """The outer circular edge of the top face (the only edge that gets a chamfer)."""
    return body.edges().filter_by(
        lambda edge: edge.geom_type == GeomType.CIRCLE
        and abs(edge.bounding_box().min.Z - top) < 0.01
        and edge.bounding_box().size.X > 2.0 * scale_layout().tower.radius - 0.1)


def _stud_notches(layout, clearance):
    """Room in the tower's top for the sheet cup grille's studs and nuts: a
    round notch round each stud, as wide as the nut's corners plus
    `clearance`, from under the stud's lowest tip up through the top, open
    to the outside."""
    radius = measured("ecrou_m3_plats") / math.sqrt(3.0) + clearance
    bottom = scale_grille_inner_stud_tip_z(layout) - clearance
    height = layout.tower.top - bottom + 1.0
    return sum((Pos(x, y, bottom) * Cylinder(radius, height, align=CMIN)
                for x, y in scale_grille_inner_studs(layout)), start=Compound([]))


@part
def scale_tower(weak_magnet_gap=LIGHT_JOINT_GAP, strong_magnet_gap=STRONG_JOINT_GAP,
                adapter_magnet_recess=0.2, push_out_hole=2.5, stud_notches=False,
                stud_clearance=0.5, draft=False):
    """
    Column that carries the cup grille's load down to the adapter through the tray window.
    Its flat bottom stands on the adapter's flat top; a dowel pressed into it sets its place,
    two keys pressed into it stop it turning.

    weak_magnet_gap: distance between the paired magnets of the lower joint; raise it to weaken the joint
    strong_magnet_gap: distance between the paired magnets of the upper joint, with the grille's boss seated
    adapter_magnet_recess: how far the adapter's magnets sit below its top face (same value as the adapter's)
    push_out_hole: hole on each magnet's axis from the far face, to push the magnet out with a pin
    stud_notches: notches in the top for the studs and nuts of the sheet cup grille's mount
    stud_clearance: air round each nut and under each stud tip in those notches
    """
    layout = scale_layout()
    axis_x, axis_y = layout.axis
    adapter, dowel, seat, tower = layout.adapter, layout.dowel, layout.seat, layout.tower
    floor_gap = measured("aimant_puit_fond")

    body = Pos(axis_x, axis_y, tower.bottom) * Cylinder(tower.radius, tower.top - tower.bottom, align=CMIN)
    if not draft:
        body = polish(body, _top_rim(body, tower.top), 1.0)

    # The upper socket takes the grille's boss.
    socket_height = seat.height + seat.socket_clearance
    socket_floor_z = tower.top_seat_z - socket_height
    body -= scale_seat(tower.top_seat_z, socket_height, up=False)

    # Lower magnets: wells open at the bottom face, the magnet pushed to the
    # well's end, so the air under it makes up the joint's gap with the
    # adapter's recessed magnets. A pin pushed down the hole from the upper
    # socket's floor gets the magnet back out, so trial gaps reuse magnets.
    weak_well_depth = measured("aimant_petit_hauteur") + weak_magnet_gap - adapter_magnet_recess
    for well_x, well_y in adapter.weak_magnets:
        body -= small_magnet_well_cutter(well_x, well_y, tower.bottom - floor_gap, height=weak_well_depth)
        body -= push_out_hole_cutter(
            well_x, well_y, tower.bottom + weak_well_depth, socket_floor_z, push_out_hole,
            measured("aimant_petit_diametre"))

    # Dowel hole: as deep as the dowel's tower end, so a dowel pushed home stands `proud`.
    body -= Pos(dowel.x, dowel.y, tower.bottom) * Cylinder(dowel.tower_hole / 2.0, dowel.in_tower, align=CMIN)

    # Pockets for the two anti-rotation keys, as deep as the dowel's, 0.10 under the key.
    key = layout.key
    for key_x, key_y in key.centres:
        body -= Pos(key_x, key_y, tower.bottom) * Box(
            key.width - key.press, key.length - key.press, dowel.in_tower, align=CMIN)

    # Upper magnets: wells going down from the upper socket's floor, the magnet
    # pushed to the well's end. The grille's magnets are flush in its boss,
    # which stops `socket_clearance` above the floor, so the well's extra depth
    # makes up the rest of the gap. A pin pushed up the hole from the bottom
    # face gets the magnet out; under the west one it goes through the dowel's bore.
    strong_well_depth = measured("aimant_hauteur") + strong_magnet_gap - seat.socket_clearance
    for well_x, well_y in tower.strong_magnets:
        well_bottom = socket_floor_z - strong_well_depth
        body -= magnet_well_cutter(well_x, well_y, well_bottom - floor_gap, height=strong_well_depth)
        body -= Pos(well_x, well_y, tower.bottom - 1.0) * Cylinder(
            push_out_hole / 2.0, well_bottom - tower.bottom + 1.01, align=CMIN)

    if stud_notches:
        body -= _stud_notches(layout, stud_clearance)

    return scale_frame(body)
