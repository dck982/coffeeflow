"""Write the fastener drawing of the sheet cup grille for a JLCCNC quote.

The top view is traced from the built part's top face, as the STEP carries
it, so the drawing cannot disagree with the file that is cut. The studs'
positions are dimensioned from the left and bottom edges; their reference,
side and the order notes are in the notes block.

Run from print/:
    uv run --with nurb --with matplotlib python drawing_scale_grille_inner_sheet.py
It writes build/scale_grille_inner_sheet_pem.pdf. Export the STEP that goes
with it by `nurb export scale_grille_inner_sheet --formats step`.
"""

import datetime
import pathlib
import sys

import matplotlib

matplotlib.use("pdf")
import matplotlib.pyplot as plt
from matplotlib.patches import Polygon, Rectangle

from nurb import Axis, GeomType, builder, measured

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE / "parts")]
from system import scale_grille_inner_studs, scale_layout  # noqa: E402

PART = HERE / "parts" / "scale_grille_inner_sheet.py"
TARGET = HERE / "build" / "scale_grille_inner_sheet_pem.pdf"
STEP_NAME = "scale_grille_inner_sheet.step"

A4_LANDSCAPE = (297.0 / 25.4, 210.0 / 25.4)
SCALE = 1.5                      # drawing mm per part mm
VIEW_ORIGIN = (28.0, 32.0)       # page mm of the part's lower-left corner
SAMPLES_PER_LINE = 2
SAMPLES_PER_CURVE = 96
LINE = 0.35
THIN = 0.18


def _top_face_loops(shape):
    """Closed polylines (part mm, STEP frame) of the top face's outline and holes."""
    top = shape.faces().sort_by(Axis.Z)[-1]
    loops = []
    for wire in [top.outer_wire(), *top.inner_wires()]:
        points = []
        for edge in wire.order_edges():
            samples = SAMPLES_PER_LINE if edge.geom_type == GeomType.LINE else SAMPLES_PER_CURVE
            points += [(p.X, p.Y) for p in (edge @ (k / samples) for k in range(samples))]
        loops.append(points)
    return loops


def _stud_centres(layout):
    """Stud centres in the STEP frame: the machine frame mirrored across Y,
    as `scale_frame` leaves every scale part."""
    return [(x, -y) for x, y in scale_grille_inner_studs(layout)]


class Page:
    """An A4 sheet in page millimetres, with the part placed at SCALE."""

    def __init__(self, corner):
        self.figure = plt.figure(figsize=A4_LANDSCAPE)
        self.axes = self.figure.add_axes([0, 0, 1, 1])
        self.axes.set_xlim(0, 297)
        self.axes.set_ylim(0, 210)
        self.axes.set_aspect("equal")
        self.axes.axis("off")
        self.corner = corner

    def at(self, x, y):
        return (VIEW_ORIGIN[0] + (x - self.corner[0]) * SCALE,
                VIEW_ORIGIN[1] + (y - self.corner[1]) * SCALE)

    def text(self, x, y, text, size=7, **kwargs):
        self.axes.text(x, y, text, fontsize=size, family="DejaVu Sans", **kwargs)

    def line(self, points, width=LINE, **kwargs):
        xs, ys = zip(*points)
        self.axes.plot(xs, ys, color="black", linewidth=width, solid_capstyle="butt", **kwargs)

    def arrow_dimension(self, start, end, offset_point, label, vertical=False):
        """A linear dimension between two page points, its line through offset_point."""
        if vertical:
            x = offset_point[0]
            a, b = (x, start[1]), (x, end[1])
            self.line([start, (x + 1.5 * (1 if x > start[0] else -1), start[1])], THIN)
            self.line([end, (x + 1.5 * (1 if x > end[0] else -1), end[1])], THIN)
        else:
            y = offset_point[1]
            a, b = (start[0], y), (end[0], y)
            self.line([start, (start[0], y + 1.5 * (1 if y > start[1] else -1))], THIN)
            self.line([end, (end[0], y + 1.5 * (1 if y > end[1] else -1))], THIN)
        self.axes.annotate("", xy=a, xytext=b, arrowprops=dict(arrowstyle="<->", linewidth=THIN,
                                                                shrinkA=0, shrinkB=0))
        mid = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
        if vertical:
            self.text(mid[0] - 1.0, mid[1], label, ha="right", va="center", rotation=90)
        else:
            self.text(mid[0], mid[1] + 0.8, label, ha="center", va="bottom")


