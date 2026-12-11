#!/usr/bin/env -S uv run
# /// script
# requires-python = ">=3.10"
# ///
"""Génère un rapport HTML interactif à partir d'une capture HF CoffeeFlow.

Le rapport contient le graphe de la capture, un résumé textuel, une chronologie
des phases et les mesures aux points clés. Il est conçu pour rester lisible
sans devoir interpréter visuellement le graphe.

Exemple :
    uv run firmware/analysis/describe_hf_capture.py captures/260927-144713.json
"""

from __future__ import annotations

import argparse
import html
import json
import math
import re
import sys
from datetime import datetime
from pathlib import Path
from typing import Any, Iterable

from analyze_hf_capture import boiler_temperature_usable, cup_weighted_temperature

PHASE_STYLE = {
    "thermal_preheat": ("chauffe", "#4a9bb5"),
    "filling": ("remplissage", "#8c6bb1"),
    "preinfusion": ("pré-infusion", "#6baed6"),
    "ramp": ("montée", "#9ecae1"),
    "infusion": ("infusion", "#fdae6b"),
    "ramp_down": ("descente", "#74c476"),
    "cooldown": ("récupération", "#bdbdbd"),
    "purge": ("purge", "#fb6a4a"),
}
MODE_LABELS = {mode: label for mode, (label, _color) in PHASE_STYLE.items()}
ORIGIN_LABELS = {"brew": "infusion", "purge": "purge"}
# Cylindrée de la MPB003 (ml par tour), pour les captures sans
# `pump_displaced_ml` : « refoulé » = tours × cylindrée, sans retirer le
# glissement. Les autres captures donnent la cylindrée du firmware qui les a
# faites (voir pump_ml_per_turn).
PUMP_ML_PER_TURN = 0.1
VALIDITY_FLAGS = {
    "pressure": (0x01, "Pression"),
    "flow": (0x02, "Débitmètre"),
    "scale": (0x04, "Balance"),
    "boiler": (0x08, "Température chaudière"),
}


def validate_capture(payload: Any) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise RuntimeError("le fichier JSON ne contient pas un objet")
    if payload.get("schema") not in ("coffeeflow.hf_capture.v1", "coffeeflow.hf_capture.v2",
                                     "coffeeflow.hf_capture.v3", "coffeeflow.hf_capture.v4") \
            or not isinstance(payload.get("samples"), list):
        raise RuntimeError("capture inconnue ou incompatible")
    return tare_at_filling(payload)


def tare_at_filling(capture: dict[str, Any]) -> dict[str, Any]:
    """Compte le poids depuis le premier échantillon du remplissage.

    Le moteur de l'écran arrête l'infusion sur le poids gagné depuis ce
    point : une infusion sans le guide part d'une balance qui n'est pas à
    zéro (1,7 g le 11/12). Avec le guide, la balance y lit moins de 0,1 g ;
    ce décalage en est retiré aussi. Une capture sans remplissage (purge)
    est rendue telle quelle.
    """
    samples = capture["samples"]
    start = next((sample for sample in samples
                  if isinstance(sample, dict) and sample.get("mode") == "filling"), None)
    if start is None or not valid(start, "scale"):
        return capture
    offset = number(start.get("weight_g"))
    if not math.isfinite(offset) or offset == 0:
        return capture
    tared = []
    for sample in samples:
        if isinstance(sample, dict):
            sample = dict(sample)
            for key in ("weight_g", "weight_mean_g"):
                value = number(sample.get(key))
                if math.isfinite(value):
                    sample[key] = value - offset
        tared.append(sample)
    return {**capture, "samples": tared}


def weight_flow_g_s(times: list[float], weight_g: list[float], window_s: float) -> list[float]:
    if window_s <= 0:
        raise RuntimeError("la fenêtre de débit balance doit être strictement positive")
    half_window_s = window_s / 2
    flow = [float("nan")] * len(times)
    left = right = 0
    for index, time_s in enumerate(times):
        while left < len(times) and times[left] < time_s - half_window_s:
            left += 1
        while right < len(times) and times[right] <= time_s + half_window_s:
            right += 1
        right_index = right - 1
        # Une mesure de poids masquée (NaN) invalide toute la fenêtre. Cela
        # évite de relier artificiellement les deux côtés d'un retrait de tasse.
        window_is_valid = all(math.isfinite(weight_g[position])
                              for position in range(left, right))
        if left < index < right_index and window_is_valid:
            elapsed_s = times[right_index] - times[left]
            if elapsed_s > 0:
                flow[index] = (weight_g[right_index] - weight_g[left]) / elapsed_s
    return flow


def number(value: Any) -> float:
    """Convertit une mesure en nombre, ou NaN si elle est absente/invalide."""
    if isinstance(value, bool):
        return float("nan")
    try:
        result = float(value)
    except (TypeError, ValueError):
        return float("nan")
    return result if math.isfinite(result) else float("nan")


def fmt(value: Any, digits: int = 2, suffix: str = "") -> str:
    value_f = number(value)
    if not math.isfinite(value_f):
        return "—"
    return f"{value_f:.{digits}f}{suffix}"


def mode_label(mode: Any) -> str:
    text = str(mode or "inconnu")
    return MODE_LABELS.get(text, text.replace("_", " "))


def valid(sample: dict[str, Any], signal: str) -> bool:
    if signal == "boiler":
        if "boiler_temperature_valid" in sample:
            return boiler_temperature_usable(sample)
        if "temperature_c" in sample:  # schéma v1 : XDB401, sans bit chaudière dédié
            return math.isfinite(number(sample.get("temperature_c")))
    bit, _label = VALIDITY_FLAGS[signal]
    try:
        return bool(int(sample.get("flags", 0)) & bit)
    except (TypeError, ValueError):
        return False


def pressure_fmt(sample: dict[str, Any], digits: int = 2) -> str:
    return fmt(sample.get("pressure_bar"), digits) if valid(sample, "pressure") else "invalide"


def heater_state(sample: dict[str, Any]) -> bool | None:
    if isinstance(sample.get("heater_on"), bool):
        return sample["heater_on"]
    # Les nouvelles captures du schéma v2 dupliquent l'état dans le bit 4.
    # Ne pas interpréter ce bit absent dans les anciennes captures comme OFF.
    return None


def heater_fmt(sample: dict[str, Any]) -> str:
    state = heater_state(sample)
    return "ON" if state is True else "OFF" if state is False else "—"


def has_scace(samples: list[dict[str, Any]]) -> bool:
    return any(sample.get("scace_temperature_c") is not None for sample in samples)


def has_weight(samples: list[dict[str, Any]]) -> bool:
    return any(valid(sample, "scale") and number(sample.get("weight_g")) >= 0
               for sample in samples)


def report_weight_series(samples: list[dict[str, Any]]) -> list[float]:
    """Masque les poids négatifs et la suite d'un cooldown perturbé."""
    result: list[float] = []
    cooldown_disturbed = False
    for sample in samples:
        value = number(sample.get("weight_g"))
        if sample.get("mode") == "cooldown" and value < 0:
            cooldown_disturbed = True
        if (not valid(sample, "scale") or value < 0 or
                (sample.get("mode") == "cooldown" and cooldown_disturbed)):
            result.append(float("nan"))
        else:
            result.append(value)
    return result


def cup_flow_series(samples: list[dict[str, Any]], window_s: float,
                    cooldown_window_s: float = 0.0) -> list[float]:
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    stop_index = first_pump_stop(samples) if cooldown_window_s > 0 else None
    stop_s = times[stop_index] if stop_index is not None else float("inf")
    # Le débit tasse n'est défini que pendant le cycle hydraulique. Les poids
    # négatifs signalent notamment une tasse retirée et sont exclus du rapport,
    # sans modifier la capture brute.
    weights = [number(sample.get("weight_g"))
               if valid(sample, "scale") and number(sample.get("weight_g")) >= 0 and
               (sample.get("mode") != "cooldown" or
                (times[index] <= stop_s + cooldown_window_s and times[index] >= stop_s))
               else float("nan")
               for index, sample in enumerate(samples)]
    if not has_weight(samples):
        return [float("nan")] * len(samples)
    return weight_flow_g_s(times, weights, window_s)


def drip_truncated(cup_flows: list[float], stop_index: int | None) -> list[float]:
    """Prolonge le débit tasse après l'arrêt de la pompe jusqu'à son premier
    retour à 0 (dernières gouttes), puis le masque. Une tasse retirée fait
    passer le débit sous 0, ou le rend indéfini avec le poids négatif."""
    if stop_index is None:
        return cup_flows
    result = list(cup_flows)
    for index in range(stop_index, len(result)):
        value = result[index]
        if not math.isfinite(value) or value <= 0:
            result[index] = 0.0 if math.isfinite(value) else float("nan")
            result[index + 1:] = [float("nan")] * (len(result) - index - 1)
            break
    return result


SHOT_MODES = {"thermal_preheat": "preheat", "filling": "filling", "preinfusion": "preinfusion",
              "ramp": "ramp", "infusion": "infusion", "ramp_down": "infusion", "rampdown": "infusion", "cooldown": "cooldown"}
SHOT_SEGMENTS = ("preheat", "filling", "preinfusion", "ramp", "infusion", "drip")
# Captures v4 : `mode` suit le `kind` de la phase (`infusion` = `brew`) et chaque
# échantillon porte `phase_index`. L'infusion couvre les phases `ramp` et `brew`.
PHASED_INFUSION = ("ramp", "infusion")


def is_phased(samples: list[dict[str, Any]]) -> bool:
    """Vrai pour les échantillons v4, qui portent tous `phase_index` (null hors phases)."""
    return bool(samples) and "phase_index" in samples[0]


def infusion_indices(samples: list[dict[str, Any]]) -> list[int]:
    """Échantillons d'infusion.

    Avant v4 : tous ceux en mode infusion. En v4 : de la première phase `brew`
    (à défaut `ramp`) jusqu'à l'arrêt de la pompe.
    """
    if not is_phased(samples):
        return [index for index, sample in enumerate(samples)
                if SHOT_MODES.get(str(sample.get("mode"))) == "infusion"]
    start_mode = "infusion" if any(sample.get("mode") == "infusion" for sample in samples) else "ramp"
    first = next((index for index, sample in enumerate(samples) if sample.get("mode") == start_mode), None)
    if first is None:
        return []
    indices = []
    for index in range(first, len(samples)):
        if samples[index].get("mode") not in PHASED_INFUSION:
            break
        indices.append(index)
    return indices


def shot_summary(samples: list[dict[str, Any]], target_pressure_bar: float = 9.0) -> dict[str, Any]:
    """Résumé d'infusion, mêmes définitions que core/shot_summary.h (écran).

    Infusion : de consigne − 1 bar à l'arrêt de la pompe, sinon toute la phase
    d'infusion. Poids relatif au premier échantillon. Débit en tasse sur les
    2 dernières secondes. Gouttes : jusqu'au premier débit en tasse nul ou
    inconnu après l'arrêt. Moyenne en tasse : NTC pondérée par le poids
    (maximum courant) jusqu'à l'arrêt. Températures extrêmes : pompe en marche.
    """
    nan = float("nan")
    phased = is_phased(samples)
    begin_mode = "infusion" if any(sample.get("mode") == "infusion" for sample in samples) else "ramp"
    start = {name: nan for name in SHOT_SEGMENTS}
    end = {name: nan for name in SHOT_SEGMENTS}
    current = None
    pump_start = pump_stop = nan
    threshold = target_pressure_bar - 1.0
    pressure_t = pressure_w = pressure_v = nan
    infusion_t = infusion_w = infusion_v = nan
    last_w = nan
    last_v = 0.0
    origin = nan
    window: list[tuple[float, float]] = []
    weight_max = weighted = weight_sum = 0.0
    last_temperature = nan
    result = {"cup_weight_g": nan, "drip_gain_g": 0.0, "drip_done": False, "cup_mean_c": nan,
              "start_temperature_c": nan, "min_temperature_c": nan, "max_temperature_c": nan,
              "infusion_s": nan, "infusion_cup_g_s": nan, "infusion_ml_s": nan}
    stop_weight = nan
    flows_frozen = False
    elapsed = 0.0

    def open_segment(name: str, t: float) -> None:
        nonlocal current
        if name == current:
            return
        if current is not None:
            end[current] = t
        current = name
        start[name] = t

    for sample in samples:
        t = number(sample.get("t_ms")) / 1000
        elapsed = t
        pump_on = number(sample.get("pump_pct_reported")) > 0
        if pump_on and not math.isfinite(pump_start):
            pump_start = t
        running = math.isfinite(pump_start) and not math.isfinite(pump_stop)
        if not pump_on and running:
            pump_stop = t
        running = math.isfinite(pump_start) and not math.isfinite(pump_stop)
        weight = nan
        if valid(sample, "scale") and math.isfinite(number(sample.get("weight_g"))):
            if not math.isfinite(origin):
                origin = number(sample.get("weight_g"))
            weight = number(sample.get("weight_g")) - origin
        window.append((t, weight))
        window = window[-32:]
        rate = nan
        if len(window) >= 2 and math.isfinite(window[-1][1]) and window[-1][1] >= 0:
            for past_t, past_w in reversed(window[:-1]):
                if not math.isfinite(past_w) or past_w < 0:
                    break
                if t - past_t >= 2.0 - 1e-3:
                    rate = (window[-1][1] - past_w) / (t - past_t)
                    break
        temperature = number(sample.get("boiler_temperature_c", sample.get("temperature_c")))
        if valid(sample, "boiler") and math.isfinite(temperature):
            if not math.isfinite(result["start_temperature_c"]):
                result["start_temperature_c"] = temperature
            if running:
                low, high = result["min_temperature_c"], result["max_temperature_c"]
                result["min_temperature_c"] = temperature if not math.isfinite(low) else min(low, temperature)
                result["max_temperature_c"] = temperature if not math.isfinite(high) else max(high, temperature)
                if math.isfinite(weight) and weight > weight_max:
                    previous = last_temperature if math.isfinite(last_temperature) else temperature
                    weighted += (weight - weight_max) * (previous + temperature) / 2
                    weight_sum += weight - weight_max
                    weight_max = weight
                    if weight_sum > 0.5:
                        result["cup_mean_c"] = weighted / weight_sum
            last_temperature = temperature
        mode = SHOT_MODES.get(str(sample.get("mode")), "other")
        pressure = number(sample.get("pressure_bar"))
        raw_mode = str(sample.get("mode"))
        if phased and raw_mode in PHASED_INFUSION:
            # Temps d'infusion depuis le début de la première phase `brew`
            # (à défaut `ramp`), sans seuil de pression.
            if raw_mode == begin_mode and not math.isfinite(infusion_t):
                infusion_t, infusion_w, infusion_v = t, weight, number(sample.get("volume_ml"))
                pressure_t, pressure_w, pressure_v = infusion_t, infusion_w, infusion_v
            open_segment(raw_mode, t)
            if math.isfinite(infusion_t):
                last_v = number(sample.get("volume_ml"))
                if math.isfinite(weight):
                    last_w = weight
        elif mode in ("preheat", "filling", "preinfusion"):
            open_segment(mode, t)
        elif mode == "infusion":
            if not math.isfinite(infusion_t):
                infusion_t, infusion_w, infusion_v = t, weight, number(sample.get("volume_ml"))
            if not math.isfinite(pressure_t) and valid(sample, "pressure") and pressure >= threshold:
                pressure_t, pressure_w, pressure_v = t, weight, number(sample.get("volume_ml"))
            open_segment("infusion" if math.isfinite(pressure_t) else "ramp", t)
            last_v = number(sample.get("volume_ml"))
            if math.isfinite(weight):
                last_w = weight
        elif mode == "cooldown" and not result["drip_done"]:
            open_segment("drip", t)
        if current is not None and not result["drip_done"]:
            end[current] = t
        if (math.isfinite(pump_stop) and not math.isfinite(pressure_t) and math.isfinite(start["ramp"])
                and not math.isfinite(start["infusion"])):
            start["infusion"], end["infusion"] = start["ramp"], end["ramp"]
            start["ramp"] = end["ramp"] = nan
        if not result["drip_done"]:
            if math.isfinite(weight) and weight >= 0:
                result["cup_weight_g"] = weight
            if math.isfinite(pump_stop):
                if not math.isfinite(stop_weight):
                    stop_weight = result["cup_weight_g"]
                if math.isfinite(result["cup_weight_g"]) and math.isfinite(stop_weight):
                    result["drip_gain_g"] = max(0.0, result["cup_weight_g"] - stop_weight)
                if t > pump_stop and (not math.isfinite(rate) or rate <= 0):
                    result["drip_done"] = True
                    if math.isfinite(start["drip"]):
                        end["drip"] = t
        reached = math.isfinite(pressure_t)
        begin = pressure_t if reached else infusion_t
        if math.isfinite(begin) and (reached or math.isfinite(pump_stop)):
            finish = pump_stop if math.isfinite(pump_stop) else t
            duration = max(0.0, finish - begin)
            result["infusion_s"] = duration
            if duration >= 1.0 and not flows_frozen:
                begin_w = pressure_w if reached else infusion_w
                begin_v = pressure_v if reached else infusion_v
                if math.isfinite(begin_w) and math.isfinite(last_w):
                    result["infusion_cup_g_s"] = (last_w - begin_w) / duration
                if math.isfinite(begin_v):
                    result["infusion_ml_s"] = (last_v - begin_v) / duration
                flows_frozen = math.isfinite(pump_stop)
    result.update(segments={name: (start[name], end[name]) for name in SHOT_SEGMENTS},
                  phased=phased, pump_start_s=pump_start, pump_stop_s=pump_stop, elapsed_s=elapsed,
                  total_s=pump_stop if math.isfinite(pump_stop) else elapsed)
    return result


