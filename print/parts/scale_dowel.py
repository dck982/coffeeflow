from nurb import *

from system import CMIN, scale_layout


def _round_dowel(length, entry_chamfer, draft):
    """Hollow pin; the pin that pushes out the tower's strong magnet above it goes through."""
    dowel = scale_layout().dowel
    pin = Cylinder(dowel.diameter / 2.0, length, align=CMIN)
    if not draft:
        pin = _chamfer_ends(pin, length, dowel.tip, entry_chamfer)
    return pin - Pos(0, 0, -1.0) * Cylinder(dowel.bore / 2.0, length + 2.0, align=CMIN)


def _anti_rotation_key(length, entry_chamfer, draft):
    """Rectangular pin, `width` along X (the direction it stops the tower
    turning), `length` along Y. Its vertical edges are chamfered too, so it
    goes into the printed pocket's rounded corners."""
    key = scale_layout().key
    pin = Box(key.width, key.length, length, align=CMIN)
    if draft:
        return pin
    pin = polish(pin, pin.edges().filter_by(Axis.Z), entry_chamfer)
    return _chamfer_ends(pin, length, scale_layout().dowel.tip, entry_chamfer)


def _chamfer_ends(pin, length, tip, entry_chamfer):
    """45 degree tip on the proud end, `entry_chamfer` on the end pushed into the tower."""
    pin = polish(pin, pin.edges().filter_by(lambda e: e.bounding_box().min.Z > length - 0.01), tip)
    return polish(pin, pin.edges().filter_by(lambda e: e.bounding_box().max.Z < 0.01), entry_chamfer)


@part
def scale_dowel(proud=1.0, entry_chamfer=0.3, key=False, draft=False):
    """Pin pressed into the bottom of the scale tower. Round, its proud end
    drops into the adapter's hex key hole and sets where the tower stands;
    as a key, rectangular, it drops into one of the adapter's two windows and
    stops the tower turning about the round one. Prints standing, the tower
    end on the bed and the tip up, standalone at the origin.

    proud: how far the pin stands out of the tower, into the adapter (2.5 was too awkward)
    entry_chamfer: chamfer on the end pushed into the tower, which also takes the bed's squash
    key: the rectangular anti-rotation key instead of the round dowel
    """
    layout = scale_layout()
    max_proud = layout.key.window_depth - 0.5 if key else layout.dowel.max_proud
    if proud > max_proud:
        where = "the adapter's window" if key else "the load cell"
        reject(f"The pin can stand at most {max_proud:.1f} mm proud: past that it bottoms on {where}.",
               param="proud")
    length = layout.dowel.in_tower + proud
    if key:
        return _anti_rotation_key(length, entry_chamfer, draft)
    return _round_dowel(length, entry_chamfer, draft)