def _top_view(page, loops, studs, corner, size):
    for loop in loops:
        page.axes.add_patch(Polygon([page.at(*p) for p in loop], closed=True, fill=False,
                                    linewidth=LINE, edgecolor="black"))
    for x, y in studs:
        cx, cy = page.at(x, y)
        page.axes.add_patch(plt.Circle((cx, cy), measured("pem_fhp_m3_tete") / 2.0 * SCALE, fill=False,
                                       linewidth=THIN, linestyle=(0, (2, 1.5)), edgecolor="black"))
        page.line([(cx - 4, cy), (cx + 4, cy)], THIN, linestyle=(0, (6, 1.5, 1, 1.5)))
        page.line([(cx, cy - 4), (cx, cy + 4)], THIN, linestyle=(0, (6, 1.5, 1, 1.5)))

    width, length = size
    left, bottom = page.at(*corner)
    right, top = page.at(corner[0] + width, corner[1] + length)
    page.arrow_dimension((left, top), (right, top), (0, top + 10), f"{width:g}")
    page.arrow_dimension((right, bottom), (right, top), (right + 10, 0), f"{length:g}", vertical=True)

    xs = sorted({round(x - corner[0], 2) for x, _ in studs})
    ys = sorted({round(y - corner[1], 2) for _, y in studs})
    for k, dx in enumerate(xs):
        px, _ = page.at(corner[0] + dx, corner[1])
        page.arrow_dimension((left, bottom), (px, bottom), (0, bottom - 6 - 6 * k), f"{dx:g}")
    for k, dy in enumerate(ys):
        _, py = page.at(corner[0], corner[1] + dy)
        page.arrow_dimension((left, bottom), (left, py), (left - 6 - 6 * k, 0), f"{dy:g}", vertical=True)

    # Callout on the top-right stud.
    x, y = max(studs, key=lambda s: (s[0], s[1]))
    cx, cy = page.at(x, y)
    page.axes.annotate(
        "4× Ø3.0 +0.08/0\nFHS-M3-6\nfrom the top face,\nhead flush",
        xy=(cx + 1.6, cy + 1.6), xytext=(right + 18, 116), fontsize=7, family="DejaVu Sans",
        arrowprops=dict(arrowstyle="-", linewidth=THIN, shrinkA=0, shrinkB=0))
    page.text(left, top + 24, "TOP VIEW — top face (cup side) toward the viewer", size=8, weight="bold")
    page.text(left, top + 19, f"Scale {SCALE:g}:1. Datums: left edge (X) and bottom edge (Y). "
                              f"All openings as in {STEP_NAME}.", size=6.5)