def shot_cards(shot: dict[str, Any], target_pressure_bar: float) -> list[str]:
    """Les six tuiles de l'écran d'infusion, dans le même ordre."""
    pump = (shot["total_s"] - shot["pump_start_s"]) if math.isfinite(shot["pump_start_s"]) else float("nan")
    drop = shot["start_temperature_c"] - shot["min_temperature_c"]
    return [
        metric_card("Poids", f"{fmt(shot['cup_weight_g'], 1)} g", f"dont {fmt(shot['drip_gain_g'], 1)} g de gouttes"),
        metric_card("Temps infusion", f"{fmt(shot['infusion_s'], 1)} s",
                    "depuis la phase d'infusion" if shot.get("phased") else f"depuis {target_pressure_bar - 1:g} bar"),
        metric_card("Moyenne en tasse", f"{fmt(shot['cup_mean_c'])} °C", "NTC pondérée par la tasse"),
        metric_card("Temps total", f"{fmt(shot['total_s'], 1)} s", f"pompe {fmt(pump, 1)} s"),
        metric_card("Débit infusion", f"{fmt(shot['infusion_cup_g_s'])} g/s", f"{fmt(shot['infusion_ml_s'])} ml/s débitmètre"),
        metric_card("Baisse thermique", f"-{fmt(max(0.0, drop))} °C" if math.isfinite(drop) else "—",
                    f"{fmt(shot['min_temperature_c'], 1)}–{fmt(shot['max_temperature_c'], 1)} °C, pompe en marche"),
    ]


def pump_ml_per_turn(samples: list[dict[str, Any]]) -> float:
    """Cylindrée utilisée par le firmware de la capture, en ml par tour.

    `pump_displaced_ml` cumule tours × cylindrée du firmware (0,1 ml pour la
    MPB003, 0,36 pour la MPB015) ; les tours viennent de l'intégrale de
    `pump_rpm`. Sans ce champ, ou pompe presque arrêtée, la cylindrée de la
    MPB003.
    """
    turns = 0.0
    for before, after in zip(samples, samples[1:]):
        rpm = number(before.get("pump_rpm"))
        if math.isfinite(rpm):
            turns += rpm * (number(after.get("t_ms")) - number(before.get("t_ms"))) / 60_000
    displaced = [number(sample.get("pump_displaced_ml")) for sample in samples]
    displaced = [value for value in displaced if math.isfinite(value)]
    if turns < 20 or len(displaced) < 2:
        return PUMP_ML_PER_TURN
    return (max(displaced) - min(displaced)) / turns


def puck_resistance(samples: list[dict[str, Any]], target_pressure_bar: float = 9.0,
                    settle_s: float = 2.0) -> dict[str, float] | None:
    """Résistance de la galette au plateau, en bar·s/g.

    Plateau : du premier échantillon d'infusion à consigne − 1 bar (en v4, du
    début de la première phase `brew`), plus settle_s pour laisser passer la montée, au dernier échantillon d'infusion
    avant l'arrêt de la pompe. Résistance = pression moyenne / débit en tasse,
    le débit étant le poids gagné sur le plateau divisé par sa durée. La valeur
    ne dépend pas de la dose ; à mouture égale, elle croît comme l'épaisseur de
    la galette, donc comme la dose.
    """
    infusion = infusion_indices(samples)
    if not infusion:
        return None
    infusion_set = set(infusion)
    first = infusion[0]
    last = next((index - 1 for index in range(first, len(samples)) if index not in infusion_set),
                len(samples) - 1)
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    threshold = target_pressure_bar - 1.0
    # En v4, le plateau part du début de la première phase `brew`, sans seuil.
    reached = first if is_phased(samples) else next(
        (index for index in range(first, last + 1)
         if valid(samples[index], "pressure")
         and number(samples[index].get("pressure_bar")) >= threshold), None)
    if reached is None:
        return None
    start = next((index for index in range(reached, last + 1)
                  if times[index] >= times[reached] + settle_s - 1e-3), None)
    if start is None or times[last] - times[start] < 1.0:
        return None
    window = samples[start:last + 1]
    pressures = [number(sample.get("pressure_bar")) for sample in window if valid(sample, "pressure")]
    pressures = [value for value in pressures if math.isfinite(value)]
    begin_w, end_w = number(samples[start].get("weight_g")), number(samples[last].get("weight_g"))
    if (not pressures or not valid(samples[start], "scale") or not valid(samples[last], "scale")
            or not math.isfinite(begin_w) or not math.isfinite(end_w)):
        return None
    duration = times[last] - times[start]
    cup_g_s = (end_w - begin_w) / duration
    if cup_g_s <= 0:
        return None
    pressure = sum(pressures) / len(pressures)
    spread = math.sqrt(sum((value - pressure) ** 2 for value in pressures) / len(pressures))
    pumps = [number(sample.get("pump_pct_reported")) for sample in window]
    # Les captures antérieures à la pompe à engrenage n'ont pas `pump_rpm`.
    rpms = [number(sample.get("pump_rpm")) for sample in window]
    rpms = [value for value in rpms if math.isfinite(value)]
    pump_rpm = sum(rpms) / len(rpms) if rpms else float("nan")
    displaced_ml_s = pump_rpm * pump_ml_per_turn(samples) / 60
    digmesa_ml_s = (number(samples[last].get("volume_ml")) - number(samples[start].get("volume_ml"))) / duration
    return {"start_s": times[start], "end_s": times[last], "pressure_bar": pressure,
            "pressure_sd_bar": spread, "cup_g_s": cup_g_s,
            "ml_s": digmesa_ml_s,
            "pump_rpm": pump_rpm, "pump_displaced_ml_s": displaced_ml_s,
            # Écart entre le refoulé et le Digmesa : c'est le glissement de la pompe.
            "slip_ml_s": displaced_ml_s - digmesa_ml_s,
            "pump_min_pct": min(pumps), "pump_max_pct": max(pumps),
            "resistance_bar_s_g": pressure / cup_g_s}


def resistance_course(samples: list[dict[str, Any]], target_pressure_bar: float = 9.0,
                      settle_s: float = 2.0, window_s: float = 2.0) -> dict[str, float] | None:
    """Évolution de la résistance de la galette sur le plateau, en bar·s/g.

    Même plateau que puck_resistance. Sur chaque fenêtre glissante de
    window_s, résistance = pression moyenne / (poids gagné / durée). Une
    galette qui se dégrade (passages préférentiels) perd de la résistance
    pendant que la régulation au débit garde le débit en tasse : la baisse
    se lit ici plutôt que dans le débit. Rapporte le maximum et son instant
    (milieu de fenêtre), la première et la dernière fenêtre, et la perte
    entre le maximum et la dernière fenêtre.
    """
    plateau = puck_resistance(samples, target_pressure_bar, settle_s)
    if plateau is None:
        return None
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    indices = [index for index, time_s in enumerate(times)
               if plateau["start_s"] - 1e-6 <= time_s <= plateau["end_s"] + 1e-6]
    points: list[tuple[float, float]] = []
    for position, begin in enumerate(indices):
        end = next((index for index in indices[position:] if times[index] >= times[begin] + window_s - 1e-6), None)
        if end is None:
            break
        if not (valid(samples[begin], "scale") and valid(samples[end], "scale")):
            continue
        gained = number(samples[end].get("weight_g")) - number(samples[begin].get("weight_g"))
        pressures = [number(samples[index].get("pressure_bar")) for index in range(begin, end + 1)
                     if valid(samples[index], "pressure")]
        pressures = [value for value in pressures if math.isfinite(value)]
        if not pressures or not math.isfinite(gained) or gained <= 0:
            continue
        duration = times[end] - times[begin]
        points.append(((times[begin] + times[end]) / 2,
                       sum(pressures) / len(pressures) / (gained / duration)))
    if not points:
        return None
    peak_s, peak = max(points, key=lambda point: point[1])
    return {"max_bar_s_g": peak, "max_t_s": peak_s,
            "first_bar_s_g": points[0][1], "last_bar_s_g": points[-1][1],
            "loss_pct": (1 - points[-1][1] / peak) * 100, "window_s": window_s}


def time_above_s(samples: list[dict[str, Any]], first: int | None, stop: int | None,
                 threshold_bar: float) -> float:
    """Temps passé à pression ≥ seuil, du début de l'infusion à l'arrêt de la pompe."""
    if first is None or stop is None:
        return float("nan")
    total = 0.0
    for index in range(first, stop):
        sample = samples[index]
        if valid(sample, "pressure") and number(sample.get("pressure_bar")) >= threshold_bar:
            total += (number(samples[index + 1].get("t_ms")) - number(sample.get("t_ms"))) / 1000
    return total


def scaled_resistance(resistance: float, dose_g: float | None, reference_g: float | None) -> float | None:
    """Résistance ramenée à la dose de référence, proportionnelle à la dose."""
    if not dose_g or not reference_g or dose_g <= 0 or reference_g <= 0:
        return None
    return resistance * reference_g / dose_g


def is_v4(capture: dict[str, Any]) -> bool:
    return capture.get("schema") == "coffeeflow.hf_capture.v4"


def profile_phases(capture: dict[str, Any]) -> list[dict[str, Any]]:
    """Phases du profil embarqué (capture v4), vide sinon."""
    profile = capture.get("profile")
    phases = profile.get("phases") if isinstance(profile, dict) else None
    return [phase for phase in phases if isinstance(phase, dict)] if isinstance(phases, list) else []


def resolve_target_pressure(capture: dict[str, Any], explicit: float | None) -> float:
    """Pression cible de la recette, dont dérive le seuil consigne − 1 bar.

    Une valeur donnée l'emporte. En v4 : consigne de pression de la première
    phase `brew` (à défaut `ramp`) du profil, sinon la plus haute
    `pressure_setpoint_bar` de l'infusion. Avant v4 et sans rien d'autre : 9 bar.
    """
    if explicit is not None:
        return explicit
    if is_v4(capture):
        phases = profile_phases(capture)
        for kind in ("brew", "ramp"):
            phase = next((item for item in phases if item.get("kind") == kind), None)
            if phase is None:
                continue
            pump = phase.get("pump") if isinstance(phase.get("pump"), dict) else {}
            value = number(pump.get("pressure_bar")) if pump.get("control") == "pressure" else float("nan")
            if math.isfinite(value) and value > 0:
                return value
            break
        samples = capture["samples"]
        setpoints = [number(samples[index].get("pressure_setpoint_bar")) for index in infusion_indices(samples)]
        setpoints = [value for value in setpoints if math.isfinite(value) and value > 0]
        if setpoints:
            return max(setpoints)
    return 9.0


def exit_text(exit_: dict[str, Any]) -> str:
    return f"{exit_.get('measure')} {exit_.get('op')} {fmt(exit_.get('value'), 2).rstrip('0').rstrip('.')}"


