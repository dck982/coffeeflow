"""Write the tray's 3MF for the P2S, in PETG Basic.

By default this writes build/scale_tray.3mf with nurb's own settings
(gyroid 10 %, 3 walls, the brim `warp_risk` asks for) on the P2S's stock PETG
profiles: the same file as `nurb export scale_tray`.

With --sheet it builds the `scale_tray_sheet` variant, for the 1 mm stainless
outer grille, and the file name takes `_sheet`.

With --watertight it writes build/scale_tray_watertight.3mf and lays these
over them as well:

- Walls and floor solid: 6 loops fill the 2.5 mm walls (0.42 + 5 x 0.45), and
  6 bottom plus 7 top layers cover the 2.5 mm floor's 12.5 layers, so no sparse
  infill is left inside them for water to run through. Only the purge ramp,
  closed on every side, keeps infill.
- Every top surface ironed: the floor's top face, the rim and the ramp's flat.
- 255 °C instead of 250 and the part fan at 20-40 % instead of 30-60 %: the
  layers fuse better, which is what closes the walls.

Run from print/: uv run --with nurb python export_scale_tray.py [--sheet] [--watertight]
"""

import argparse
import json
import pathlib
import tempfile

from nurb import builder, checks, slicing

HERE = pathlib.Path(__file__).resolve().parent
PART = HERE / "parts" / "scale_tray.py"
BUILD = HERE / "build"
MACHINE = "Bambu Lab P2S"

PROCESS = {
    "wall_loops": "6",
    "bottom_shell_layers": "6",
    "top_shell_layers": "7",
    "ironing_type": "top",
}

FILAMENT = {
    "nozzle_temperature": ["255"],
    "fan_min_speed": ["20"],
    "fan_max_speed": ["40"],
}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--sheet", action="store_true", help="the variant for the stainless outer grille")
    parser.add_argument("--watertight", action="store_true", help="solid walls and floor, ironing, hotter and less fan")
    args = parser.parse_args()
    watertight = args.watertight

    shape, _, _ = builder.build(PART, overrides={"sheet_grille": True} if args.sheet else None)
    process_settings, notes = slicing.tuned(shape, checks.from_card(PART))
    if watertight:
        process_settings.update(PROCESS)

    exe = slicing.app()
    if exe is None:
        raise SystemExit("no slicer installed")
    machine = slicing.machine(slicing.vendors(exe), MACHINE)
    process, stock_filament = slicing.profiles_for(machine, filament="PETG")
    target = BUILD / ("scale_tray" + ("_sheet" if args.sheet else "")
                      + ("_watertight" if watertight else "") + ".3mf")

    BUILD.mkdir(exist_ok=True)
    builder.write_3mf(shape, target)
    with tempfile.TemporaryDirectory() as scratch:
        filament = stock_filament
        if watertight:
            filament_settings = slicing._flatten(stock_filament)
            filament_settings.update(FILAMENT)
            filament = pathlib.Path(scratch) / f"{stock_filament.stem}.json"
            filament.write_text(json.dumps(filament_settings), encoding="utf-8")
        slicing.write_project(target, target, machine, process, filament, exe, settings=process_settings)
    print(f"{target.relative_to(HERE)}: {machine.stem}, {process.stem}, {stock_filament.stem}")
    print("  " + ", ".join(notes))
    if watertight:
        print("  " + ", ".join(f"{key} {value}" for key, value in {**PROCESS, **FILAMENT}.items()))


if __name__ == "__main__":
    main()
