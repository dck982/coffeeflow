from nurb import *

from system import scale_layout


@assembly
def purge_tray_hanger_assembly(slide_out=0.0, shelf_thickness=measured("tablette_epaisseur"),
                               plate_thickness=3.0, rail_clearance=0.5):
    """The hanger pushed onto the shelf's front edge, the purge tray hanging from its rails.
    Use frame: X across, Y from the front face backwards, Z up, shelf underside at Z 0.

    slide_out: how far the tray is pulled out towards the front, in mm
    shelf_thickness: the shelf the hanger pinches, passed on to it
    plate_thickness: the hanger's plate thickness, passed on to it
    rail_clearance: the hanger's play at the wings, passed on to it
    """
    # The runtime hands the parameters in as named floats, which build123d cannot copy.
    shelf_thickness, plate_thickness, rail_clearance, slide_out = (
        float(shelf_thickness), float(plate_thickness), float(rail_clearance), float(slide_out))
    hanger = use("purge_tray_hanger", shelf_thickness=shelf_thickness,
                 plate_thickness=plate_thickness,
                 rail_clearance=rail_clearance)
    hanger = Rot(-90, 0, 0) * hanger

    shelf = obstacle(Pos(0.0, plate_thickness + 100.0, shelf_thickness / 2.0) * Box(300.0, 200.0, shelf_thickness),
                     "the shelf")

    # The wings rest on the 45° rails, so the tray drops by the sideways play;
    # a tenth of it is left as a gap so the check sees no contact.
    tray = use("purge_tray")
    tray_height = tray.bounding_box().size.Z
    rim = -plate_thickness - 0.9 * rail_clearance
    tray_length = scale_layout().grille_inner.length
    tray = Pos(0.0, tray_length / 2.0 + plate_thickness - slide_out, rim - tray_height) * tray
    return hanger, shelf, tray