def phase_end_reason(capture: dict[str, Any], phase: dict[str, Any], samples: list[dict[str, Any]],
                     weights: list[float], first: int, last: int, end: int, is_last: bool) -> str:
    """Raison de fin d'une phase, déduite des mesures à sa fin ; « — » si elle ne l'est pas.

    Une condition de sortie est tenue si une de ses deux dernières lectures
    (dernier échantillon de la phase, premier de la suivante) la satisfait. Sans
    condition tenue, la durée du profil explique la fin. Pour la dernière
    phase, l'arrêt anticipe le poids cible de `stop_lead_g`.
    """
    profile = capture["profile"]
    dose = number(profile.get("dose_g"))
    lead = number(profile.get("stop_lead_g"))
    lead = lead if math.isfinite(lead) and is_last else 0.0
    origin_w = next((value for value in weights if math.isfinite(value)), float("nan"))
    start_ml = number(samples[first].get("volume_ml"))
    for exit_ in phase.get("exits", []):
        value = number(exit_.get("value"))
        greater = exit_.get("op") == ">="
        for index in (last, end):
            sample = samples[index]
            measure = exit_.get("measure")
            if measure == "pressure":
                measured = number(sample.get("pressure_bar")) if valid(sample, "pressure") else float("nan")
                slack = 0.0
            elif measure == "flow":
                cup = number(sample.get("cup_flow_g_s"))
                measured = cup if phase.get("kind") in ("ramp", "brew") and math.isfinite(cup) \
                    else number(sample.get("flow_ml_s"))
                slack = 0.0
            elif measure == "pumped":
                measured, slack = number(sample.get("volume_ml")) - start_ml, 0.0
            elif measure == "weight":
                measured, slack = weights[index] - origin_w, lead
            elif measure == "ratio" and math.isfinite(dose) and dose > 0:
                measured, slack = (weights[index] - origin_w) / dose, lead / dose if math.isfinite(lead) else 0.0
            else:
                continue
            if math.isfinite(measured) and (measured + slack >= value if greater else measured <= value):
                return exit_text(exit_) + (" (anticipation)" if slack and measured < value else "")
    duration = number(phase.get("duration_s"))
    elapsed = number(samples[end].get("t_ms")) / 1000 - number(samples[first].get("t_ms")) / 1000
    if math.isfinite(duration) and elapsed >= duration - 0.15:
        return f"durée {fmt(duration, 1)} s"
    return "—"


def profile_phase_rows(capture: dict[str, Any]) -> list[dict[str, Any]]:
    """Une ligne par phase du profil (capture v4) : durée, volume pompé, pression de fin, raison de fin.

    Durée et volume vont jusqu'au premier échantillon qui suit la phase, comme
    la chronologie des phases ; la pression est celle du dernier échantillon. Une phase jamais atteinte n'a ni durée ni mesure.
    """
    phases = profile_phases(capture)
    samples: list[dict[str, Any]] = capture["samples"]
    nan = float("nan")
    weights = report_weight_series(samples)
    rows = []
    for number_, phase in enumerate(phases):
        indices = [index for index, sample in enumerate(samples) if sample.get("phase_index") == number_]
        row = {"index": number_, "name": str(phase.get("name", "")), "kind": str(phase.get("kind", "")),
               "duration_s": nan, "volume_ml": nan, "pressure_end_bar": nan, "reason": "non atteinte"}
        if indices:
            first, last = indices[0], indices[-1]
            end = min(last + 1, len(samples) - 1)
            row["duration_s"] = (number(samples[end].get("t_ms")) - number(samples[first].get("t_ms"))) / 1000
            row["volume_ml"] = number(samples[end].get("volume_ml")) - number(samples[first].get("volume_ml"))
            # Pression du dernier échantillon de la phase : après l'arrêt de la
            # pompe, le suivant est déjà retombé.
            if valid(samples[last], "pressure"):
                row["pressure_end_bar"] = number(samples[last].get("pressure_bar"))
            row["reason"] = phase_end_reason(capture, phase, samples, weights, first, last, end,
                                             number_ == len(phases) - 1)
        rows.append(row)
    return rows


def profile_dose_g(capture: dict[str, Any]) -> float | None:
    profile = capture.get("profile")
    dose = number(profile.get("dose_g")) if isinstance(profile, dict) else float("nan")
    return dose if math.isfinite(dose) and dose > 0 else None


def resistance_text(plateau: dict[str, float], dose_g: float | None, reference_g: float | None) -> str:
    text = (f"{plateau['resistance_bar_s_g']:.2f} bar·s/g ({plateau['pressure_bar']:.2f} ± "
            f"{plateau['pressure_sd_bar']:.2f} bar, {plateau['cup_g_s']:.2f} g/s, {plateau['ml_s']:.2f} ml/s, "
            f"pompe {plateau['pump_min_pct']:.0f}–{plateau['pump_max_pct']:.0f} %, "
            f"{plateau['start_s']:.2f}–{plateau['end_s']:.2f} s)")
    if math.isfinite(plateau.get("pump_rpm", float("nan"))):
        text += (f", pompe {plateau['pump_rpm']:.0f} tr/min = {plateau['pump_displaced_ml_s']:.2f} ml/s refoulés, "
                 f"glissement {plateau['slip_ml_s']:.2f} ml/s")
    scaled = scaled_resistance(plateau["resistance_bar_s_g"], dose_g, reference_g)
    if scaled is not None:
        text += f", ≈ {scaled:.2f} ramené à {reference_g:g} g pour {dose_g:g} g pesés"
    return text


def resistance_card(plateau: dict[str, float] | None, target_pressure_bar: float,
                    dose_g: float | None, reference_g: float | None, phased: bool = False) -> str:
    if plateau is None:
        return metric_card("Résistance au plateau", "—",
                           "pas de plateau mesurable" if phased
                           else f"pas de plateau mesurable après {target_pressure_bar - 1:g} bar")
    detail = (f"{fmt(plateau['pressure_bar'])} ± {fmt(plateau['pressure_sd_bar'])} bar / "
              f"{fmt(plateau['cup_g_s'])} g/s, {plateau['start_s']:.1f}–{plateau['end_s']:.1f} s")
    scaled = scaled_resistance(plateau["resistance_bar_s_g"], dose_g, reference_g)
    if scaled is not None:
        detail += f" ; ≈ {fmt(scaled)} ramené à {reference_g:g} g"
    return metric_card("Résistance au plateau", f"{fmt(plateau['resistance_bar_s_g'])} bar·s/g", detail)


def capture_duration_s(capture: dict[str, Any]) -> float:
    started = number(capture.get("started_at_us"))
    ended = number(capture.get("ended_at_us"))
    if math.isfinite(started) and math.isfinite(ended) and ended >= started:
        return (ended - started) / 1_000_000
    samples = capture["samples"]
    return number(samples[-1].get("t_ms")) / 1000 if samples else 0.0


def capture_datetime(capture: dict[str, Any], source: Path) -> datetime | None:
    unix_s = number(capture.get("started_at_unix_s"))
    if math.isfinite(unix_s) and unix_s > 0:
        return datetime.fromtimestamp(unix_s).astimezone()
    match = re.fullmatch(r"(\d{6})-(\d{6})", source.stem)
    if match:
        try:
            return datetime.strptime("".join(match.groups()), "%y%m%d%H%M%S").astimezone()
        except ValueError:
            pass
    return None


def first_pump_stop(samples: list[dict[str, Any]]) -> int | None:
    was_running = False
    for index, sample in enumerate(samples):
        pump = number(sample.get("pump_pct_reported"))
        if was_running and pump == 0:
            return index
        was_running = was_running or pump > 0
    return None


def closest_index(samples: list[dict[str, Any]], target_ms: float) -> int:
    return min(range(len(samples)), key=lambda index: abs(number(samples[index].get("t_ms")) - target_ms))


def transition_indices(samples: list[dict[str, Any]]) -> list[int]:
    return [index for index in range(1, len(samples))
            if samples[index].get("mode") != samples[index - 1].get("mode")]


def invalid_ranges(samples: list[dict[str, Any]], signal: str,
                   duration_s: float) -> list[tuple[float, float]]:
    """Regroupe les échantillons invalides en intervalles temporels."""
    ranges: list[tuple[float, float]] = []
    start_s: float | None = None
    for sample in samples:
        time_s = number(sample.get("t_ms")) / 1000
        if time_s >= duration_s:
            if start_s is not None:
                ranges.append((start_s, duration_s))
            return ranges
        if not valid(sample, signal) and start_s is None:
            start_s = time_s
        if valid(sample, signal) and start_s is not None:
            ranges.append((start_s, time_s))
            start_s = None
    if start_s is not None:
        ranges.append((start_s, duration_s))
    return ranges


def invalid_duration_s(samples: list[dict[str, Any]], signal: str, duration_s: float) -> float:
    return sum(end_s - start_s for start_s, end_s in invalid_ranges(samples, signal, duration_s))


def key_points(samples: list[dict[str, Any]]) -> list[tuple[int, str, bool]]:
    """Retourne début, repère 1 s et premier sample de chaque nouveau mode."""
    events: dict[int, list[str]] = {0: ["Début de capture"]}
    one_second = closest_index(samples, 1000)
    events.setdefault(one_second, []).append("Repère t = 1 s")
    transitions = set(transition_indices(samples))
    for index in transitions:
        before = mode_label(samples[index - 1].get("mode"))
        after = mode_label(samples[index].get("mode"))
        events.setdefault(index, []).append(f"Transition {before} → {after}")
    return [(index, " · ".join(labels), index in transitions)
            for index, labels in sorted(events.items())]


def extrema(samples: list[dict[str, Any]], field: str, maximum: bool = True,
            signal: str | None = None) -> tuple[float, float] | None:
    candidates = [(number(sample.get(field)), number(sample.get("t_ms")) / 1000) for sample in samples
                  if signal is None or valid(sample, signal)]
    candidates = [(value, time_s) for value, time_s in candidates
                  if math.isfinite(value) and math.isfinite(time_s)]
    if not candidates:
        return None
    return (max if maximum else min)(candidates, key=lambda item: item[0])


def phase_ranges(samples: list[dict[str, Any]], duration_s: float) -> list[tuple[int, int, float, float, str]]:
    transitions = transition_indices(samples)
    starts = [0, *transitions]
    ends = [index - 1 for index in transitions] + [len(samples) - 1]
    ranges = []
    for position, (start, end) in enumerate(zip(starts, ends)):
        start_s = number(samples[start].get("t_ms")) / 1000
        end_s = (number(samples[starts[position + 1]].get("t_ms")) / 1000
                 if position + 1 < len(starts) else duration_s)
        ranges.append((start, end, start_s, end_s, str(samples[start].get("mode", ""))))
    return ranges


def delta(before: dict[str, Any], after: dict[str, Any], field: str) -> float:
    return number(after.get(field)) - number(before.get(field))


def phase_table(samples: list[dict[str, Any]], duration_s: float) -> str:
    rows = []
    for start, end, start_s, end_s, mode in phase_ranges(samples, duration_s):
        first, last = samples[start], samples[end]
        pressure_values = [number(sample.get("pressure_bar")) for sample in samples[start:end + 1]
                           if valid(sample, "pressure")]
        pressure_values = [value for value in pressure_values if math.isfinite(value)]
        max_pressure = max(pressure_values) if pressure_values else float("nan")
        weight_cell = ("ignoré pendant le cooldown"
                       if mode == "cooldown"
                       else f"{fmt(first.get('weight_g'), 1)} → {fmt(last.get('weight_g'), 1)} g"
                            f"<br><small>Δ {fmt(delta(first, last, 'weight_g'), 1)} g</small>")
        rows.append(f"""
          <tr class="{'cooldown' if mode == 'cooldown' else ''}">
            <th scope="row">{html.escape(mode_label(mode))}</th>
            <td>{start_s:.2f}–{end_s:.2f} s</td>
            <td>{end_s - start_s:.2f} s</td>
            <td>{pressure_fmt(first)} → {pressure_fmt(last)} bar<br><small>max. valide {fmt(max_pressure)} bar</small></td>
            <td>{weight_cell}</td>
            <td>{fmt(first.get('volume_ml'), 1)} → {fmt(last.get('volume_ml'), 1)} ml<br><small>Δ {fmt(delta(first, last, 'volume_ml'), 1)} ml</small></td>
            <td>{fmt(first.get('boiler_temperature_c', first.get('temperature_c')))} → {fmt(last.get('boiler_temperature_c', last.get('temperature_c')))} °C</td>
          </tr>""")
    return "\n".join(rows)


HEATER_W = 1200.0


def phase_energy(samples: list[dict[str, Any]], start: int, end: int, end_s: float) -> tuple[float, float]:
    """Commande intégrée (%·s) et énergie SSR (kJ) d'une phase, chaque mesure tenue jusqu'à la suivante."""
    command_pct_s = 0.0
    ssr_kj = 0.0 if any(heater_state(sample) is not None for sample in samples[start:end + 1]) else float("nan")
    for index in range(start, end + 1):
        next_s = number(samples[index + 1].get("t_ms")) / 1000 if index + 1 < len(samples) else end_s
        dt = next_s - number(samples[index].get("t_ms")) / 1000
        power = number(samples[index].get("heating_power_pct"))
        if math.isfinite(power) and dt > 0:
            command_pct_s += power * dt
        if heater_state(samples[index]) is True and dt > 0:
            ssr_kj += HEATER_W * dt / 1000
    return command_pct_s, ssr_kj


def text_phase_table(samples: list[dict[str, Any]], duration_s: float) -> str:
    """Table texte par phase, pour lire une capture sans ouvrir le rapport HTML."""
    header = ("phase            début    durée   ΔV ml  débit ml/s  P bar début→fin (max)   Δpoids g  "
              "NTC °C début→fin (min)   cmd %·s  cmd kJ  SSR kJ")
    lines = [header]
    for start, end, start_s, end_s, mode in phase_ranges(samples, duration_s):
        # Les mesures de fin sont celles du premier échantillon de la phase suivante.
        last = samples[min(end + 1, len(samples) - 1)]
        first = samples[start]
        span = samples[start:end + 2]
        pressures = [number(s.get("pressure_bar")) for s in span if valid(s, "pressure")]
        pressures = [p for p in pressures if math.isfinite(p)]
        temps = [number(s.get("boiler_temperature_c")) for s in span]
        temps = [t for t in temps if math.isfinite(t)]
        volume = delta(first, last, "volume_ml")
        duration = end_s - start_s
        command, ssr = phase_energy(samples, start, end, end_s)
        weight = "—" if mode == "cooldown" else fmt(delta(first, last, "weight_g"), 1)
        lines.append(
            f"{mode_label(mode):<15} {start_s:6.2f}  {duration:6.2f}  {fmt(volume, 1):>6}  "
            f"{fmt(volume / duration if duration > 0 else float('nan'), 2):>10}  "
            f"{pressure_fmt(first):>5}→{pressure_fmt(last):<5} ({fmt(max(pressures) if pressures else None):>5})  "
            f"   {weight:>7}  "
            f"{fmt(first.get('boiler_temperature_c')):>6}→{fmt(last.get('boiler_temperature_c')):<6} "
            f"({fmt(min(temps) if temps else None):>6})  {command:7.0f}  {command * 12 / 1000:6.2f}  {fmt(ssr):>6}")
    return "\n".join(lines)


