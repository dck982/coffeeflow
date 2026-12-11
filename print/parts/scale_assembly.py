from nurb import *

from system import AMIN, CMIN, scale_flip, scale_frame, scale_layout

# Sheet thickness of the mouth's walls: only their inner faces matter here.
_SHEET = 2.0


def _block(x0, x1, y0, y1, z0, z1):
    return Pos(x0, y0, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=AMIN)


def _front_lip(layout):
    """The front lip, folded past square toward the machine: its outer face
    runs from the foot (Y lip_foot) to the top's outer edge."""
    sheet = layout.plate_thickness
    foot = measured("scale_tole_rebord_base_y")
    top_inner = measured("scale_tole_rebord_sommet_y")
    height = measured("scale_tole_rebord_avant")
    section = Polygon((foot - sheet, 0.0), (foot, 0.0), (top_inner + sheet, height),
                      (top_inner, height), align=None)
    return extrude(Plane.YZ * section, layout.plate_width, dir=(1, 0, 0))


def _base_plate(layout):
    """The machine's folded base plate: perforated floor, two side walls,
    front and rear lips."""
    sheet = layout.plate_thickness
    width, depth = layout.plate_width, layout.plate_depth
    lip_foot = measured("scale_tole_rebord_base_y")
    fold = layout.fold
    floor = _block(-sheet, width + sheet, fold - sheet, lip_foot, -sheet, 0.0)
    for x, y in layout.holes:
        floor -= Pos(x, y, -sheet) * Cylinder(layout.hole_diameter / 2.0, sheet, align=CMIN)
    wall_height = measured("scale_tole_paroi_hauteur")
    wall_length = measured("scale_tole_paroi_longueur")
    walls = (
        _block(-sheet, 0.0, fold, wall_length, 0.0, wall_height)
        + _block(width, width + sheet, fold, wall_length, 0.0, wall_height)
        + _front_lip(layout)
        + _block(0.0, width, fold - sheet, fold, 0.0, measured("scale_tole_rebord_arriere"))
    )
    return floor + walls


def _mouth(layout):
    """The opening in the machine's face behind the base plate: back wall,
    ceiling and two cheeks. The left rubber bumper stands out of the back wall."""
    half = measured("scale_bouche_largeur") / 2.0
    back = -measured("scale_bouche_profondeur")
    ceiling = measured("scale_bouche_plafond")
    x0, x1 = layout.centre_x - half, layout.centre_x + half
    shell = (
        _block(x0 - _SHEET, x1 + _SHEET, back - _SHEET, back, 0.0, ceiling + _SHEET)
        + _block(x0 - _SHEET, x1 + _SHEET, back, 0.0, ceiling, ceiling + _SHEET)
        + _block(x0 - _SHEET, x0, back, 0.0, 0.0, ceiling)
        + _block(x1, x1 + _SHEET, back, 0.0, 0.0, ceiling)
    )
    bumper = Pos(layout.tray.bumper_west[0], back, measured("scale_taquet_z")) * (
        Rot(-90, 0, 0) * Cylinder(4.0, measured("scale_taquet_saillie"), align=CMIN)
    )
    return shell + bumper


def _load_cell(layout):
    cell = layout.cell
    return _block(cell.x0, cell.x1, cell.y0, cell.y1, cell.z0, cell.z1)


def _pcb(layout):
    """The scale board with its two terminal blocks as one envelope."""
    box = layout.box
    board_top = box.pcb_underside + 1.6
    board = _block(box.pcb_x0, box.pcb_x1, box.pcb_y0, box.pcb_y1, box.pcb_underside, board_top)
    blocks_top = board_top + measured("scale_pcb_bornier_hauteur")
    block_depth = 6.3
    blocks = (
        _block(box.pcb_x0, box.pcb_x0 + block_depth, box.pcb_y0 + 4.0, box.pcb_y1 - 4.0, board_top, blocks_top)
        + _block(box.pcb_x1 - block_depth, box.pcb_x1, box.pcb_y0 + 4.0, box.pcb_y1 - 4.0, board_top, blocks_top)
    )
    return board + blocks


def _bumper_in_place(layout):
    """The hat is modelled standing on its end plate, its open underside
    toward -Y; on the tray the plate faces the back of the mouth and the
    open side faces down."""
    tray = layout.tray
    proud = tray.bumper_tower_length + tray.bumper_cap
    cap = Pos(tray.bumper_x, tray.y_rear - proud, tray.underside) * (
        Rot(0, 180, 0) * Rot(-90, 0, 0) * use("scale_bumper"))
    return scale_frame(cap)


def _hanging_from_tower(layout, x, y, pin):
    """Pins are modelled standing tip up at the origin; in place each hangs
    tip down from the tower's bottom, `proud` into the adapter."""
    return scale_frame(Pos(x, y, layout.tower.bottom + layout.dowel.in_tower) * (Rot(180, 0, 0) * pin))


def _pins_in_place(layout):
    """The round dowel over the key hole and the two anti-rotation keys."""
    dowel = _hanging_from_tower(layout, layout.dowel.x, layout.dowel.y, use("scale_dowel"))
    keys = [_hanging_from_tower(layout, x, y, use("scale_dowel", key=True)) for x, y in layout.key.centres]
    return Compound([dowel, *keys])


@assembly
def scale_assembly(explode=0.0, show_machine=True):
    """The drip tray scale on the machine's base plate, as the parts leave
    `scale_frame`: machine to the north (+Y), user to the south.

    explode: lifts each layer of parts apart along Z, in mm per layer; 0 is assembled
    show_machine: draws the base plate, the mouth, the load cell and the PCB
    """
    explode = float(explode)
    if explode < 0.0:
        reject(f"explode {explode} is negative: raise it to 0 or more", param="explode")
    layout = scale_layout()

    def lifted(solid, layer):
        return Pos(0, 0, explode * layer) * solid

    parts = [
        use("scale_base"),
        use("scale_catch_tray"),
        lifted(scale_flip(use("scale_lid")), 1),
        lifted(scale_flip(use("scale_adapter")), 1),
        lifted(use("scale_tray"), 2),
        lifted(_bumper_in_place(layout), 2),
        lifted(use("scale_tower"), 4),
        lifted(_pins_in_place(layout), 4),
        lifted(scale_flip(use("scale_grille_outer")), 4),
        lifted(scale_flip(use("scale_grille_inner")), 5),
    ]
    if show_machine:
        parts += [
            obstacle(scale_frame(_base_plate(layout)), "the base plate"),
            obstacle(scale_frame(_mouth(layout)), "the mouth"),
            obstacle(scale_frame(_load_cell(layout)), "the load cell"),
            obstacle(scale_frame(_pcb(layout)), "the scale PCB"),
        ]
    return tuple(parts)
