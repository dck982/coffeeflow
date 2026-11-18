from nurb import *

from system import scale_layout

SIDE_WALL = 1.5


def _box(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=(Align.MIN, Align.MIN, Align.MIN))


@part
def scale_bumper(grip=0.2, edge_chamfer=0.8, draft=False):
    """
    TPU hat pushed over the tray's east rear tower; it stops the tray against the back of the mouth.

    grip: how much narrower the hat's opening is than the tower, so it holds by squeezing
    edge_chamfer: chamfer on the outer rim of the open end
    """
    tray = scale_layout().tray
    opening = tray.bumper_tower_width - grip
    if opening >= tray.bumper_tower_width:
        reject(f"grip {grip} leaves the hat loose on the {tray.bumper_tower_width} mm tower: "
               "raise it above 0", param="grip")
    # Modelled as printed: the end plate on the bed, the opening centred on X,
    # the tower's top toward +Y and its open underside at Y 0.
    tower_height = tray.bumper_tower_top - tray.underside
    half_outer = opening / 2.0 + SIDE_WALL
    height = tray.bumper_cap + tray.bumper_tower_length
    body = _box(-half_outer, half_outer, 0.0, tower_height + SIDE_WALL, 0.0, height)
    body -= _box(-opening / 2.0, opening / 2.0, -1.0, tower_height, tray.bumper_cap, height + 1.0)
    if draft:
        return body
    # The outer rim of the open end; the bed face, the inside and the open
    # underside stay sharp.
    rim = body.edges().filter_by(
        lambda edge: edge.bounding_box().min.Z > height - 1e-3
        and (abs(abs(edge.center().X) - half_outer) < 1e-3
             or abs(edge.center().Y - (tower_height + SIDE_WALL)) < 1e-3))
    return polish(body, rim, edge_chamfer)