def text_events(samples: list[dict[str, Any]]) -> str:
    """Repères hydrauliques comptés depuis le début du remplissage."""
    fill = next((s for s in samples if s.get("mode") == "filling"), None)
    if fill is None:
        return ""
    t0 = number(fill.get("t_ms")) / 1000
    w0 = number(fill.get("weight_g"))
    lines = ["repère (depuis le remplissage)      t s     V ml   P bar  phase"]

    def line(label: str, sample: dict[str, Any] | None) -> None:
        if sample is None:
            lines.append(f"{label:<34}  —")
            return
        lines.append(f"{label:<34} {number(sample.get('t_ms')) / 1000 - t0:5.2f}  "
                     f"{fmt(delta(fill, sample, 'volume_ml'), 1):>6}  {pressure_fmt(sample):>6}  "
                     f"{mode_label(sample.get('mode'))}")

    after = [s for s in samples if number(s.get("t_ms")) >= number(fill.get("t_ms"))
             and s.get("mode") != "cooldown"]
    for threshold in (1.0, 2.0, 8.0):
        line(f"pression ≥ {threshold:g} bar",
             next((s for s in after if valid(s, "pressure") and number(s.get("pressure_bar")) >= threshold), None))
    if has_weight(samples) and math.isfinite(w0):
        line("première goutte (poids ≥ 0,3 g)",
             next((s for s in after if valid(s, "scale") and number(s.get("weight_g")) - w0 >= 0.3), None))
    return "\n".join(lines)


def key_points_table(samples: list[dict[str, Any]], weight_flow_window_s: float) -> str:
    cup_flows = cup_flow_series(samples, weight_flow_window_s)

    def value(index: int, field: str, digits: int, unit: str) -> str:
        current = fmt(samples[index].get(field), digits)
        if index in transitions:
            previous = fmt(samples[index - 1].get(field), digits)
            return f"{previous} → {current} {unit}"
        return f"{current} {unit}"

    def temperature(index: int) -> str:
        field = "boiler_temperature_c" if "boiler_temperature_c" in samples[index] else "temperature_c"
        return value(index, field, 2, "°C")

    def pressure(index: int) -> str:
        current = pressure_fmt(samples[index])
        if index in transitions:
            return f"{pressure_fmt(samples[index - 1])} → {current} bar"
        return f"{current} bar"

    def cup_flow(index: int) -> str:
        current = fmt(cup_flows[index])
        if index in transitions:
            return f"{fmt(cup_flows[index - 1])} → {current} g/s"
        return f"{current} g/s"

    transitions = set(transition_indices(samples))
    rows = []
    for index, event, is_transition in key_points(samples):
        sample = samples[index]
        time_s = number(sample.get("t_ms")) / 1000
        if is_transition:
            mode = f"{mode_label(samples[index - 1].get('mode'))} → {mode_label(sample.get('mode'))}"
            pump = (f"{fmt(samples[index - 1].get('pump_pct_commanded'), 0)}/{fmt(samples[index - 1].get('pump_pct_reported'), 0)}"
                    f" → {fmt(sample.get('pump_pct_commanded'), 0)}/{fmt(sample.get('pump_pct_reported'), 0)} %")
        else:
            mode = mode_label(sample.get("mode"))
            pump = f"{fmt(sample.get('pump_pct_commanded'), 0)} / {fmt(sample.get('pump_pct_reported'), 0)} %"
        rows.append(f"""
          <tr class="{'transition' if is_transition else ''}">
            <th scope="row">{html.escape(event)}</th>
            <td>{time_s:.2f} s</td>
            <td><span class="mode">{html.escape(mode)}</span></td>
            <td>{pressure(index)}</td>
            <td>{cup_flow(index)}</td>
            <td>{value(index, 'volume_ml', 1, 'ml')}</td>
            <td>{value(index, 'weight_g', 1, 'g')}</td>
            <td>{temperature(index)}</td>
            <td>{pump}</td>
            <td>{value(index, 'heating_power_pct', 0, '%')}</td>
            <td>{heater_fmt(sample)}</td>
          </tr>""")
    return "\n".join(rows)


def textual_reading(samples: list[dict[str, Any]], duration_s: float,
                    weight_flow_window_s: float) -> str:
    cup_flows = cup_flow_series(samples, weight_flow_window_s)
    sentences: list[str] = []
    for index in transition_indices(samples):
        previous, current = samples[index - 1], samples[index]
        time_s = number(current.get("t_ms")) / 1000
        sentences.append(
            f"À {time_s:.2f} s, passage de {mode_label(previous.get('mode'))} à "
            f"{mode_label(current.get('mode'))}. Entre le dernier échantillon avant et le premier après, "
            f"la pression vaut {pressure_fmt(previous)} → {pressure_fmt(current)} bar, "
            f"le poids {fmt(previous.get('weight_g'), 1)} → {fmt(current.get('weight_g'), 1)} g, "
            f"le volume {fmt(previous.get('volume_ml'), 1)} → {fmt(current.get('volume_ml'), 1)} ml, "
            f"le débit tasse {fmt(cup_flows[index - 1])} → {fmt(cup_flows[index])} g/s et la pompe "
            f"demandée/rapportée {fmt(previous.get('pump_pct_commanded'), 0)}/{fmt(previous.get('pump_pct_reported'), 0)}"
            f" → {fmt(current.get('pump_pct_commanded'), 0)}/{fmt(current.get('pump_pct_reported'), 0)} %."
        )
    stop = first_pump_stop(samples)
    if stop is not None:
        sample = samples[stop]
        sentences.append(
            f"La pompe rapportée s’arrête à {number(sample.get('t_ms')) / 1000:.2f} s, "
            f"à {fmt(sample.get('weight_g'), 1)} g et {fmt(sample.get('volume_ml'), 1)} ml."
        )
    sentences.append(
        "Pendant la récupération post-arrêt, les variations de poids ne sont pas interprétées ; "
        f"le volume atteint {fmt(samples[-1].get('volume_ml'), 1)} ml."
    )
    return " ".join(sentences)


def dew_point_c(temperature_c: float, humidity_pct: float) -> float:
    """Point de rosée (formule de Magnus, coefficients de Sonntag), NaN sous 0 % d'humidité."""
    if not humidity_pct > 0:
        return math.nan
    gamma = math.log(humidity_pct / 100) + 17.62 * temperature_c / (243.12 + temperature_c)
    return 243.12 * gamma / (17.62 - gamma)


def absolute_humidity_g_m3(temperature_c: float, humidity_pct: float) -> float:
    """Masse de vapeur par m³ d'air ; elle baisse à peine quand l'air se réchauffe (dilatation)."""
    vapour_hpa = 6.112 * math.exp(17.62 * temperature_c / (243.12 + temperature_c)) * humidity_pct / 100
    return 216.7 * vapour_hpa / (273.15 + temperature_c)


def enclosure_card(capture: dict[str, Any]) -> str:
    """Carte du SHT40 du boîtier de l'écran au départ, vide sans lecture (avant 0.4.27 ou `null`)."""
    enclosure = capture.get("enclosure")
    if not isinstance(enclosure, dict):
        return ""
    temperature_c = number(enclosure.get("temperature_c"))
    humidity_pct = number(enclosure.get("humidity_pct"))
    if not (math.isfinite(temperature_c) and math.isfinite(humidity_pct)):
        return ""
    return metric_card(
        "Boîtier de l’écran", f"{fmt(temperature_c, 1)} °C · {fmt(humidity_pct, 1)} %",
        f"au départ ; point de rosée {fmt(dew_point_c(temperature_c, humidity_pct), 1)} °C, "
        f"{fmt(absolute_humidity_g_m3(temperature_c, humidity_pct), 1)} g/m³")


def profile_target_flow_g_s(capture: dict[str, Any]) -> float:
    """Cible débit du profil (g/s, 0 : pression seule), NaN si la capture n'en porte pas."""
    profile = capture.get("profile")
    brew = profile.get("brew") if isinstance(profile, dict) else None
    return number(brew.get("target_flow_g_s")) if isinstance(brew, dict) else float("nan")


def target_flow_text(value: float) -> str:
    return "∞ (pression)" if value == 0 else fmt(value, 2, " g/s")


def metric_card(label: str, value: str, detail: str) -> str:
    return (f'<div class="metric"><span>{html.escape(label)}</span>'
            f'<strong>{html.escape(value)}</strong><small>{html.escape(detail)}</small></div>')


def validity_table(samples: list[dict[str, Any]], duration_s: float,
                   start_s: float = 0.0) -> str:
    scoped_samples = [sample for sample in samples
                      if start_s <= number(sample.get("t_ms")) / 1000 <= duration_s]
    interval_s = max(0.0, duration_s - start_s)
    rows = []
    for signal, (_bit, label) in VALIDITY_FLAGS.items():
        valid_count = sum(valid(sample, signal) for sample in scoped_samples)
        ranges = invalid_ranges(scoped_samples, signal, duration_s)
        invalid_s = sum(end_s - start_s for start_s, end_s in ranges)
        coverage = 100 * max(0.0, interval_s - invalid_s) / interval_s if interval_s > 0 else 0.0
        longest = max((end_s - start_s for start_s, end_s in ranges), default=0.0)
        rows.append(f"""
          <tr class="{'signal-warning' if ranges else ''}">
            <th scope="row">{html.escape(label)}</th>
            <td>{valid_count}/{len(scoped_samples)}</td><td>{coverage:.1f} %</td>
            <td>{len(ranges)}</td><td>{invalid_s:.2f} s</td><td>{longest:.2f} s</td>
          </tr>""")
    return "\n".join(rows)


def invalid_pressure_details(samples: list[dict[str, Any]], duration_s: float,
                             start_s: float = 0.0) -> str:
    scoped_samples = [sample for sample in samples
                      if number(sample.get("t_ms")) / 1000 >= start_s]
    ranges = invalid_ranges(scoped_samples, "pressure", duration_s)
    if not ranges:
        return "<p>Aucune plage de pression invalide.</p>"
    items = "".join(f"<li>{start_s:.2f}–{end_s:.2f} s ({end_s - start_s:.2f} s)</li>"
                    for start_s, end_s in ranges)
    return f"<details><summary>Plages de pression invalide ({len(ranges)})</summary><ul>{items}</ul></details>"


