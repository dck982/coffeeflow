#!/usr/bin/env -S uv run
# /// script
# requires-python = ">=3.10"
# dependencies = ["matplotlib>=3.8"]
# ///
"""Trace une capture haute fréquence CoffeeFlow enregistrée localement.

Exemple :
    uv run firmware/analysis/plot_hf_capture.py captures/260917-143012.json --output capture.png

Le débit de la balance est une dérivée centrée et lissée du poids. Sa valeur
est en g/s (pratiquement ml/s pour de l'eau), afin de le comparer directement
au débitmètre.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path
from typing import Any

import matplotlib.pyplot as plt

from analyze_hf_capture import boiler_temperature_usable


# Cylindrée de la pompe à engrenage, en ml par tour.
PUMP_ML_PER_TURN = 0.1

PHASE_STYLE = {
    "thermal_preheat": ("précharge thermique", "#4a9bb5"),
    "filling": ("remplissage", "#8c6bb1"),
    "preinfusion": ("pré-infusion", "#6baed6"),
    "ramp": ("montée", "#9ecae1"),
    "infusion": ("infusion", "#fdae6b"),
    "ramp_down": ("descente", "#74c476"),
    "cooldown": ("récupération", "#bdbdbd"),
    "purge": ("purge", "#fb6a4a"),
}


def validate_capture(payload: Any) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise RuntimeError("le fichier JSON ne contient pas un objet")
    if payload.get("schema") not in ("coffeeflow.hf_capture.v1", "coffeeflow.hf_capture.v2",
                                     "coffeeflow.hf_capture.v3", "coffeeflow.hf_capture.v4") or not isinstance(payload.get("samples"), list):
        raise RuntimeError("capture inconnue ou incompatible")
    return payload


def values(samples: list[dict[str, Any]], key: str) -> list[float]:
    return [float(sample.get(key, 0.0)) for sample in samples]


def optional_values(samples: list[dict[str, Any]], key: str) -> list[float]:
    """Série dont les valeurs absentes ou nulles (consigne sans objet) valent NaN."""
    return [float(sample[key]) if sample.get(key) is not None else float("nan") for sample in samples]


def weight_flow_g_s(times: list[float], weight_g: list[float], window_s: float) -> list[float]:
    """Dérivée centrée du poids sur une fenêtre temporelle donnée.

    Les bords, où une fenêtre entière n'est pas disponible, sont laissés à
    NaN pour ne pas leur attribuer une pente artificielle.
    """
    if window_s <= 0:
        raise RuntimeError("la fenêtre de débit balance doit être strictement positive")
    half_window_s = window_s / 2.0
    flow = [float("nan")] * len(times)
    left = 0
    right = 0
    for index, time_s in enumerate(times):
        while left < len(times) and times[left] < time_s - half_window_s:
            left += 1
        while right < len(times) and times[right] <= time_s + half_window_s:
            right += 1
        right_index = right - 1
        if left < index < right_index:
            elapsed_s = times[right_index] - times[left]
            if elapsed_s > 0:
                flow[index] = (weight_g[right_index] - weight_g[left]) / elapsed_s
    return flow


def derivative(values_: list[float], times: list[float], sample_distance: int = 1) -> list[float]:
    """Dérivée arrière sur plusieurs samples, en tenant compte du temps réel."""
    if sample_distance <= 0:
        raise RuntimeError("la distance de dérivation du débit doit être strictement positive")
    result = [float("nan")] * len(values_)
    for index in range(sample_distance, len(values_)):
        delta = values_[index] - values_[index - sample_distance]
        result[index] = delta
    return result


def phase_spans(samples: list[dict[str, Any]], times: list[float], end_s: float) -> list[tuple[float, float, str]]:
    """Regroupe les modes consécutifs en intervalles pour le fond du graphe."""
    if not samples or "mode" not in samples[0]:
        return []
    spans: list[tuple[float, float, str]] = []
    start_s = times[0]
    mode = str(samples[0].get("mode", ""))
    for index in range(1, len(samples)):
        next_mode = str(samples[index].get("mode", ""))
        if next_mode != mode:
            spans.append((start_s, times[index], mode))
            start_s = times[index]
            mode = next_mode
    spans.append((start_s, max(end_s, times[-1]), mode))
    return spans


def plot(capture: dict[str, Any], weight_flow_window_s: float = 2.0,
         flow_derivative_samples: int = 0) -> plt.Figure:
    samples: list[dict[str, Any]] = capture["samples"]
    if not samples:
        raise RuntimeError("la capture ne contient aucun échantillon")
    elapsed_s = [float(sample["t_ms"]) / 1000.0 for sample in samples]
    pressure = values(samples, "pressure_bar")
    # Le v3 ajoute le firmware et le profil ; ses échantillons sont ceux du v2.
    v2 = capture["schema"] in ("coffeeflow.hf_capture.v2", "coffeeflow.hf_capture.v3",
                               "coffeeflow.hf_capture.v4")
    if v2:
        temperature = [float(sample["boiler_temperature_c"])
                       if boiler_temperature_usable(sample)
                       else float("nan")
                       for sample in samples]
        # La sonde XDB401 n'est pas celle de la chaudière et écrase son échelle.
        xdb401_temperature = None
    else:
        temperature = values(samples, "temperature_c")
        xdb401_temperature = None
    initial_temperature = next((value for value in temperature if math.isfinite(value)), float("nan"))
    temperature_drop = [initial_temperature - value if math.isfinite(value) else float("nan")
                        for value in temperature]
    flow, volume, weight = values(samples, "flow_ml_s"), values(samples, "volume_ml"), values(samples, "weight_g")
    balance_flow = weight_flow_g_s(elapsed_s, weight, weight_flow_window_s)
    if flow_derivative_samples>0:
        flow_derivative = derivative(flow, elapsed_s, flow_derivative_samples)
    else:
        flow_derivative = None
    commanded, reported = values(samples, "pump_pct_commanded"), values(samples, "pump_pct_reported")

    figure, axes = plt.subplots(5, 1, figsize=(13, 12), sharex=True, layout="constrained")
    duration_s = (int(capture["ended_at_us"]) - int(capture["started_at_us"])) / 1_000_000.0
    profile = capture.get("profile") if isinstance(capture.get("profile"), dict) else {}
    profile_name = f" · {profile['name']}" if capture["schema"] == "coffeeflow.hf_capture.v4" \
        and profile.get("name") else ""
    figure.suptitle(f"CoffeeFlow · {capture['origin']}{profile_name} · {duration_s:.1f} s · "
                    f"{capture['sample_count']} échantillons")

    for start_s, end_s, mode in phase_spans(samples, elapsed_s, duration_s):
        label, color = PHASE_STYLE.get(mode, (mode, "#d9d9d9"))
        for axis in axes:
            axis.axvspan(start_s, end_s, color=color, alpha=0.11, linewidth=0, zorder=0)
        if end_s - start_s >= 0.6:
            axes[0].text((start_s + end_s) / 2.0, 0.98, label,
                         transform=axes[0].get_xaxis_transform(),
                         ha="center", va="top", fontsize=8, color="#555555")

    axes[0].plot(elapsed_s, pressure, color="tab:red", label="pression")
    if capture["schema"] == "coffeeflow.hf_capture.v4":
        axes[0].plot(elapsed_s, optional_values(samples, "pressure_setpoint_bar"), color="tab:red", linestyle=":",
                     linewidth=1.2, label="consigne de pression")
    # En v4, un trait à chaque changement de phase du profil, avec son nom.
    phase_names = [str(phase.get("name", "")) for phase in profile.get("phases", [])
                   if isinstance(phase, dict)] if capture["schema"] == "coffeeflow.hf_capture.v4" else []
    previous_phase = None
    for sample, time_s in zip(samples, elapsed_s):
        phase = sample.get("phase_index")
        if phase is not None and phase != previous_phase:
            for axis in axes:
                axis.axvline(time_s, color="#777777", linewidth=0.6, linestyle="--", zorder=1)
            if phase < len(phase_names):
                axes[1].text(time_s, 0.02, phase_names[phase], transform=axes[1].get_xaxis_transform(),
                             rotation=90, ha="right", va="bottom", fontsize=7, color="#555555")
        if phase is not None:
            previous_phase = phase
    axes[0].set_ylabel("bar")
    pump_axis = axes[0].twinx()
    pump_axis.step(elapsed_s, commanded, where="post", color="tab:blue", linestyle="--", label="pompe demandée")
    pump_axis.step(elapsed_s, reported, where="post", color="tab:blue", label="pompe rapportée")
    pump_axis.set_ylabel("pompe (%)")
    axes[0].legend(loc="upper left")
    pump_axis.legend(loc="upper right")

    axes[1].plot(elapsed_s, flow, color="tab:green", label="débitmètre (ml/s)")
    axes[1].plot(elapsed_s, balance_flow, color="tab:purple", label=f"balance ({weight_flow_window_s:g} s, g/s)")
    if any("pump_rpm" in sample for sample in samples):
        # Refoulé = tr/min × cylindrée ; l'écart avec le débitmètre est le glissement.
        displaced = [float(sample.get("pump_rpm", 0.0)) * PUMP_ML_PER_TURN / 60.0 for sample in samples]
        axes[1].plot(elapsed_s, displaced, color="tab:brown", linestyle="--", label="refoulé pompe (ml/s)")
    if any(sample.get("flow_setpoint_ml_s") is not None for sample in samples):  # v4 seulement
        axes[1].plot(elapsed_s, optional_values(samples, "flow_setpoint_ml_s"), color="tab:green", linestyle=":",
                     linewidth=1.2, label="consigne de débit (ml/s)")
    axes[1].set_ylabel("débit (ml/s ou g/s)")
    if flow_derivative is not None:
        flow_derivative_axis = axes[1].twinx()
        flow_derivative_axis.plot(
            elapsed_s,
            flow_derivative,
            color="tab:brown",
            label=f"dérivée du débitmètre ({flow_derivative_samples} sample(s), ml/s²)",
        )
        flow_derivative_axis.set_ylabel("variation du débit (ml/s²)")
        axes[1].legend(loc="upper left")
        flow_derivative_axis.legend(loc="upper right")

    axes[2].plot(elapsed_s, temperature, color="tab:orange", label="chaudière NTC" if v2 else "XDB401")
    if xdb401_temperature is not None:
        axes[2].plot(elapsed_s, xdb401_temperature, color="tab:gray", alpha=0.65, label="XDB401 amont")
    if any("heating_power_pct" in sample for sample in samples):
        heating_power = [float(sample["heating_power_pct"])
                         if sample.get("heating_power_pct") is not None else float("nan")
                         for sample in samples]
        heating_axis = axes[2].twinx()
        heating_axis.step(elapsed_s, heating_power, where="post", color="tab:red", linestyle="--",
                          label="chauffage demandé")
        heating_axis.set_ylabel("chauffage (%)")
        heating_axis.set_ylim(0, 100)
        heating_axis.legend(loc="upper right")
    axes[2].legend(loc="upper left")
    axes[2].set_ylabel("température (°C)")

    axes[3].plot(elapsed_s, temperature_drop, color="tab:red", label="baisse NTC = T₀ − T")
    axes[3].fill_between(elapsed_s, 0, temperature_drop,
                         where=[value >= 0 for value in temperature_drop],
                         color="tab:red", alpha=0.18, interpolate=True)
    axes[3].fill_between(elapsed_s, 0, temperature_drop,
                         where=[value < 0 for value in temperature_drop],
                         color="tab:blue", alpha=0.12, interpolate=True)
    axes[3].axhline(0, color="#777777", linewidth=0.8)
    axes[3].set_ylabel("baisse depuis T₀ (°C)")
    axes[3].legend(loc="upper left")

    axes[4].plot(elapsed_s, weight, color="tab:purple", label="poids")
    axes[4].set_ylabel("poids (g)")
    volume_axis = axes[4].twinx()
    volume_axis.plot(elapsed_s, volume, color="tab:olive", label="volume depuis début")
    volume_axis.set_ylabel("volume (ml)")
    axes[4].set_xlabel("temps depuis SET pompe>0 (s)")
    axes[4].legend(loc="upper left")
    volume_axis.legend(loc="upper right")
    for axis in axes:
        axis.grid(True, alpha=0.25)
    return figure


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path, help="fichier JSON produit par download_hf_capture.py")
    parser.add_argument("--output", type=Path, help="fichier image de sortie (PNG, PDF, SVG…)")
    parser.add_argument("--weight-flow-window-s", type=float, default=2.0,
                        help="fenêtre centrée de dérivation du poids, en secondes (défaut : 2)")
    parser.add_argument("--flow-derivative", type=int, default=0,
                        help="distance en samples pour la dérivée du débitmètre (défaut : 0)")
    parser.add_argument("--no-show", action="store_true", help="ne pas ouvrir la fenêtre matplotlib")
    args = parser.parse_args()

    try:
        capture = validate_capture(json.loads(args.capture.read_text(encoding="utf-8")))
        figure = plot(capture, args.weight_flow_window_s, args.flow_derivative)
    except (OSError, json.JSONDecodeError, RuntimeError) as error:
        print(f"erreur: {error}", file=sys.stderr)
        return 1
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        figure.savefig(args.output, dpi=160)
        print(f"graphe écrit dans {args.output}")
    if not args.no_show:
        plt.show()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
