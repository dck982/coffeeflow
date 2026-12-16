from nurb import *

from system import scale_flip, scale_frame, scale_layout


@assembly
def purge_tray_assembly(explode=0.0):
    """The purge tray set on the cup grille, inside the outer grille, in the
    machine frame as the parts leave `scale_frame`.

    explode: lifts the purge tray off the cup grille, in mm
    """
    explode = float(explode)
    if explode < 0.0:
        reject(f"explode {explode} is negative: raise it to 0 or more", param="explode")
    layout = scale_layout()
    axis_x, axis_y = layout.axis
    tray_on_grille = Pos(axis_x, axis_y, layout.grille_inner.top + explode) * use("purge_tray")
    return (
        scale_flip(use("scale_grille_outer")),
        scale_flip(use("scale_grille_inner")),
        scale_frame(tray_on_grille),
    )