def interactive_plot(capture: dict[str, Any], weight_flow_window_s: float,
                     target_pressure_bar: float | None = None) -> str:
    target_pressure_bar = resolve_target_pressure(capture, target_pressure_bar)
    samples: list[dict[str, Any]] = capture["samples"]
    duration_s = capture_duration_s(capture)
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    stop_index = first_pump_stop(samples)
    stop_s = times[stop_index] if stop_index is not None else duration_s
    ml_per_turn = pump_ml_per_turn(samples)
    cup_flows = drip_truncated(cup_flow_series(samples, weight_flow_window_s,
                                               cooldown_window_s=math.inf), stop_index)
    report_weights = report_weight_series(samples)
    temperatures = [
        number(sample.get("boiler_temperature_c", sample.get("temperature_c")))
        if valid(sample, "boiler") else float("nan")
        for sample in samples
    ]
    initial_temperature = next((value for value in temperatures if math.isfinite(value)), float("nan"))
    valid_temperature_points = [(index, value) for index, value in enumerate(temperatures) if math.isfinite(value)]
    min_temperature_index, min_temperature = min(valid_temperature_points, key=lambda item: item[1])
    max_temperature_drop = initial_temperature - min_temperature

    def series(field: str, predicate: Any = None) -> list[float | None]:
        result: list[float | None] = []
        for sample in samples:
            value = number(sample.get(field))
            result.append(value if math.isfinite(value) and (predicate is None or predicate(sample)) else None)
        return result

    def finite_series(values: list[float]) -> list[float | None]:
        return [value if math.isfinite(value) else None for value in values]

    def plotted_pressure(sample: dict[str, Any]) -> bool:
        # Des échantillons valides à −14 bar (pics isolés) étirent l'axe et
        # aplatissent la courbe : ils sont traités comme indisponibles.
        return valid(sample, "pressure") and number(sample.get("pressure_bar")) >= 0

    pressure_bridge_x: list[float | None] = []
    pressure_bridge_y: list[float | None] = []
    index = 0
    while index < len(samples):
        if plotted_pressure(samples[index]):
            index += 1
            continue
        first_invalid = index
        while index < len(samples) and not plotted_pressure(samples[index]):
            index += 1
        if first_invalid > 0 and index < len(samples):
            before, after = first_invalid - 1, index
            pressure_bridge_x.extend([times[before], times[after], None])
            pressure_bridge_y.extend([
                number(samples[before].get("pressure_bar")),
                number(samples[after].get("pressure_bar")),
                None,
            ])

    heating_values = series("heating_power_pct")
    heating_off: list[float | None] = []
    heating_on: list[float | None] = []
    heating_states = [heater_state(sample) is True for sample in samples]
    for index, (state_on, value) in enumerate(zip(heating_states, heating_values)):
        # Recouvrir le point de transition dans les deux traces évite le fin
        # espace laissé par le rendu des extrémités de lignes par Plotly.
        overlaps_other_state = (
            (index > 0 and heating_states[index - 1] != state_on)
            or (index + 1 < len(heating_states) and heating_states[index + 1] != state_on)
        )
        if state_on:
            heating_off.append(value if overlaps_other_state else None)
            heating_on.append(value)
        else:
            # Les états SSR absents (anciennes captures) restent lisibles en
            # rouge, comme le chauffage demandé était affiché jusque-là.
            heating_off.append(value)
            heating_on.append(value if overlaps_other_state else None)

    traces = [
        {"name": "pression valide", "x": times, "y": series("pressure_bar", plotted_pressure),
         "type": "scatter", "mode": "lines", "line": {"color": "#d62728", "width": 2}, "yaxis": "y",
         "hovertemplate": "%{y:.2f} bar<extra></extra>", "legendrank": 1},
        {"name": "pompe demandée", "x": times, "y": series("pump_pct_commanded"), "type": "scatter",
         "mode": "lines", "line": {"color": "#1f77b4", "dash": "dash", "shape": "hv"}, "yaxis": "y2",
         "hovertemplate": "%{y:.0f} %<extra></extra>"},
        {"name": "pompe rapportée", "x": times, "y": series("pump_pct_reported"), "type": "scatter",
         "mode": "lines", "line": {"color": "#1f77b4", "shape": "hv"}, "yaxis": "y2",
         "hovertemplate": "%{y:.0f} %<extra></extra>"},
        {"name": f"débit tasse · balance ({weight_flow_window_s:g} s)", "x": times,
         "y": finite_series(cup_flows), "type": "scatter", "mode": "lines",
         "line": {"color": "#9467bd", "width": 2.5}, "yaxis": "y3",
         "hovertemplate": "%{y:.2f} g/s<extra></extra>"},
        {"name": "débitmètre", "x": times,
         "y": series("flow_ml_s", lambda s: valid(s, "flow")),
         "type": "scatter", "mode": "lines", "line": {"color": "#2ca02c", "dash": "dot", "width": 1.5},
         "opacity": 0.65, "yaxis": "y3", "hovertemplate": "%{y:.2f} ml/s<extra></extra>"},
        # Débit en tasse estimé par la régulation au débit de l'écran (captures récentes seulement).
        *([{"name": "débit tasse · régulation", "x": times, "y": series("cup_flow_g_s"),
            "type": "scatter", "mode": "lines", "line": {"color": "#e377c2", "width": 1.5},
            "yaxis": "y3", "hovertemplate": "%{y:.2f} g/s<extra></extra>"}]
          if any(sample.get("cup_flow_g_s") is not None for sample in samples) else []),
        *([{"name": "débit refoulé · pompe", "x": times,
            "y": [value * ml_per_turn / 60 if value is not None else None for value in series("pump_rpm")],
            "type": "scatter", "mode": "lines", "line": {"color": "#8c564b", "dash": "dash", "width": 1.5},
            "opacity": 0.65, "yaxis": "y3", "hovertemplate": "%{y:.2f} ml/s refoulés<extra></extra>"}]
          if any("pump_rpm" in sample for sample in samples) else []),
        {"name": "température chaudière", "x": times, "y": finite_series(temperatures), "type": "scatter",
         "mode": "lines", "line": {"color": "#ff7f0e", "width": 2}, "yaxis": "y4",
         "hovertemplate": "%{y:.2f} °C<extra></extra>"},
        {"name": "chauffage demandé", "x": times, "y": heating_off, "type": "scatter",
         "mode": "lines", "line": {"color": "#d62728", "shape": "hv"}, "yaxis": "y5",
         "hovertemplate": "%{y:.0f} %<extra></extra>"},
        {"name": "SSR chaudière actif", "x": times, "y": heating_on, "type": "scatter",
         "mode": "lines", "line": {"color": "#9467bd", "shape": "hv"}, "yaxis": "y5",
         "hovertemplate": "%{y:.0f} %<extra></extra>"},
        {"name": "baisse thermique maximale", "x": [times[min_temperature_index]], "y": [min_temperature],
         "customdata": [max_temperature_drop], "type": "scatter", "mode": "markers",
         "marker": {"color": "#d62728", "size": 10, "symbol": "diamond"}, "yaxis": "y4",
         "hovertemplate": "minimum %{y:.2f} °C<br>baisse %{customdata:.2f} °C<extra></extra>"},
        {"name": "poids", "x": times, "y": finite_series(report_weights),
         "type": "scatter",
         "mode": "lines", "line": {"color": "#9467bd", "width": 2.5}, "yaxis": "y7",
         "hovertemplate": "%{y:.1f} g<extra></extra>"},
        {"name": "volume depuis début", "x": times, "y": series("volume_ml"), "type": "scatter",
         "mode": "lines", "line": {"color": "#7f7f00"}, "yaxis": "y8",
         "hovertemplate": "%{y:.1f} ml<extra></extra>"},
        {"name": "pression indisponible · liaison", "x": pressure_bridge_x, "y": pressure_bridge_y,
         "type": "scatter", "mode": "lines", "line": {"color": "#d62728", "width": 1.5, "dash": "dash"},
         "yaxis": "y", "hoverinfo": "skip", "legendrank": 2},
        # Consigne de pression de la régulation (captures récentes seulement).
        *([{"name": "consigne de pression", "x": times, "y": series("pressure_setpoint_bar"),
            "type": "scatter", "mode": "lines", "line": {"color": "#d62728", "dash": "dash", "width": 1.5},
            "yaxis": "y", "hovertemplate": "%{y:.2f} bar<extra></extra>", "legendrank": 3}]
          if any("pressure_setpoint_bar" in sample for sample in samples) else []),
        # Consigne de débit des phases réglées en débit (v4).
        *([{"name": "consigne de débit", "x": times, "y": series("flow_setpoint_ml_s"),
            "type": "scatter", "mode": "lines", "line": {"color": "#2ca02c", "dash": "dash", "width": 1.5},
            "yaxis": "y3", "hovertemplate": "%{y:.2f} ml/s<extra></extra>"}]
          if any(sample.get("flow_setpoint_ml_s") is not None for sample in samples) else []),
    ]
    threshold = target_pressure_bar - 1.0
    infusion_set = set(infusion_indices(samples))
    phased = is_phased(samples)
    resistance: list[float | None] = []
    for index, sample in enumerate(samples):
        pressure, flow = number(sample.get("pressure_bar")), cup_flows[index]
        ok = (index in infusion_set and valid(sample, "pressure") and math.isfinite(pressure)
              and (phased or pressure >= threshold) and math.isfinite(flow) and flow >= 0.3)
        resistance.append(pressure / flow if ok else None)
    traces.append({"name": "résistance", "x": times, "y": resistance, "type": "scatter", "mode": "lines",
                   "line": {"color": "#8c564b", "width": 2}, "yaxis": "y9",
                   "hovertemplate": "%{y:.2f} bar·s/g<extra></extra>"})
    plateau = puck_resistance(samples, target_pressure_bar)
    if plateau:
        traces.append({"name": "résistance · plateau", "x": [plateau["start_s"], plateau["end_s"]],
                       "y": [plateau["resistance_bar_s_g"]] * 2, "type": "scatter", "mode": "lines",
                       "line": {"color": "#8c564b", "width": 1.5, "dash": "dash"}, "yaxis": "y9",
                       "hovertemplate": "plateau %{y:.2f} bar·s/g<extra></extra>"})
    if has_scace(samples):
        traces.append({"name": "sonde SCACE · panier", "x": times, "y": series("scace_temperature_c"),
                       "type": "scatter", "mode": "lines", "line": {"color": "#8c564b", "width": 2},
                       "yaxis": "y4", "hovertemplate": "%{y:.2f} °C<extra></extra>"})
    shapes = []
    annotations = []
    for start, _end, start_s, end_s, mode in phase_ranges(samples, duration_s):
        label, color = PHASE_STYLE.get(mode, (mode_label(mode), "#d9d9d9"))
        shapes.append({"type": "rect", "xref": "x", "yref": "paper", "x0": start_s, "x1": end_s,
                       "y0": 0, "y1": 1, "fillcolor": color, "opacity": 0.09, "line": {"width": 0},
                       "layer": "below"})
        if end_s - start_s >= 0.6:
            annotations.append({"xref": "x", "yref": "paper", "x": (start_s + end_s) / 2, "y": 1.015,
                                "text": label, "showarrow": False, "font": {"size": 11, "color": "#555"}})
    for index in transition_indices(samples):
        time_s = times[index]
        shapes.append({"type": "line", "xref": "x", "yref": "paper", "x0": time_s, "x1": time_s,
                       "y0": 0, "y1": 1, "line": {"color": "#667078", "width": 1, "dash": "dot"}})
    temperature_drop_shape_index = len(shapes) + 2
    shapes.extend([
        {"type": "line", "xref": "x", "yref": "y4", "x0": 0, "x1": duration_s,
         "y0": initial_temperature, "y1": initial_temperature,
         "line": {"color": "#777", "width": 1, "dash": "dash"}},
        {"type": "line", "xref": "x", "yref": "y4", "x0": 0, "x1": duration_s,
         "y0": min_temperature, "y1": min_temperature,
         "line": {"color": "#d62728", "width": 1, "dash": "dot"}},
        {"type": "line", "xref": "x", "yref": "y4", "x0": times[min_temperature_index],
         "x1": times[min_temperature_index], "y0": min_temperature, "y1": initial_temperature,
         "line": {"color": "#d62728", "width": 2, "dash": "dot"}},
    ])
    annotations.append({"xref": "x", "yref": "y4", "x": duration_s, "y": initial_temperature,
                        "text": f"T₀ {initial_temperature:.2f} °C", "showarrow": False,
                        "xanchor": "right", "yanchor": "bottom", "font": {"size": 10, "color": "#666"}})
    annotations.append({"xref": "x", "yref": "y4", "x": duration_s, "y": min_temperature,
                        "text": f"Tmin {min_temperature:.2f} °C", "showarrow": False,
                        "xanchor": "right", "yanchor": "bottom", "font": {"size": 10, "color": "#d62728"}})
    drop_annotation_index = len(annotations)
    annotations.append({"xref": "x", "yref": "y4", "x": times[min_temperature_index],
                        "y": min_temperature + max_temperature_drop * 0.8,
                        "text": f"−{max_temperature_drop:.2f} °C", "showarrow": False,
                        "xanchor": "left", "xshift": 5,
                        "font": {"size": 10, "color": "#d62728"}})
    panel_titles = [("Pression et pompe", 1.045), ("Débit tasse", 0.755), ("Température", 0.505),
                    ("Poids et volume", 0.235)]
    annotations.extend({"xref": "paper", "yref": "paper", "x": 0, "y": y, "text": f"<b>{title}</b>",
                        "showarrow": False, "xanchor": "left"} for title, y in panel_titles)
    layout = {
        "height": 920, "margin": {"l": 70, "r": 70, "t": 145, "b": 60},
        "paper_bgcolor": "#fff", "plot_bgcolor": "#fff", "hovermode": "x unified",
        "legend": {"orientation": "h", "y": 1.20, "x": 0}, "shapes": shapes, "annotations": annotations,
        "xaxis": {"title": "temps depuis le start (s)", "range": [0, duration_s], "showspikes": True,
                  "spikemode": "across", "spikesnap": "cursor", "gridcolor": "#e8ebed"},
        "yaxis": {"title": "bar", "domain": [0.78, 1], "gridcolor": "#e8ebed", "zeroline": False,
                  "rangemode": "tozero"},
        "yaxis2": {"title": "pompe (%)", "overlaying": "y", "side": "right", "range": [0, 105]},
        "yaxis3": {"title": "g/s · ml/s", "domain": [0.53, 0.73], "gridcolor": "#e8ebed", "zeroline": False},
        "yaxis9": {"title": "résistance (bar·s/g)", "overlaying": "y3", "side": "right", "rangemode": "tozero"},
        "yaxis4": {"title": "°C", "domain": [0.28, 0.48], "gridcolor": "#e8ebed", "zeroline": False},
        "yaxis5": {"title": "chauffage (%)", "overlaying": "y4", "side": "right", "range": [0, 105]},
        "yaxis7": {"title": "poids (g)", "domain": [0, 0.23], "gridcolor": "#e8ebed", "zeroline": False},
        "yaxis8": {"title": "volume (ml)", "overlaying": "y7", "side": "right"},
    }
    trace_indices = {trace["name"]: index for index, trace in enumerate(traces)}
    payload = json.dumps({"traces": traces, "layout": layout,
                          "controls": {"temperatureTrace": trace_indices["température chaudière"],
                                       "dropTrace": trace_indices["baisse thermique maximale"],
                                       "dropShape": temperature_drop_shape_index,
                                       "dropAnnotation": drop_annotation_index,
                                       "dropTime": times[min_temperature_index]}}, ensure_ascii=False,
                         separators=(",", ":")).replace("</", "<\\/")
    return f"""<div class="plot-controls">
  <label for="ntc-delay"><strong>Retard NTC supposé</strong> <output id="ntc-delay-value">0.00 s</output></label>
  <input id="ntc-delay" type="range" min="-5" max="10" value="0" step="0.05">
  <small>Une valeur positive décale la température vers la gauche pour compenser une sonde supposée en retard. Le chauffage et les tables restent au temps brut.</small>
</div>
<div id="capture-plot" role="img" aria-label="Graphiques interactifs de la capture"></div>
<script>
  const plot = {payload};
  const plotDiv = document.getElementById("capture-plot");
  const delaySlider = document.getElementById("ntc-delay");
  const delayValue = document.getElementById("ntc-delay-value");
  const rawTemperatureTimes = [...plot.traces[plot.controls.temperatureTrace].x];
  Plotly.newPlot(plotDiv, plot.traces, plot.layout, {{responsive:true, displaylogo:false,
    modeBarButtonsToRemove:["lasso2d", "select2d"]}});
  delaySlider.addEventListener("input", () => {{
    const delay = Number(delaySlider.value);
    const correctedTimes = rawTemperatureTimes.map(time => time - delay);
    delayValue.value = `${{delay.toFixed(2)}} s`;
    Plotly.restyle(plotDiv, {{x:[correctedTimes, [plot.controls.dropTime - delay]]}},
                   [plot.controls.temperatureTrace, plot.controls.dropTrace]);
    const shapeUpdate = {{}};
    shapeUpdate[`shapes[${{plot.controls.dropShape}}].x0`] = plot.controls.dropTime - delay;
    shapeUpdate[`shapes[${{plot.controls.dropShape}}].x1`] = plot.controls.dropTime - delay;
    shapeUpdate[`annotations[${{plot.controls.dropAnnotation}}].x`] = plot.controls.dropTime - delay;
    Plotly.relayout(plotDiv, shapeUpdate);
  }});
</script>"""


def session_span_s(start_ms: Any, end_ms: Any) -> float:
    """Durée en secondes entre deux instants en ms, NaN si l'un manque."""
    return (number(end_ms) - number(start_ms)) / 1000