def _section_detail(page, origin, sheet):
    """Side view of one stud through the sheet, not to scale with the top view."""
    zoom = 6.0
    x0, y0 = origin
    length = measured("pem_fhp_m3_longueur")
    head = measured("pem_fhp_m3_tete")
    half_span = 7.0
    page.axes.add_patch(Rectangle((x0 - half_span * zoom, y0), (half_span - head / 2) * zoom, sheet * zoom,
                                  facecolor="0.85", edgecolor="black", linewidth=LINE))
    page.axes.add_patch(Rectangle((x0 + head / 2 * zoom, y0), (half_span - head / 2) * zoom, sheet * zoom,
                                  facecolor="0.85", edgecolor="black", linewidth=LINE))
    page.axes.add_patch(Polygon([(x0 - head / 2 * zoom, y0 + sheet * zoom), (x0 + head / 2 * zoom, y0 + sheet * zoom),
                                 (x0 + 1.5 * zoom, y0 + 0.3 * zoom), (x0 + 1.5 * zoom, y0 - length * zoom),
                                 (x0 - 1.5 * zoom, y0 - length * zoom), (x0 - 1.5 * zoom, y0 + 0.3 * zoom)],
                                closed=True, facecolor="white", edgecolor="black", linewidth=LINE, hatch="////"))
    page.text(x0, y0 + sheet * zoom + 10, "DETAIL — stud through the sheet (not to scale)",
              size=7.5, weight="bold", ha="center")
    page.text(x0 + half_span * zoom + 2, y0 + sheet * zoom, "top face (cups)\nhead flush", size=6.5, va="center")
    page.text(x0 + half_span * zoom + 2, y0 + sheet * zoom / 2 - 3, f"304 sheet {sheet:g} mm", size=6.5, va="center")
    page.text(x0 + 1.5 * zoom + 2, y0 - length * zoom / 2, f"M3 shank, L = {length:g}\nbelow the sheet", size=6.5,
              va="center")


NOTES = [
    "Material: stainless steel 304, 1.0 mm sheet. Flat part, no bends.",
    "    Laser cut per {step}.",
    "Finish: brushed top face. Deburr all edges and openings.",
    "Hardware: 4× FHS-M3-6 stainless self-clinching flush-head studs, from the",
    "    JLCCNC sheet-metal fasteners chart. Not FH (carbon steel): food contact.",
    "Installation: heads on the TOP face (the face shown in the top view), flush;",
    "    shanks protrude from the bottom face. Hole Ø3.0 +0.08/0.",
    "Please state in the quote whether the studs are installed before or after brushing.",
    "Part for food contact (coffee machine drip tray): no oil or coating left on it.",
]


def _notes(page, x, y):
    page.text(x, y, "NOTES", size=8, weight="bold")
    for k, note in enumerate(NOTES):
        page.text(x, y - 5 - 3.6 * k, note.format(step=STEP_NAME), size=6.5)


def _title_block(page):
    x, y, width, height = 197.0, 8.0, 92.0, 26.0
    page.axes.add_patch(Rectangle((x, y), width, height, fill=False, linewidth=LINE))
    rows = [("Part", "scale_grille_inner_sheet (cup grille)"),
            ("Project", "coffeeflow — drip tray scale"),
            ("Material", "304 stainless, 1.0 mm"),
            ("Quantity", "1"),
            ("Units", "mm"),
            ("Date / by", f"{datetime.date.today().isoformat()} — David Clerc")]
    for k, (key, value) in enumerate(rows):
        row_y = y + height - 4 - 4 * k
        page.text(x + 2, row_y, key, size=6.5, weight="bold")
        page.text(x + 22, row_y, value, size=6.5)


def main():
    layout = scale_layout()
    shape, _, _ = builder.build(PART)
    box = shape.bounding_box()
    corner = (box.min.X, box.min.Y)
    size = (round(box.size.X, 3), round(box.size.Y, 3))
    studs = _stud_centres(layout)

    page = Page(corner)
    page.axes.add_patch(Rectangle((5, 5), 287, 200, fill=False, linewidth=LINE))
    _top_view(page, _top_face_loops(shape), studs, corner, size)
    _section_detail(page, (218.0, 150.0), layout.grille_inner_sheet.thickness)
    _notes(page, 172.0, 100.0)
    _title_block(page)

    TARGET.parent.mkdir(exist_ok=True)
    page.figure.savefig(TARGET)
    print(f"{TARGET.relative_to(HERE)}: studs at "
          + ", ".join(f"({x - corner[0]:g}, {y - corner[1]:g})" for x, y in studs))


if __name__ == "__main__":
    main()