def session_rinses(session: dict[str, Any]) -> list[tuple[str, dict[str, Any]]]:
    """Rinçages du déroulé, avec leur nom ; le dernier est celui du porte-filtre.

    Depuis le 15 octobre 2026, le guide ne fait que le rinçage du porte-filtre
    (`rinse`). Les captures antérieures portent `purges` : la purge sans
    porte-filtre, puis le rinçage du porte-filtre.
    """
    rinse = session.get("rinse")
    if isinstance(rinse, dict):
        return [("Rinçage du porte-filtre", rinse)]
    purges = session.get("purges")
    purges = [p if isinstance(p, dict) else {} for p in purges] if isinstance(purges, list) else []
    names = ["Purge sans porte-filtre"] * (len(purges) - 1) + ["Rinçage du porte-filtre"]
    return list(zip(names, purges))


def session_durations(session: dict[str, Any]) -> dict[str, float]:
    """Les trois durées du déroulé guidé, en secondes (NaN si inconnue).

    Le retour à la consigne part de la fin du rinçage du porte-filtre ; le
    porte-filtre reste en place de la consigne atteinte au retrait de la
    tasse ; la préparation va du retrait de la tasse à l'appui sur démarrer.
    """
    rinses = session_rinses(session)
    last = rinses[-1][1] if rinses else {}
    rinse_end_ms = number(last.get("start_ms")) + number(last.get("duration_ms"))
    wait = session.get("wait") if isinstance(session.get("wait"), dict) else {}
    reached_ms = wait.get("setpoint_reached_ms")
    return {
        "setpoint_return_s": session_span_s(rinse_end_ms, reached_ms),
        "holder_in_place_s": session_span_s(reached_ms, session.get("cup_removed_ms")),
        "preparation_s": session_span_s(session.get("cup_removed_ms"),
                                        session.get("start_pressed_ms")),
    }


def guided_session_block(capture: dict[str, Any]) -> str:
    """Bloc HTML de l'infusion guidée, vide sans session dans la capture."""
    session = capture.get("session")
    if not isinstance(session, dict):
        return ""
    durations = session_durations(session)
    rows = []
    for name, purge in session_rinses(session):
        rows.append(
            f"<tr><td>{name}</td><td>{fmt(number(purge.get('duration_ms')) / 1000, 1)} s</td>"
            f"<td>{fmt(purge.get('volume_ml'), 1)} ml</td><td>{fmt(purge.get('weight_g'), 1)} g</td>"
            f"<td>{fmt(purge.get('pressure_max_bar'), 2)} bar</td>"
            f"<td>{fmt(purge.get('ntc_start_c'), 1)} → {fmt(purge.get('ntc_min_c'), 1)} → "
            f"{fmt(purge.get('ntc_end_c'), 1)} °C</td></tr>")
    wait = session.get("wait") if isinstance(session.get("wait"), dict) else {}
    cards = [
        metric_card("Retour à la consigne", f"{fmt(durations['setpoint_return_s'], 1)} s",
                    f"consigne {fmt(session.get('setpoint_c'), 1)} °C, minimum {fmt(wait.get('ntc_min_c'), 1)} °C"),
        metric_card("Porte-filtre en place", f"{fmt(durations['holder_in_place_s'], 1)} s",
                    "de la consigne atteinte au retrait de la tasse"),
        metric_card("Préparation", f"{fmt(durations['preparation_s'], 1)} s",
                    "du retrait de la tasse à démarrer"),
    ]
    cards.append(metric_card("NTC à l'ouverture", f"{fmt(session.get('ntc_open_c'), 1)} °C",
                             "chaudière à l'ouverture du guide"))
    if "cup_g" in session:
        cards.append(metric_card("Tasse", f"{fmt(session.get('cup_g'), 1)} g",
                                 "tasse vide, pesée au rinçage"))
    return f"""
  <section aria-labelledby="guided-title">
    <h2 id="guided-title">Infusion guidée</h2>
    <div class="table-wrap"><table>
      <thead><tr><th>Rinçage</th><th>Durée</th><th>Volume</th><th>Poids</th><th>Pression max</th><th>NTC départ → minimum → arrêt</th></tr></thead>
      <tbody>{''.join(rows)}</tbody>
    </table></div>
    <div class="metrics">{''.join(cards)}</div>
  </section>
"""


FLOW_REGULATIONS = ("flow", "flow_floor")


def regulation_measures(samples: list[dict[str, Any]], first: int | None,
                        stop: int | None) -> dict[str, Any] | None:
    """Régulation enregistrée par l'écran pendant l'infusion (échantillons de `first` à `stop` exclu).

    `None` pour une capture sans champ `regulation`. Durées : nombre
    d'échantillons de chaque régulation × période d'échantillonnage.
    Démarrage au débit : premier échantillon en `flow` ou `flow_floor`.
    """
    nan = float("nan")
    if not any("regulation" in sample for sample in samples):
        return None
    if first is None:
        return {"durations_s": {}, "flow_start": None, "setpoint_min_bar": nan}
    end = stop if stop is not None else len(samples)
    span = samples[first:end]
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    period_s = (times[-1] - times[0]) / (len(times) - 1) if len(times) > 1 else nan
    durations: dict[str, float] = {}
    for sample in span:
        name = str(sample.get("regulation"))
        durations[name] = durations.get(name, 0.0) + period_s
    start = next((index for index in range(first, end)
                  if samples[index].get("regulation") in FLOW_REGULATIONS), None)
    flow_start = None
    if start is not None:
        weights = report_weight_series(samples)
        flow_start = {"t_s": times[start], "since_s": times[start] - times[first],
                      "pressure_bar": number(samples[start].get("pressure_bar")),
                      "weight_g": weights[start]}
    setpoints = [number(sample.get("pressure_setpoint_bar")) for sample in span
                 if sample.get("regulation") in FLOW_REGULATIONS]
    setpoints = [value for value in setpoints if math.isfinite(value)]
    return {"durations_s": durations, "flow_start": flow_start,
            "setpoint_min_bar": min(setpoints, default=nan)}


def journal_measures(capture: dict[str, Any], target_pressure_bar: float | None = None,
                     dose_g: float | None = None) -> dict[str, Any]:
    """Mesures du journal d'infusion, toutes calculées ici (NaN si absentes).

    Arrêt de la pompe : premier échantillon hors infusion après la phase
    d'infusion. Seuil : consigne − 1 bar. Poids final : maximum des poids
    valides après l'arrêt. Temps « depuis l'infusion » : depuis le premier
    échantillon en mode infusion. Première goutte : premier poids ≥ 0,3 g à
    partir du remplissage ; avant, la balance revient encore de la tare.

    Fin de la pré-infusion : premier échantillon de montée ou d'infusion (sans
    pré-infusion, fin du remplissage). Avant v4, c'est le début de
    l'infusion, qui comprenait la montée ; en v4, l'infusion commence à la
    première phase `brew` et la montée est une phase à part. Les mesures qui
    couvraient la montée avant v4 partent donc de la fin de la pré-infusion :
    seuil, pression maximale, temps au-dessus du seuil, Δ NTC de la
    pré-infusion. Les temps « depuis la fin de la pré-infusion » redonnent en
    v4 les temps « depuis le début de l'infusion » des captures antérieures.
    """
    nan = float("nan")
    target_pressure_bar = resolve_target_pressure(capture, target_pressure_bar)
    samples: list[dict[str, Any]] = capture["samples"]
    times = [number(sample.get("t_ms")) / 1000 for sample in samples]
    weights = report_weight_series(samples)
    volumes = [number(sample.get("volume_ml")) for sample in samples]
    pressures = [number(sample.get("pressure_bar")) if valid(sample, "pressure") else nan
                 for sample in samples]
    temperatures = [number(sample.get("boiler_temperature_c", sample.get("temperature_c")))
                    if valid(sample, "boiler") else nan for sample in samples]
    threshold = target_pressure_bar - 1.0
    infusion = infusion_indices(samples)
    infusion_set = set(infusion)
    first = infusion[0] if infusion else None
    last = None
    if first is not None:
        last = next((index - 1 for index in range(first, len(samples)) if index not in infusion_set),
                    len(samples) - 1)
    stop = last + 1 if last is not None and last + 1 < len(samples) else None
    phased = is_phased(samples)
    preinfusion_end = first
    if phased and first is not None:
        preinfusion_end = next((index for index in range(first + 1)
                                if samples[index].get("mode") in PHASED_INFUSION), first)

    def at(values: list[float], index: int | None) -> float:
        return values[index] if index is not None else nan

    def since(index: int | None) -> float:
        return times[index] - times[first] if index is not None and first is not None else nan

    def since_preinfusion(index: int | None) -> float:
        if index is None or preinfusion_end is None:
            return nan
        return times[index] - times[preinfusion_end]

    def first_mode(mode: str) -> int | None:
        return next((index for index, sample in enumerate(samples)
                     if SHOT_MODES.get(str(sample.get("mode"))) == mode), None)

    duration_s = capture_duration_s(capture)
    phases = []
    for start, end, start_s, end_s, mode in phase_ranges(samples, duration_s):
        name = SHOT_MODES.get(mode)
        if name not in ("preheat", "filling", "preinfusion", "ramp", "infusion") or (stop is not None and start >= stop):
            continue
        after = min(end + 1, len(samples) - 1)
        span = [value for value in pressures[start:after + 1] if math.isfinite(value)]
        duration = end_s - start_s
        volume = volumes[after] - volumes[start]
        phases.append({"phase": mode_label(mode), "start_s": start_s, "duration_s": duration,
                       "volume_ml": volume, "flow_ml_s": volume / duration if duration > 0 else nan,
                       "pressure_start_bar": pressures[start], "pressure_end_bar": pressures[after],
                       "pressure_max_bar": max(span) if span else nan})

    reached = None
    if preinfusion_end is not None and last is not None:
        reached = next((index for index in range(preinfusion_end, last + 1)
                        if math.isfinite(pressures[index]) and pressures[index] >= threshold), None)
    pump_start = next((index for index, sample in enumerate(samples)
                       if SHOT_MODES.get(str(sample.get("mode"))) == "filling"), 0)
    drop = next((index for index in range(pump_start, len(weights)) if weights[index] >= 0.3), None)
    peak = None
    if preinfusion_end is not None and last is not None:
        valid_peak = [index for index in range(preinfusion_end, last + 1) if math.isfinite(pressures[index])]
        peak = max(valid_peak, key=lambda index: pressures[index], default=None)
    # Avant la première goutte, la cellule oscille autour de zéro et ses
    # lectures négatives sont masquées : le poids au seuil reprend alors la
    # dernière lecture valide depuis le départ de la pompe.
    reached_weight = nan
    if reached is not None:
        reached_weight = next((weights[index] for index in range(reached, pump_start - 1, -1)
                               if math.isfinite(weights[index])), nan)
    span_s = times[stop] - times[reached] if stop is not None and reached is not None else nan
    after_stop = [weight for weight in (weights[stop:] if stop is not None else []) if math.isfinite(weight)]
    stop_weight = at(weights, stop)
    final_weight = max(after_stop, default=nan)
    pump_first = next((index for index, sample in enumerate(samples)
                       if number(sample.get("pump_pct_reported")) > 0), None)
    arrival_indices = {grams: next((index for index, weight in enumerate(weights) if weight >= grams), None)
                       for grams in (1, 5, 10, 18)}
    arrivals = {grams: since(index) for grams, index in arrival_indices.items()}

    filling, preinfusion = first_mode("filling"), first_mode("preinfusion")
    # Sans pré-infusion, le remplissage s'arrête au début de l'infusion.
    filling_end = preinfusion if preinfusion is not None else first
    shot = shot_summary(samples, target_pressure_bar)
    profile = capture.get("profile") if isinstance(capture.get("profile"), dict) else {}
    heating = profile.get("heating") if isinstance(profile.get("heating"), dict) else {}
    session = capture.get("session") if isinstance(capture.get("session"), dict) else {}
    setpoint = number(profile.get("temperature_c") if is_v4(capture) else heating.get("brew_temperature_c"))
    setpoint_source = "profil"
    if not math.isfinite(setpoint):
        setpoint, setpoint_source = number(session.get("setpoint_c")), "session"
    if not math.isfinite(setpoint):
        setpoint_source = "—"
    dose_given = dose_g is not None and dose_g > 0
    dose = dose_g if dose_given else profile_dose_g(capture)
    ratio = final_weight / dose if dose and math.isfinite(final_weight) else nan
    rinses = session_rinses(session) if session else []
    return {
        "phases": phases,
        "infusion_start_s": at(times, first),
        "preinfusion_end_s": at(times, preinfusion_end),
        "stop_s": at(times, stop),
        "preinfusion_end_to_stop_s": since_preinfusion(stop),
        "threshold_bar": threshold,
        "drop": {"t_s": at(times, drop), "since_s": since(drop), "pressure_bar": at(pressures, drop),
                 "volume_ml": at(volumes, drop), "since_preinfusion_end_s": since_preinfusion(drop)},
        "reached": {"t_s": at(times, reached), "since_s": since(reached), "weight_g": reached_weight,
                    "since_preinfusion_end_s": since_preinfusion(reached)},
        "peak": {"pressure_bar": at(pressures, peak), "t_s": at(times, peak), "since_s": since(peak)},
        "from_threshold": {"duration_s": span_s,
                           "cup_g_s": (stop_weight - reached_weight) / span_s if span_s > 0 else nan,
                           "ml_s": (at(volumes, stop) - at(volumes, reached)) / span_s if span_s > 0 else nan},
        "stop_weight_g": stop_weight, "final_weight_g": final_weight,
        "drips_g": final_weight - stop_weight,
        "pump_running_s": times[stop] - times[pump_first] if stop is not None and pump_first is not None else nan,
        "drop_to_stop_s": times[stop] - times[drop] if stop is not None and drop is not None else nan,
        "plateau": puck_resistance(samples, target_pressure_bar),
        "course": resistance_course(samples, target_pressure_bar),
        "time_above_s": time_above_s(samples, preinfusion_end, stop, threshold),
        "arrivals_s": arrivals,
        "arrivals_since_preinfusion_end_s": {grams: since_preinfusion(index)
                                             for grams, index in arrival_indices.items()},
        "thermal": {
            "start_c": next((value for value in temperatures if math.isfinite(value)), nan),
            "filling_delta_c": at(temperatures, filling_end) - at(temperatures, filling),
            "preinfusion_delta_c": at(temperatures, preinfusion_end) - at(temperatures, preinfusion),
            "preinfusion_end_c": at(temperatures, preinfusion_end),
            "ramp_delta_c": at(temperatures, first) - at(temperatures, preinfusion_end),
            "infusion_start_c": at(temperatures, first), "stop_c": at(temperatures, stop),
            "pump_drop_c": max(0.0, shot["start_temperature_c"] - shot["min_temperature_c"])
            if math.isfinite(shot["start_temperature_c"] - shot["min_temperature_c"]) else nan,
            "pump_min_c": shot["min_temperature_c"], "pump_max_c": shot["max_temperature_c"],
            "cup_mean_c": shot["cup_mean_c"], "setpoint_c": setpoint, "setpoint_source": setpoint_source,
            "cup_mean_delta_c": shot["cup_mean_c"] - setpoint},
        "dose_g": dose if dose else nan, "dose_source": "--dose-g" if dose_given else "profil",
        "ratio": ratio, "profile_dose_g": profile_dose_g(capture),
        "rinse_pressure_max_bar": number(rinses[-1][1].get("pressure_max_bar")) if rinses else nan,
        "ntc_open_c": number(session.get("ntc_open_c")),
        "target_flow_g_s": profile_target_flow_g_s(capture),
        "regulation": regulation_measures(samples, first, stop),
        "profile_name": str(profile.get("name", "")) if is_v4(capture) else None,
        "profile_phases": profile_phase_rows(capture) if is_v4(capture) else [],
        "phased": phased,
    }


def journal_rows(measures: dict[str, Any]) -> list[tuple[str, str, str]]:
    """Mesures du journal en lignes (groupe, libellé, valeur), pour le texte et le HTML."""
    m = measures

    def sec(value: Any) -> str:
        return fmt(value, 2, " s")

    def sign(value: Any, suffix: str = " °C") -> str:
        number_value = number(value)
        return fmt(value, 2, suffix) if not math.isfinite(number_value) else f"{number_value:+.2f}{suffix}"

    drop, reached, peak, span = m["drop"], m["reached"], m["peak"], m["from_threshold"]
    thermal, plateau = m["thermal"], m["plateau"]
    # En v4, la montée sort de l'infusion : les temps comptés depuis la fin de
    # la pré-infusion se comparent aux temps « depuis le début de
    # l'infusion » des captures antérieures.
    phased = bool(m.get("phased"))
    after_preinfusion = "depuis la fin de la pré-infusion"
    rows = [("Repères", "début de l'infusion", sec(m["infusion_start_s"]))]
    if phased:
        rows += [("Repères", "fin de la pré-infusion (début de la montée)", sec(m["preinfusion_end_s"]))]
    rows += [("Repères", "arrêt de la pompe", sec(m["stop_s"]))]
    if phased:
        rows += [("Repères", "de la fin de la pré-infusion à l'arrêt", sec(m["preinfusion_end_to_stop_s"]))]
    rows += [
        ("Première goutte", "instant (poids ≥ 0,3 g)", sec(drop["t_s"])),
        ("Première goutte", "depuis le début de l'infusion", sec(drop["since_s"])),
    ]
    if phased:
        rows += [("Première goutte", after_preinfusion, sec(drop["since_preinfusion_end_s"]))]
    rows += [
        ("Première goutte", "pression", fmt(drop["pressure_bar"], 2, " bar")),
        ("Première goutte", "volume amont", fmt(drop["volume_ml"], 1, " ml")),
        (f"Seuil {m['threshold_bar']:g} bar", "instant", sec(reached["t_s"])),
        (f"Seuil {m['threshold_bar']:g} bar", "depuis le début de l'infusion", sec(reached["since_s"])),
    ]
    if phased:
        rows += [(f"Seuil {m['threshold_bar']:g} bar", after_preinfusion, sec(reached["since_preinfusion_end_s"]))]
    rows += [
        (f"Seuil {m['threshold_bar']:g} bar", "poids en tasse", fmt(reached["weight_g"], 1, " g")),
        (f"Seuil {m['threshold_bar']:g} bar", "pression maximale en infusion", fmt(peak["pressure_bar"], 2, " bar")),
        (f"Seuil {m['threshold_bar']:g} bar", "instant de la pression maximale", sec(peak["t_s"])),
        (f"Du seuil {m['threshold_bar']:g} bar à l'arrêt", "durée", sec(span["duration_s"])),
        (f"Du seuil {m['threshold_bar']:g} bar à l'arrêt", "débit en tasse", fmt(span["cup_g_s"], 2, " g/s")),
        (f"Du seuil {m['threshold_bar']:g} bar à l'arrêt", "débit amont", fmt(span["ml_s"], 2, " ml/s")),
        (f"Du seuil {m['threshold_bar']:g} bar à l'arrêt", f"temps à ≥ {m['threshold_bar']:g} bar",
         sec(m["time_above_s"])),
        ("Poids", "à l'arrêt de la pompe", fmt(m["stop_weight_g"], 1, " g")),
        ("Poids", "final", fmt(m["final_weight_g"], 1, " g")),
        ("Poids", "gouttes après l'arrêt", fmt(m["drips_g"], 1, " g")),
        ("Poids", "pompe en marche", sec(m["pump_running_s"])),
        ("Poids", "première goutte → arrêt de la pompe", sec(m["drop_to_stop_s"])),
        ("Plateau", "résistance",
         resistance_text(plateau, m["dose_g"] if math.isfinite(m["dose_g"]) else None, m["profile_dose_g"])
         if plateau else "—"),
    ]
    if plateau and math.isfinite(plateau["pump_rpm"]):
        rows += [("Plateau", "vitesse de la pompe", fmt(plateau["pump_rpm"], 0, " tr/min")),
                 ("Plateau", "débit refoulé (tr/min × cylindrée)", fmt(plateau["pump_displaced_ml_s"], 2, " ml/s")),
                 ("Plateau", "débit Digmesa", fmt(plateau["ml_s"], 2, " ml/s")),
                 ("Plateau", "glissement (refoulé − Digmesa)", fmt(plateau["slip_ml_s"], 2, " ml/s"))]
    course = m.get("course")
    if course is not None:
        rows += [("Plateau", f"résistance maximale (fenêtre de {course['window_s']:g} s)",
                  f"{fmt(course['max_bar_s_g'], 2)} bar·s/g à {fmt(course['max_t_s'], 2)} s"),
                 ("Plateau", "résistance en début et en fin de plateau",
                  f"{fmt(course['first_bar_s_g'], 2)} → {fmt(course['last_bar_s_g'], 2)} bar·s/g"),
                 ("Plateau", "perte du maximum à la fin", fmt(course["loss_pct"], 0, " %"))]
    rows += [("Arrivée en tasse", f"{grams} g, depuis le début de l'infusion", sec(value))
             for grams, value in m["arrivals_s"].items()]
    if phased:
        rows += [("Arrivée en tasse", f"{grams} g, {after_preinfusion}", sec(value))
                 for grams, value in m["arrivals_since_preinfusion_end_s"].items()]
    rows += [
        ("Thermique", "NTC au début de la capture", fmt(thermal["start_c"], 2, " °C")),
        ("Thermique", "Δ NTC pendant le remplissage", sign(thermal["filling_delta_c"])),
        ("Thermique", "Δ NTC pendant la préinfusion", sign(thermal["preinfusion_delta_c"])),
    ]
    if phased:
        rows += [("Thermique", "NTC à la fin de la pré-infusion", fmt(thermal["preinfusion_end_c"], 2, " °C")),
                 ("Thermique", "Δ NTC pendant la montée", sign(thermal["ramp_delta_c"]))]
    rows += [
        ("Thermique", "NTC au début de l'infusion", fmt(thermal["infusion_start_c"], 2, " °C")),
        ("Thermique", "NTC à l'arrêt de la pompe", fmt(thermal["stop_c"], 2, " °C")),
        ("Thermique", "baisse pompe en marche", fmt(thermal["pump_drop_c"], 2, " °C")),
        ("Thermique", "min–max pompe en marche",
         f"{fmt(thermal['pump_min_c'], 2)}–{fmt(thermal['pump_max_c'], 2)} °C"),
        ("Thermique", "moyenne en tasse", fmt(thermal["cup_mean_c"], 2, " °C")),
        ("Thermique", f"écart à la consigne {fmt(thermal['setpoint_c'], 1)} °C ({thermal['setpoint_source']})",
         sign(thermal["cup_mean_delta_c"])),
        ("Ratio", f"poids final / dose ({fmt(m['dose_g'], 1, ' g')}, {m['dose_source']})", fmt(m["ratio"], 2)),
    ]
    if math.isfinite(m["target_flow_g_s"]):
        rows.append(("Profil", "cible débit", target_flow_text(m["target_flow_g_s"])))
    if m.get("profile_name") is not None:
        rows.append(("Profil", "nom", m["profile_name"] or "—"))
    for row in m.get("profile_phases", []):
        rows.append(("Phases du profil", f"{row['index'] + 1}. {row['name']} ({row['kind']})",
                     f"durée {fmt(row['duration_s'], 2, ' s')}, volume pompé {fmt(row['volume_ml'], 1, ' ml')}, "
                     f"pression de fin {fmt(row['pressure_end_bar'], 2, ' bar')}, fin : {row['reason']}"))
    regulation = m.get("regulation")
    if regulation is not None:
        labels = {"ramp": "rampe", "pressure": "pression", "flow": "débit", "flow_floor": "débit au plancher",
                  "pressure_limit": "limite de pression", "pump_flow": "débit Digmesa",
                  "pump_flow_limit": "limite de débit Digmesa", "cup_flow": "débit en tasse"}
        durations = regulation["durations_s"]
        rows.append(("Régulation", "durées en infusion",
                     ", ".join(f"{labels.get(name, name)} {fmt(durations[name], 1)} s"
                               for name in labels if name in durations) or "—"))
        start = regulation["flow_start"]
        if start is None:
            rows.append(("Régulation", "démarrage au débit", "—"))
        else:
            rows += [("Régulation", "démarrage au débit", sec(start["t_s"])),
                     ("Régulation", "démarrage au débit, depuis le début de l'infusion", sec(start["since_s"])),
                     ("Régulation", "démarrage au débit, pression", fmt(start["pressure_bar"], 2, " bar")),
                     ("Régulation", "démarrage au débit, poids en tasse", fmt(start["weight_g"], 1, " g")),
                     ("Régulation", "consigne minimale au débit", fmt(regulation["setpoint_min_bar"], 2, " bar"))]
    if math.isfinite(m["rinse_pressure_max_bar"]) or math.isfinite(m["ntc_open_c"]):
        rows += [("Session guidée", "pression maximale au rinçage", fmt(m["rinse_pressure_max_bar"], 2, " bar")),
                 ("Session guidée", "NTC à l'ouverture du guide", fmt(m["ntc_open_c"], 2, " °C"))]
    return rows


def journal_phase_lines(measures: dict[str, Any]) -> list[str]:
    return [f"phase {row['phase']} : début {fmt(row['start_s'])} s, durée {fmt(row['duration_s'])} s, "
            f"Δvolume {fmt(row['volume_ml'], 1)} ml, débit {fmt(row['flow_ml_s'])} ml/s, "
            f"pression {fmt(row['pressure_start_bar'])} → {fmt(row['pressure_end_bar'])} bar "
            f"(max {fmt(row['pressure_max_bar'])})" for row in measures["phases"]]


def journal_text(measures: dict[str, Any]) -> str:
    """Bloc texte des mesures du journal, une mesure par ligne."""
    lines = ["mesures du journal :", *("  " + line for line in journal_phase_lines(measures))]
    lines += [f"  {group} · {label} : {value}" for group, label, value in journal_rows(measures)]
    return "\n".join(lines)


def journal_section(measures: dict[str, Any]) -> str:
    """Section HTML « Mesures du journal »."""
    phase_rows = "".join(
        f"<tr><th scope=\"row\">{html.escape(row['phase'])}</th><td>{fmt(row['start_s'])} s</td>"
        f"<td>{fmt(row['duration_s'])} s</td><td>{fmt(row['volume_ml'], 1)} ml</td>"
        f"<td>{fmt(row['flow_ml_s'])} ml/s</td>"
        f"<td>{fmt(row['pressure_start_bar'])} → {fmt(row['pressure_end_bar'])} bar "
        f"(max {fmt(row['pressure_max_bar'])})</td></tr>" for row in measures["phases"])
    groups: dict[str, list[str]] = {}
    for group, label, value in journal_rows(measures):
        groups.setdefault(group, []).append(
            f"<tr><th scope=\"row\">{html.escape(label)}</th><td>{html.escape(value)}</td></tr>")
    tables = "".join(
        f"<h3>{html.escape(group)}</h3><div class=\"table-wrap\"><table style=\"min-width:0\">"
        f"<tbody>{''.join(rows)}</tbody></table></div>" for group, rows in groups.items())
    return f"""
  <section aria-labelledby="journal-title">
    <h2 id="journal-title">Mesures du journal</h2>
    <div class="table-wrap"><table>
      <thead><tr><th>Phase</th><th>Début</th><th>Durée</th><th>Δ volume</th><th>Débit</th><th>Pression début → fin</th></tr></thead>
      <tbody>{phase_rows}</tbody>
    </table></div>
    {tables}
  </section>
"""


def render_report(capture: dict[str, Any], source: Path, weight_flow_window_s: float = 2.0,
                  target_pressure_bar: float | None = None, dose_g: float | None = None) -> str:
    target_pressure_bar = resolve_target_pressure(capture, target_pressure_bar)
    samples: list[dict[str, Any]] = capture["samples"]
    if not samples:
        raise RuntimeError("la capture ne contient aucun échantillon")
    duration_s = capture_duration_s(capture)
    taken_at = capture_datetime(capture, source)
    date_text = taken_at.strftime("%d.%m.%Y à %H:%M:%S %Z (UTC%z)") if taken_at else "date inconnue"
    stop_index = first_pump_stop(samples)
    stop_sample = samples[stop_index] if stop_index is not None else samples[-1]
    stop_s = number(stop_sample.get("t_ms")) / 1000
    hydraulic_start_index = next(
        (index for index, sample in enumerate(samples)
         if sample.get("mode") != "thermal_preheat"),
        0,
    )
    hydraulic_start_s = number(samples[hydraulic_start_index].get("t_ms")) / 1000
    hydraulic_duration_s = max(0.0, stop_s - hydraulic_start_s)
    origin = ORIGIN_LABELS.get(str(capture.get("origin", "")), str(capture.get("origin", "capture")))
    pressure_max = extrema(samples, "pressure_bar", signal="pressure")
    filling_flow_candidates = [
        (number(sample.get("flow_ml_s")), number(sample.get("t_ms")) / 1000)
        for sample in samples if sample.get("mode") == "filling" and valid(sample, "flow")
    ]
    filling_flow_candidates = [item for item in filling_flow_candidates if math.isfinite(item[0])]
    filling_flow_max = max(filling_flow_candidates, default=None, key=lambda item: item[0])
    elapsed_s = [number(sample.get("t_ms")) / 1000 for sample in samples]
    weights_g = [number(sample.get("weight_g")) for sample in samples]
    cup_flows = cup_flow_series(samples, weight_flow_window_s)
    cup_flow_candidates = [flow for time_s, flow in zip(elapsed_s, cup_flows)
                           if time_s <= stop_s and math.isfinite(flow)]
    cup_flow_max = max(cup_flow_candidates, default=float("nan"))
    stop_weight_g = number(stop_sample.get("weight_g"))
    cup_flow_average = ((stop_weight_g - weights_g[hydraulic_start_index]) / hydraulic_duration_s
                        if hydraulic_duration_s > 0 and math.isfinite(stop_weight_g)
                        and math.isfinite(weights_g[hydraulic_start_index])
                        else float("nan"))
    phase_names = [mode_label(item[4]) for item in phase_ranges(samples, duration_s)]
    hydraulic_samples = samples[hydraulic_start_index:]
    pressure_invalid_s = invalid_duration_s(hydraulic_samples, "pressure", stop_s)
    pressure_invalid_pct = (100 * pressure_invalid_s / hydraulic_duration_s
                            if hydraulic_duration_s > 0 else 0.0)
    active_phase_names = [name for name in phase_names if name != mode_label("cooldown")]
    cooldown_s = max(0.0, duration_s - stop_s)
    summary = (
        f"Cette {origin} parcourt {' → '.join(active_phase_names)} et s’arrête après {stop_s:.2f} s "
        f"({hydraulic_duration_s:.2f} s depuis le démarrage de la pompe). "
        f"Le poids est de {fmt(stop_weight_g, 1)} g au stop ; les variations pendant la récupération "
        f"ne sont pas utilisées. La pression est invalide pendant {pressure_invalid_s:.2f} s "
        f"({pressure_invalid_pct:.1f} % du temps d’infusion)."
    )
    hero_cards = shot_cards(shot_summary(samples, target_pressure_bar), target_pressure_bar)
    stop_index = first_pump_stop(samples)
    scace_cup = cup_weighted_temperature(samples, stop_index, "scace") if stop_index is not None else None
    if scace_cup is not None:
        hero_cards.append(metric_card("SCACE en tasse", f"{fmt(scace_cup[1])} °C",
                                      f"sonde du panier pondérée par la tasse, {fmt(scace_cup[0], 1)} g"))
    diagnostic_cards = [
        resistance_card(puck_resistance(samples, target_pressure_bar), target_pressure_bar,
                        dose_g, profile_dose_g(capture), is_phased(samples)),
        metric_card("Débit tasse", f"{fmt(cup_flow_average)} / {fmt(cup_flow_max)} g/s",
                    f"moyen / maximum avant stop, lissé sur {weight_flow_window_s:g} s"),
        metric_card("Pression maximale", f"{fmt(pressure_max[0])} bar" if pressure_max else "—",
                    f"valide, à t = {pressure_max[1]:.2f} s" if pressure_max else "mesure valide absente"),
        metric_card("Pression valide", f"{100 - pressure_invalid_pct:.1f} %",
                    f"{pressure_invalid_s:.2f} s invalides"),
        metric_card("Débit de remplissage", f"{fmt(filling_flow_max[0])} ml/s" if filling_flow_max else "—",
                    f"débitmètre, max à t = {filling_flow_max[1]:.2f} s" if filling_flow_max else "mesure absente"),
    ]
    target_flow = profile_target_flow_g_s(capture)
    if math.isfinite(target_flow):
        diagnostic_cards.append(metric_card("Cible débit", target_flow_text(target_flow),
                                            "profil, après la première goutte"))
    if card := enclosure_card(capture):
        diagnostic_cards.append(card)
    dropped = int(number(capture.get("dropped_samples"))) if math.isfinite(number(capture.get("dropped_samples"))) else 0
    quality = (f"{len(samples)} échantillons à une période annoncée de {capture.get('sample_period_ms', '—')} ms. "
               f"{dropped} échantillon{'s' if dropped != 1 else ''} perdu{'s' if dropped != 1 else ''}. "
               "Les pourcentages de validité ci-dessous portent sur start→stop et sont pondérés par le temps.")
    warning = ("<p class=\"warning\"><strong>Limite d’interprétation :</strong> la capture ne contient pas les seuils "
               "de configuration. Les mesures au changement de mode permettent d’identifier les causes plausibles "
               "(temps, pression ou poids), mais pas de prouver le critère déclencheur lorsqu’ils coïncident.</p>")
    escaped_source = html.escape(str(source))
    return f"""<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rapport CoffeeFlow · {html.escape(date_text)}</title>
  <script src="https://cdn.plot.ly/plotly-4.1.1.min.js" charset="utf-8"></script>
  <style>
    :root {{ color-scheme: light; --ink:#202124; --muted:#687076; --line:#dfe3e6; --paper:#fff; --wash:#f5f7f7; --accent:#7a4e2d; }}
    * {{ box-sizing:border-box; }}
    body {{ margin:0; background:#eef0ef; color:var(--ink); font:15px/1.5 system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif; }}
    main {{ max-width:1500px; margin:0 auto; background:var(--paper); min-height:100vh; padding:44px clamp(20px,4vw,64px) 72px; }}
    h1 {{ margin:0 0 4px; font-size:clamp(28px,4vw,46px); letter-spacing:-.035em; }}
    h2 {{ margin:42px 0 12px; font-size:22px; }}
    p {{ max-width:1000px; }} .lede {{ font-size:18px; margin:20px 0 24px; }}
    .meta {{ color:var(--muted); display:flex; flex-wrap:wrap; gap:8px 24px; }}
    .metrics {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(180px,1fr)); gap:12px; margin:24px 0; }}
    .hero-metrics {{ grid-template-columns:repeat(3,1fr); }}
    .hero-metrics .metric {{ padding:20px; border-color:#cbb8a9; background:#faf7f4; }}
    .hero-metrics .metric strong {{ font-size:clamp(24px,3vw,34px); }}
    .metric {{ background:var(--wash); border:1px solid var(--line); border-radius:10px; padding:14px 16px; }}
    .metric span,.metric small {{ display:block; color:var(--muted); }} .metric strong {{ display:block; font-size:22px; margin:3px 0; }}
    .plot {{ overflow-x:auto; border:1px solid var(--line); border-radius:12px; padding:10px; background:white; }}
    #capture-plot {{ width:100%; min-width:760px; }}
    .plot-controls {{ min-width:760px; display:grid; grid-template-columns:max-content minmax(260px,520px); gap:5px 18px; align-items:center; padding:10px 16px 0; }}
    .plot-controls output {{ display:inline-block; min-width:62px; margin-left:8px; color:var(--accent); font-variant-numeric:tabular-nums; }}
    .plot-controls input {{ width:100%; accent-color:var(--accent); }} .plot-controls small {{ grid-column:1 / -1; }}
    .table-wrap {{ overflow-x:auto; border:1px solid var(--line); border-radius:10px; }}
    table {{ width:100%; border-collapse:collapse; min-width:850px; }}
    th,td {{ padding:10px 12px; border-bottom:1px solid var(--line); text-align:left; vertical-align:top; white-space:nowrap; }}
    thead th {{ background:var(--wash); color:#4f575c; font-size:12px; letter-spacing:.04em; text-transform:uppercase; }}
    tbody tr:last-child th,tbody tr:last-child td {{ border-bottom:0; }} tbody th {{ font-weight:600; }}
    tr.transition {{ background:#fff9e8; }} tr.signal-warning {{ background:#fff0f0; }} tr.cooldown {{ color:var(--muted); background:#fafafa; }} .mode {{ padding:3px 7px; background:#eceff1; border-radius:5px; }}
    small {{ color:var(--muted); }} .warning {{ border-left:4px solid #d09b33; background:#fff9e8; padding:12px 16px; }}
    details {{ margin-top:14px; color:var(--muted); }} details ul {{ columns:3 180px; }} code {{ overflow-wrap:anywhere; }}
    @media (max-width:700px) {{ .hero-metrics {{ grid-template-columns:1fr; }} }}
    @media print {{ body {{ background:white; }} main {{ padding:0; }} .plot {{ break-inside:avoid; }} }}
  </style>
</head>
<body><main>
  <header>
    <h1>Rapport d’{html.escape(origin)} CoffeeFlow</h1>
    <div class="meta"><span>{html.escape(date_text)}</span><span>cycle {stop_s:.2f} s · hydraulique {hydraulic_duration_s:.2f} s</span><span>récupération technique {cooldown_s:.2f} s</span></div>
    <p class="lede">{html.escape(summary)}</p>
    <div class="metrics hero-metrics">{''.join(hero_cards)}</div>
    <div class="metrics">{''.join(diagnostic_cards)}</div>
  </header>
{journal_section(journal_measures(capture, target_pressure_bar, dose_g))}
{guided_session_block(capture)}
  <section aria-labelledby="graph-title">
    <h2 id="graph-title">Mesures</h2>
    <p><small>Survolez pour lire les valeurs, tirez horizontalement pour zoomer et double-cliquez pour réinitialiser. Les segments rouges pointillés relient deux mesures de pression valides séparées par une indisponibilité ; ils ne représentent pas des mesures intermédiaires. Les légendes sont cliquables.</small></p>
    <div class="plot">{interactive_plot(capture, weight_flow_window_s, target_pressure_bar)}</div>
  </section>

  <section aria-labelledby="reading-title">
    <h2 id="reading-title">Lecture textuelle</h2>
    <p>{html.escape(textual_reading(samples, duration_s, weight_flow_window_s))}</p>
    {warning}
  </section>

  <section aria-labelledby="phases-title">
    <h2 id="phases-title">Chronologie des phases</h2>
    <p>Les phases jusqu’au stop constituent l’infusion. La ligne récupération, atténuée, correspond uniquement à la fenêtre technique post-arrêt.</p>
    <div class="table-wrap"><table>
      <thead><tr><th>Phase</th><th>Intervalle</th><th>Durée</th><th>Pression</th><th>Poids</th><th>Volume</th><th>Température</th></tr></thead>
      <tbody>{phase_table(samples, duration_s)}</tbody>
    </table></div>
  </section>

  <section aria-labelledby="balance-title">
    <h2 id="balance-title">Bilan par phase et repères</h2>
    <p>Commande intégrée en tenant chaque mesure jusqu’à la suivante ; 1 %·s vaut 12 J. SSR : temps à l’état ON × 1 200 W. Fin de phase lue sur le premier échantillon de la phase suivante. Repères comptés depuis le premier échantillon du remplissage, récupération exclue.</p>
    <pre style="overflow-x:auto">{html.escape(text_phase_table(samples, duration_s))}

{html.escape(text_events(samples))}</pre>
  </section>

  <section aria-labelledby="points-title">
    <h2 id="points-title">Valeurs aux points clés</h2>
    <p>Pour chaque transition, les cellules donnent « dernière valeur avant → première valeur après ». Le temps est celui du premier échantillon portant le nouveau mode. Le repère à 1 s utilise l’échantillon temporellement le plus proche.</p>
    <div class="table-wrap"><table>
      <thead><tr><th>Événement</th><th>Temps</th><th>Mode</th><th>Pression</th><th>Débit tasse</th><th>Volume</th><th>Poids</th><th>Température</th><th>Pompe dem./rapp.</th><th>Chauffage demandé</th><th>SSR</th></tr></thead>
      <tbody>{key_points_table(samples, weight_flow_window_s)}</tbody>
    </table></div>
  </section>

  <section aria-labelledby="quality-title">
    <h2 id="quality-title">Validité des signaux</h2>
    <p>{html.escape(quality)}</p>
    <div class="table-wrap"><table>
      <thead><tr><th>Signal</th><th>Échantillons valides</th><th>Temps valide</th><th>Interruptions</th><th>Temps invalide</th><th>Plus longue</th></tr></thead>
      <tbody>{validity_table(samples, stop_s, hydraulic_start_s)}</tbody>
    </table></div>
    {invalid_pressure_details(samples, stop_s, hydraulic_start_s)}
    <h2>Provenance</h2>
    <p><small>Source : <code>{escaped_source}</code> · schéma <code>{html.escape(str(capture.get('schema', 'inconnu')))}</code>. La capture brute dure {duration_s:.2f} s, dont {cooldown_s:.2f} s après le stop. Le débit tasse exclut la précharge thermique, le cooldown et tout poids négatif ; son calcul ne modifie pas le JSON brut. Sa courbe utilise une dérivée centrée sur {weight_flow_window_s:g} s et son maximum est recherché jusqu’au stop.</small></p>
  </section>
</main></body></html>
"""


def main(argv: Iterable[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path, help="fichier JSON produit par download_hf_capture.py")
    parser.add_argument("--output", type=Path, help="fichier HTML (défaut : même nom que la capture)")
    parser.add_argument("--weight-flow-window-s", type=float, default=2.0,
                        help="fenêtre centrée du débit balance, en secondes (défaut : 2)")
    parser.add_argument("--target-pressure-bar", type=float, default=None,
                        help="pression cible de la recette ; l'infusion part de cette valeur − 1 bar "
                             "(défaut : 9 ; captures v4 : lue dans le profil)")
    parser.add_argument("--dose-g", type=float,
                        help="dose pesée ; ramène la résistance à la dose du profil")
    args = parser.parse_args(argv)
    output = args.output or args.capture.with_suffix(".html")
    try:
        capture = validate_capture(json.loads(args.capture.read_text(encoding="utf-8")))
        target_pressure_bar = resolve_target_pressure(capture, args.target_pressure_bar)
        report = render_report(capture, args.capture, args.weight_flow_window_s, target_pressure_bar,
                               args.dose_g)
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(report, encoding="utf-8")
    except (OSError, json.JSONDecodeError, RuntimeError, ValueError) as error:
        print(f"erreur: {error}", file=sys.stderr)
        return 1
    print(f"rapport écrit dans {output}")
    plateau = puck_resistance(capture["samples"], target_pressure_bar)
    print("résistance au plateau : " + (resistance_text(plateau, args.dose_g, profile_dose_g(capture))
                                        if plateau else "pas de plateau mesurable"))
    print(journal_text(journal_measures(capture, target_pressure_bar, args.dose_g)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
