#!/usr/bin/env -S uv run
# /// script
# requires-python = ">=3.10"
# ///
"""Simule en boucle fermée la régulation de débit en cascade de l'infusion.

Portage de la cascade de ``Machine::tick`` (screen-core/src/machine.rs) sur le
PI de pression : la cascade démarre à la première goutte (0,3 g) une fois la
pression montée à 90 % du plafond, et garde la main ensuite ; débit tasse par
filtre complémentaire (balance sur 1,5 s + écart Digmesa courant / moyen,
compliance retirée ; ``--estimator ratio`` rejoue l'ancien rapport tasse /
Digmesa), consigne de pression = pression / débit tasse × débit visé, bornée à
[2/3 × target_pressure, target_pressure]. ``--activation 0 --floor 0.111``
rejoue la cascade d'avant 0.5.14 (départ à la goutte, plancher de 1 bar pour
9 bar). Cible 0 = régulation désactivée = PI de pression seul.

Mesures modélisées comme sur la machine :

- Digmesa : volume amont net quantifié à 1/2490 L, front daté à la ms (u16)
  par la carte capteurs, état envoyé toutes les 100 ms ; l'écran garde
  l'historique (16 entrées, purgé après 1 s sans front), lit le débit sur les
  N dernières impulsions et le borne par (ml/impulsion) / (temps depuis le
  dernier front reçu), comme ``control_flow_ml_s`` (core.rs) ;
- balance : 0,1 g, ~10 Hz, retard configurable (0,3 s) entre la sortie de la
  galette et le poids ; première goutte quand la galette est saturée :
  poids = volume sorti de la galette − volume de saturation. Le volume de
  saturation de chaque capture est le volume net entré dans la galette (volume
  Digmesa moins compliance × variation de pression) jusqu'à sa première
  goutte, moins 0,3 g : il vaut ≈ 1 à 22 ml selon la mouture, la pré-infusion
  ayant déjà mouillé la galette (``--vsat`` impose une valeur unique).

Galette : la résistance R(t) en bar·s/g est relue de chaque capture comme
pression / débit entrant (Digmesa − compliance × dP/dt, 1,5 s centrées), et non
comme pression / débit tasse : la galette garde une partie de l'eau entrée
longtemps après la première goutte (puck qui gonfle, haut du groupe : 2 ml/s
entrent pour 0,8 g/s qui sortent à 3 s sur 261118-081647). Ce stockage S(t) =
volume entré − poids (décalé du retard de la balance) est rejoué lui aussi :
poids simulé = volume sorti − S, sans jamais décroître. Avant la goutte S est
le volume de saturation. La ligne de temps de la capture est recalée sur la
première goutte simulée (avant : R figé à sa dernière valeur d'avant-goutte ;
après : temps écoulé depuis la goutte simulée). Le modèle de pompe est celui de simulate_brew_pressure.py.
Départ : instant d'entrée en infusion de la capture, pression et vitesse
mesurées, rampe de 2,5 s depuis la pré-infusion du profil. L'historique du
Digmesa repart vide (l'écran a en vrai les impulsions de la pré-infusion).

Captures : uniquement des infusions à la pompe à engrenage. La MPB003 est
montée depuis le 14 novembre 2026 ; sa première infusion est
``captures/261115-214106.json``. Par défaut : ``origin == "brew"`` et nom ≥
261115-214106 (10 fichiers jusqu'à 261120-074705) ; les précédentes sont des
infusions à la pompe vibrante ou des purges de banc. Des fichiers explicites
passés en argument remplacent la règle.

Exemples :
    uv run firmware/analysis/simulate_flow_control.py
    uv run firmware/analysis/simulate_flow_control.py --targets 1.2 --plot /tmp/f.html \\
        captures/261119-094236.json
    uv run firmware/analysis/simulate_flow_control.py --sweep
"""

from __future__ import annotations

import argparse
import bisect
import json
import math
import random
import statistics
import sys
from collections import deque
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from simulate_brew_pressure import (  # noqa: E402
    ACTIVATION_FRACTION, KI_PCT_PER_BAR_SECOND, KP_PCT_PER_BAR, MAX_INTEGRATION_S,
    PUMP_FLOOR_PCT, REGULATIONS, SLOPE_MAX_SPAN_S, STEP_S, Plant, clamp, round_half_away,
)

FIRST_GEAR_CAPTURE = "261115-214106"
CAPTURES_DIR = Path(__file__).resolve().parents[2] / "captures"

PULSES_PER_LITER = 2490.0
ML_PER_PULSE = 1000.0 / PULSES_PER_LITER
FLOW_RUN_GAP_MS = 1000
FLOW_HISTORY_CAPACITY = 16
STATUS_PERIOD_STEPS = 20  # 100 ms
TICK_PERIOD_STEPS = 10  # 50 ms
CLOCK_OFFSET_MS = 100_000  # horloge de l'écran : jamais 0 (0 = « pas de goutte »)

BREW_RAMP_STEP_PCT = 5
BREW_RAMP_DURATION_MS = 2500
KD_PCT_PER_BAR_PER_S = REGULATIONS["0.5.6"].kd_pct_per_bar_per_s
SLOPE_MAX_SPAN_MS = int(SLOPE_MAX_SPAN_S * 1000)
MAX_INTEGRATION_MS = int(MAX_INTEGRATION_S * 1000)
MINIMUM_BREW_PUMP_PCT = int(PUMP_FLOOR_PCT)


@dataclass(frozen=True)
class Tuning:
    """Constantes de la cascade de machine.rs."""

    first_drop_g: float = 0.3
    compliance_ml_per_bar: float = 0.45
    time_constant_s: float = 2.0
    # Anticipation de la pente : constante de temps de l'estimateur de pente
    # de la pression voulue (0 = pas d'anticipation, filtre du premier ordre).
    rate_time_constant_s: float = 6.0
    max_rate_bar_s: float = 2.0
    # La pente ne s'apprend que si la consigne est à moins de cet écart de la
    # pression voulue (0 = toujours) : un échelon ne la lance pas.
    rate_gate_bar: float = 0.0
    # Plancher de la consigne, en fraction du plafond (FLOW_MIN_PRESSURE_FRACTION).
    min_pressure_fraction: float = 2.0 / 3.0
    # Départ de la cascade : première goutte et pression à cette fraction du
    # plafond (FLOW_CONTROL_ACTIVATION_FRACTION) ; 0 = à la goutte seule.
    activation_fraction: float = 0.9
    min_measured_g_s: float = 0.3
    cup_ratio_settle_ms: int = 3000
    cup_ratio_window_ms: int = 2000
    cup_ratio_anchor_period_ms: int = 250
    cup_ratio_time_constant_s: float = 3.0
    cup_ratio_min: float = 0.9
    cup_ratio_max: float = 1.1
    cup_ratio_max_slope_bar_s: float = 1.0
    cup_ratio_min_volume_ml: float = 1.5
    control_pulses: int = 3  # CONTROL_FLOW_PULSES (core.rs)
    # « complementary » : filtre complémentaire balance + Digmesa (machine.rs
    # actuel) ; « ratio » : ancien rapport tasse / Digmesa, gardé pour comparer.
    estimator: str = "complementary"
    cup_flow_window_ms: int = 1500
    cup_flow_min_window_ms: int = 1000
    cup_flow_anchor_period_ms: int = 250

    @property
    def cup_flow_anchors(self) -> int:
        return self.cup_flow_window_ms // self.cup_flow_anchor_period_ms

    @property
    def cup_ratio_anchors(self) -> int:
        return self.cup_ratio_window_ms // self.cup_ratio_anchor_period_ms + 1


@dataclass(frozen=True)
class Config:
    target_pressure_bar: float = 9.0
    target_flow_g_s: float = 0.0
    brew_pump_pct: int = 100
    preinfusion_pump_pct: int = 100
    target_weight_g: float = 20.0
    stop_lead_g: float = 1.0

    @property
    def stop_weight_g(self) -> float:
        return self.target_weight_g - self.stop_lead_g


@dataclass
class Input:
    weight_g: float
    pressure_bar: float
    pressure_valid: bool
    pressure_sample_ms: int
    flow_ml_s: float
    flow_valid: bool
    volume_ml: float


class Machine:
    """Portage de l'infusion de ``Machine::tick`` : rampe, PI, cascade de débit.
    Entre en infusion à la construction ; ``tick`` renvoie la commande de pompe
    en %, ou ``None`` une fois le poids d'arrêt atteint."""

    def __init__(self, config: Config, tuning: Tuning, now_ms: int, weight_g: float = 0.0):
        self.config, self.tuning = config, tuning
        self.starting_weight_g = weight_g
        self.finished = False
        self.phase_started_ms = now_ms
        target_pct = self.target_pump_pct()
        self.ramp_start_pct = clamp(config.preinfusion_pump_pct, MINIMUM_BREW_PUMP_PCT, target_pct)
        self.pump_pct = int(self.ramp_start_pct)
        self.ramp_active = self.pump_pct < target_pct
        self.ramp_step_period_ms = 0
        if self.ramp_active:
            steps = -(-(target_pct - self.ramp_start_pct) // BREW_RAMP_STEP_PCT)
            self.ramp_step_period_ms = BREW_RAMP_DURATION_MS // steps
        self.control_active = False
        self.integral_pct = float(self.pump_pct)
        self.last_control_ms = now_ms
        self.history: list[tuple[int, float]] = []
        self.derivative_active = True
        self.last_sample_ms = 0
        self.setpoint_bar = config.target_pressure_bar
        self.setpoint_rate_bar_s = 0.0
        self.first_drop_ms = 0
        self.flow_control_started = False
        self.slope_bar_s = 0.0
        self.last_flow_control_ms = now_ms
        self.cup_ratio = 1.0
        self.anchors: list[tuple[int, float, float]] = []
        self.flow_anchors: list[tuple[int, float, float, float]] = []

    def record_cup_flow_anchor(self, now_ms: int, inp: Input) -> None:
        t = self.tuning
        due = (not self.flow_anchors
               or now_ms - self.flow_anchors[-1][0] >= t.cup_flow_anchor_period_ms)
        if not due or not inp.pressure_valid:
            return
        anchor = (now_ms, inp.weight_g, inp.volume_ml, inp.pressure_bar)
        if len(self.flow_anchors) == t.cup_flow_anchors:
            self.flow_anchors = self.flow_anchors[1:] + [anchor]
        else:
            self.flow_anchors.append(anchor)

    def cup_flow_g_s(self, now_ms: int, inp: Input) -> float | None:
        """Filtre complémentaire : débit balance sur la fenêtre + (Digmesa
        courant − Digmesa moyen), compliance retirée des deux."""
        if not self.flow_anchors:
            return None
        t0, w0, v0, p0 = self.flow_anchors[0]
        span_ms = now_ms - t0
        if span_ms < self.tuning.cup_flow_min_window_ms:
            return None
        span_s = span_ms / 1000.0
        c = self.tuning.compliance_ml_per_bar
        scale = (inp.weight_g - w0) / span_s
        mean = (inp.volume_ml - v0 - c * (inp.pressure_bar - p0)) / span_s
        now = inp.flow_ml_s - c * self.slope_bar_s
        return max(scale + now - mean, 0.0)

    def floor_bar(self) -> float:
        return self.config.target_pressure_bar * self.tuning.min_pressure_fraction

    def target_pump_pct(self) -> int:
        return max(self.config.brew_pump_pct, MINIMUM_BREW_PUMP_PCT)

    def flow_control_enabled(self) -> bool:
        return self.config.target_flow_g_s > 0.0

    def update_cup_ratio(self, now_ms: int, inp: Input) -> None:
        t = self.tuning
        due = not self.anchors or now_ms - self.anchors[-1][0] >= t.cup_ratio_anchor_period_ms
        if not due:
            return
        anchor = (now_ms, inp.weight_g, inp.volume_ml)
        if len(self.anchors) == t.cup_ratio_anchors:
            self.anchors = self.anchors[1:] + [anchor]
        else:
            self.anchors.append(anchor)
        if (len(self.anchors) < t.cup_ratio_anchors
                or now_ms - self.first_drop_ms < t.cup_ratio_settle_ms
                or abs(self.slope_bar_s) > t.cup_ratio_max_slope_bar_s):
            return
        _, w0, v0 = self.anchors[0]
        _, w1, v1 = anchor
        volume_ml = v1 - v0
        if volume_ml < t.cup_ratio_min_volume_ml:
            return
        observed = clamp((w1 - w0) / volume_ml, t.cup_ratio_min, t.cup_ratio_max)
        dt_s = t.cup_ratio_anchor_period_ms / 1000.0
        self.cup_ratio += (observed - self.cup_ratio) * (dt_s / t.cup_ratio_time_constant_s)

    def update_flow_control(self, now_ms: int, inp: Input) -> None:
        t, c = self.tuning, self.config
        floor_bar = self.floor_bar()
        dt_s = (now_ms - self.last_flow_control_ms) / 1000.0
        self.last_flow_control_ms = now_ms
        if not inp.flow_valid or not inp.pressure_valid:
            return
        if t.estimator == "complementary":
            cup_g_s = self.cup_flow_g_s(now_ms, inp)
            if cup_g_s is None:
                return
        else:
            puck_ml_s = max(inp.flow_ml_s - t.compliance_ml_per_bar * max(self.slope_bar_s, 0.0), 0.0)
            cup_g_s = puck_ml_s * self.cup_ratio
        if cup_g_s < t.min_measured_g_s:
            wanted_bar = c.target_pressure_bar
        else:
            wanted_bar = clamp(inp.pressure_bar / cup_g_s * c.target_flow_g_s,
                               floor_bar, c.target_pressure_bar)
        error_bar = wanted_bar - self.setpoint_bar
        if t.rate_time_constant_s > 0.0 and (t.rate_gate_bar <= 0.0 or abs(error_bar) < t.rate_gate_bar):
            # Filtre du second ordre : la pente suit celle de la pression
            # voulue, ce qui annule le retard d'un premier ordre sur une rampe.
            self.setpoint_rate_bar_s = clamp(
                self.setpoint_rate_bar_s
                + error_bar * dt_s / (t.time_constant_s * t.rate_time_constant_s),
                -t.max_rate_bar_s, t.max_rate_bar_s)
        step = error_bar * min(dt_s / t.time_constant_s, 1.0) + self.setpoint_rate_bar_s * dt_s
        self.setpoint_bar = clamp(self.setpoint_bar + step, floor_bar, c.target_pressure_bar)
        at_bound = (self.setpoint_bar <= floor_bar and self.setpoint_rate_bar_s < 0.0) or \
            (self.setpoint_bar >= c.target_pressure_bar and self.setpoint_rate_bar_s > 0.0)
        if at_bound:
            self.setpoint_rate_bar_s = 0.0

    def record_pressure(self, sample_ms: int, pressure_bar: float) -> float | None:
        slope = None
        if len(self.history) == 2:
            oldest_ms, oldest_bar = self.history[0]
            span_ms = sample_ms - oldest_ms
            if 0 < span_ms <= SLOPE_MAX_SPAN_MS:
                slope = (pressure_bar - oldest_bar) / (span_ms / 1000.0)
        self.history = (self.history + [(sample_ms, pressure_bar)])[-2:]
        return slope

    def tick(self, now_ms: int, inp: Input) -> int | None:
        if self.finished:
            return None
        if inp.weight_g - self.starting_weight_g >= self.config.stop_weight_g:
            self.finished = True
            return None
        new_sample = inp.pressure_valid and inp.pressure_sample_ms != self.last_sample_ms
        slope_now = None
        if new_sample:
            self.last_sample_ms = inp.pressure_sample_ms
            slope_now = self.record_pressure(inp.pressure_sample_ms, inp.pressure_bar)
            if slope_now is not None:
                self.slope_bar_s = slope_now
        if self.flow_control_enabled():
            if self.tuning.estimator == "complementary":
                self.record_cup_flow_anchor(now_ms, inp)
            if (self.first_drop_ms == 0
                    and inp.weight_g - self.starting_weight_g >= self.tuning.first_drop_g):
                self.first_drop_ms = now_ms
            if (not self.flow_control_started and self.first_drop_ms != 0 and inp.pressure_valid
                    and inp.pressure_bar
                    >= self.config.target_pressure_bar * self.tuning.activation_fraction):
                self.flow_control_started = True
                self.last_flow_control_ms = now_ms
            if self.flow_control_started:
                if self.tuning.estimator == "ratio":
                    self.update_cup_ratio(now_ms, inp)
                self.update_flow_control(now_ms, inp)
        if self.ramp_active:
            target_pct = self.target_pump_pct()
            steps = (now_ms - self.phase_started_ms) // self.ramp_step_period_ms
            self.pump_pct = int(min(self.ramp_start_pct + steps * BREW_RAMP_STEP_PCT, target_pct))
            error_bar = self.setpoint_bar - inp.pressure_bar
            minimum_bumpless = MINIMUM_BREW_PUMP_PCT + KP_PCT_PER_BAR * error_bar
            ready = (inp.pressure_valid
                     and inp.pressure_bar >= self.setpoint_bar * ACTIVATION_FRACTION
                     and self.pump_pct >= minimum_bumpless)
            if ready:
                self.ramp_active = False
            elif self.pump_pct >= target_pct:
                self.ramp_active = False
                self.integral_pct = float(self.pump_pct)
                self.last_control_ms = now_ms
        if not self.ramp_active and new_sample:
            elapsed_ms = min(now_ms - self.last_control_ms, MAX_INTEGRATION_MS)
            self.last_control_ms = now_ms
            error_bar = self.setpoint_bar - inp.pressure_bar
            floor, ceiling = float(MINIMUM_BREW_PUMP_PCT), float(self.target_pump_pct())
            if self.control_active and slope_now is not None and slope_now <= 0.0:
                self.derivative_active = False
            derivative_pct = (KD_PCT_PER_BAR_PER_S * (slope_now or 0.0)
                              if self.derivative_active else 0.0)
            if not self.control_active and inp.pressure_bar >= self.setpoint_bar * ACTIVATION_FRACTION:
                self.control_active = True
                self.integral_pct = clamp(self.pump_pct - KP_PCT_PER_BAR * error_bar, floor, ceiling)
            elif self.control_active:
                proportional = KP_PCT_PER_BAR * error_bar
                candidate = self.integral_pct + KI_PCT_PER_BAR_SECOND * error_bar * (elapsed_ms / 1000.0)
                output = proportional + candidate - derivative_pct
                winds_up_high = output > ceiling and error_bar > 0.0
                winds_up_low = output < floor and error_bar < 0.0
                if not winds_up_high and not winds_up_low:
                    self.integral_pct = clamp(candidate, floor, ceiling)
            if self.control_active:
                output = clamp(KP_PCT_PER_BAR * error_bar + self.integral_pct - derivative_pct,
                               floor, ceiling)
                self.pump_pct = round_half_away(output)
        return self.pump_pct


# --- chaîne de mesure du débit -------------------------------------------------

class DigmesaSensor:
    """Compteur d'impulsions de la carte capteurs : front daté à la ms (u16)."""

    def __init__(self, rng: random.Random):
        self.pulses_f = 1000.0 + rng.random()
        self.count = int(self.pulses_f)
        self.last_edge_ms = 0

    def advance(self, volume_step_ml: float, t_prev_s: float, dt_s: float) -> None:
        before = self.pulses_f
        self.pulses_f += volume_step_ml / ML_PER_PULSE
        for k in range(int(before) + 1, int(self.pulses_f) + 1):
            edge_s = t_prev_s + dt_s * (k - before) / (self.pulses_f - before)
            self.last_edge_ms = int(round(edge_s * 1000.0)) & 0xFFFF
        self.count = int(self.pulses_f)


class ScreenFlow:
    """``on_status_flow`` et ``control_flow_ml_s`` de core.rs."""

    def __init__(self, pulses: int):
        self.pulses = pulses
        self.history: list[tuple[int, int]] = []
        self.last_edge_received_s: float | None = None
        self.pulse_count = 0

    def on_status(self, now_s: float, count: int, edge_ms: int) -> None:
        changed = (not self.history or count != self.pulse_count
                   or edge_ms != self.history[-1][1])
        if self.history and count < self.pulse_count:
            self.history.clear()
        if (changed and self.last_edge_received_s is not None
                and (now_s - self.last_edge_received_s) * 1000.0 > FLOW_RUN_GAP_MS):
            self.history.clear()
        self.pulse_count = count
        if changed:
            if len(self.history) == FLOW_HISTORY_CAPACITY:
                self.history.pop(0)
            self.history.append((count, edge_ms))
            self.last_edge_received_s = now_s

    def volume_ml(self) -> float:
        return self.pulse_count * ML_PER_PULSE

    def control_flow_ml_s(self, now_s: float) -> float | None:
        if not self.history:
            return None
        latest = self.history[-1]
        anchor = next((s for s in reversed(self.history) if latest[0] - s[0] >= self.pulses), None)
        if anchor is None:
            return None
        delta_ms = (latest[1] - anchor[1]) & 0xFFFF
        if delta_ms == 0:
            return None
        rate = (latest[0] - anchor[0]) * ML_PER_PULSE * 1000.0 / delta_ms
        since_edge_s = now_s - self.last_edge_received_s
        return min(rate, ML_PER_PULSE / since_edge_s) if since_edge_s > 0.0 else rate


# --- galette rejouée depuis une capture ----------------------------------------

GEAR_PUMP_MIN_FLOW_G_S = 0.05
RESISTANCE_RANGE = (0.3, 60.0)


def interp(xs: list[float], ys: list[float], x: float) -> float:
    if x <= xs[0]:
        return ys[0]
    if x >= xs[-1]:
        return ys[-1]
    i = bisect.bisect_right(xs, x)
    f = (x - xs[i - 1]) / (xs[i] - xs[i - 1])
    return ys[i - 1] + f * (ys[i] - ys[i - 1])


def window_slope(xs: list[float], ys: list[float], x: float, half_s: float) -> float:
    """Pente de ys sur [x − half, x + half], tronquée aux bornes de la série."""
    lo, hi = max(x - half_s, xs[0]), min(x + half_s, xs[-1])
    if hi - lo < 1e-6:
        return 0.0
    return (interp(xs, ys, hi) - interp(xs, ys, lo)) / (hi - lo)


@dataclass
class Puck:
    name: str
    t_s: list[float]  # depuis l'entrée en infusion
    resistance: list[float]  # bar·s/g, sur le débit entrant
    storage_ml: list[float]  # volume retenu par la galette : entré − poids
    first_drop_s: float
    v_sat_ml: float
    start_bar: float
    start_rpm: float
    preinfusion_pct: int
    target_pressure_bar: float
    # Série mesurée, pour comparaison
    pressure_bar: list[float]
    weight_g: list[float]
    command_pct: list[float]

    def resistance_at(self, tau_s: float) -> float:
        return interp(self.t_s, self.resistance, tau_s)

    def storage_at(self, tau_s: float) -> float:
        return interp(self.t_s, self.storage_ml, tau_s)


def is_gear_brew(path: Path) -> bool:
    if path.stem < FIRST_GEAR_CAPTURE:
        return False
    try:
        return json.loads(path.read_text()).get("origin") == "brew"
    except (OSError, ValueError):
        return False


def default_captures() -> list[Path]:
    return [p for p in sorted(CAPTURES_DIR.glob("2*.json")) if is_gear_brew(p)]


def load_puck(path: Path, plant: Plant, scale_delay_s: float, v_sat_ml: float | None = None) -> Puck:
    cap = json.loads(path.read_text())
    infusion = [s for s in cap["samples"] if s["mode"] == "infusion"]
    t0 = infusion[0]["t_ms"]
    t = [(s["t_ms"] - t0) / 1000.0 for s in infusion]
    p = [float(s["pressure_bar"]) for s in infusion]
    w = [float(s["weight_g"]) - float(infusion[0]["weight_g"]) for s in infusion]
    v = [float(s["volume_ml"]) - float(infusion[0]["volume_ml"]) for s in infusion]
    cmd = [float(s["pump_pct_commanded"]) for s in infusion]
    # volume net entré dans la galette : Digmesa − compliance × (P − P0)
    inflow_cum = [vi - plant.compliance_ml_per_bar * (pi - p[0]) for vi, pi in zip(v, p)]
    drop_i = next((i for i, wi in enumerate(w) if wi >= Tuning().first_drop_g), len(w) - 1)
    first_drop_s = t[drop_i]
    saturation = max(interp(t, inflow_cum, first_drop_s - scale_delay_s) - w[drop_i], 0.0)
    resistance = [clamp(pi / max(window_slope(t, inflow_cum, ti, 0.75), GEAR_PUMP_MIN_FLOW_G_S),
                        *RESISTANCE_RANGE) for ti, pi in zip(t, p)]
    storage = [inflow_cum[i] - interp(t, w, t[i] + scale_delay_s) for i in range(len(t))]
    pre = cap["profile"].get("preinfusion", {})
    return Puck(path.stem, t, resistance, storage, first_drop_s,
                saturation if v_sat_ml is None else v_sat_ml, p[0],
                float(infusion[0]["pump_rpm"]), int(pre.get("pump_pct", 100)),
                float(cap["profile"]["brew"].get("target_pressure_bar", 9.0)), p, w, cmd)


# --- simulation ---------------------------------------------------------------

@dataclass
class Shot:
    t_s: list[float] = field(default_factory=list)
    pressure_bar: list[float] = field(default_factory=list)
    weight_g: list[float] = field(default_factory=list)
    command_pct: list[float] = field(default_factory=list)
    setpoint_bar: list[float] = field(default_factory=list)
    measured_flow: list[float] = field(default_factory=list)
    cup_ratio: list[float] = field(default_factory=list)
    first_drop_s: float | None = None
    stop_s: float | None = None


def simulate_shot(puck: Puck, target_g_s: float, *, plant: Plant = Plant(),
                  tuning: Tuning = Tuning(), scale_delay_s: float = 0.3,
                  noise_bar: float = 0.02, seed: int = 0, max_s: float = 60.0,
                  cup_per_digmesa: float = 1.0) -> Shot:
    """``cup_per_digmesa`` : rapport vrai poids sorti / volume net compté."""
    rng = random.Random(seed)
    config = Config(target_pressure_bar=puck.target_pressure_bar, target_flow_g_s=target_g_s,
                    preinfusion_pump_pct=puck.preinfusion_pct)
    machine = Machine(config, tuning, CLOCK_OFFSET_MS)
    sensor = DigmesaSensor(rng)
    screen = ScreenFlow(tuning.control_pulses)
    delay_steps = max(1, round(plant.delay_s / STEP_S))
    scale_steps = round(scale_delay_s / STEP_S)
    pending = deque([machine.pump_pct] * delay_steps)
    rpm, pressure = puck.start_rpm, puck.start_bar
    outflow = 0.0  # g sortis de la galette
    outflow_history: list[float] = []
    screen_pressure, pressure_ms = pressure, CLOCK_OFFSET_MS
    screen_weight = true_w = 0.0
    shot = Shot()
    drop_step: int | None = None
    flow_status = None
    for i in range(int(max_s / STEP_S)):
        t = i * STEP_S
        now_ms = CLOCK_OFFSET_MS + int(round(t * 1000))
        if i % STATUS_PERIOD_STEPS == 0:
            screen_pressure = pressure + rng.gauss(0.0, noise_bar)
            pressure_ms = now_ms
        if i % STATUS_PERIOD_STEPS == STATUS_PERIOD_STEPS // 2:
            screen.on_status(t, sensor.count, sensor.last_edge_ms)
        if i % STATUS_PERIOD_STEPS == 6:
            out = outflow_history[i - scale_steps] if i >= scale_steps else 0.0
            stored = puck.v_sat_ml
            if drop_step is not None:
                tau_out = puck.first_drop_s - scale_delay_s + (t - drop_step * STEP_S)
                stored += puck.storage_at(tau_out) - puck.storage_at(puck.first_drop_s - scale_delay_s)
            true_w = max(true_w, out - stored)
            screen_weight = round(true_w * 10.0) / 10.0
        if i % TICK_PERIOD_STEPS == 0:
            flow = screen.control_flow_ml_s(t)
            flow_status = flow
            inp = Input(screen_weight, screen_pressure, True, pressure_ms,
                        flow or 0.0, flow is not None, screen.volume_ml())
            if machine.tick(now_ms, inp) is None:
                shot.stop_s = t
                break
            if machine.first_drop_ms and shot.first_drop_s is None:
                shot.first_drop_s = t
        if i % STATUS_PERIOD_STEPS == 0:
            sim_drop = drop_step is not None
            if not sim_drop and screen_weight >= tuning.first_drop_g:
                drop_step, sim_drop = i, True
                if shot.first_drop_s is None:  # cible 0 : pas de cascade, on note quand même
                    shot.first_drop_s = t
            shot.t_s.append(t)
            shot.pressure_bar.append(pressure)
            shot.weight_g.append(screen_weight)
            shot.command_pct.append(machine.pump_pct)
            shot.setpoint_bar.append(machine.setpoint_bar)
            shot.measured_flow.append(flow_status if flow_status is not None else math.nan)
            shot.cup_ratio.append(machine.cup_ratio)
        pending.append(machine.pump_pct)
        applied = pending.popleft()
        setpoint_rpm = max(plant.rpm_per_pct * applied - plant.rpm_drop_per_bar * pressure, 0.0)
        rpm += (setpoint_rpm - rpm) * STEP_S / plant.motor_tau_s
        net = plant.net_flow_ml_s(rpm, pressure)
        if drop_step is None:
            tau = min(t, puck.first_drop_s - scale_delay_s - 0.01)
        else:
            tau = puck.first_drop_s + (t - drop_step * STEP_S)
        puck_flow = pressure / puck.resistance_at(tau)
        pressure = max(pressure + (net - puck_flow) / plant.compliance_ml_per_bar * STEP_S, 0.0)
        outflow += puck_flow * cup_per_digmesa * STEP_S
        outflow_history.append(outflow)
        sensor.advance(max(net, 0.0) * STEP_S, t, STEP_S)
    if shot.stop_s is None:
        shot.stop_s = shot.t_s[-1]
    return shot


# --- métriques -----------------------------------------------------------------

@dataclass
class Metrics:
    peak_bar: float
    over_ceiling_bar: float
    plateau_pressure: tuple[float, float]
    plateau_setpoint: float | None
    plateau_flow: tuple[float, float]
    first_drop_s: float
    to_stop_s: float
    command_range: float
    command_sd: float
    ceiling_fraction: float
    setpoint_min: float | None  # plus bas niveau de la consigne après la goutte


def cup_flow_series(t, w, times, half_s=1.0):
    return [window_slope(t, w, x, half_s) for x in times]


def metrics(t, p, w, cmd, setpoint, first_drop_s: float, stop_s: float, ceiling: float) -> Metrics:
    start = first_drop_s + 4.0
    if stop_s - start < 3.0:
        start = first_drop_s + 0.5 * (stop_s - first_drop_s)
    idx = [i for i, ti in enumerate(t) if start <= ti <= stop_s] or [len(t) - 1]
    times = [t[i] for i in idx]
    flows = cup_flow_series(t, w, times)
    ps = [p[i] for i in idx]
    cs = [cmd[i] for i in idx]
    after = [pi for ti, pi in zip(t, p) if ti >= first_drop_s]
    sd = lambda xs: statistics.pstdev(xs) if len(xs) > 1 else 0.0
    sps = [setpoint[i] for i in idx] if setpoint else None
    return Metrics(max(after), max(after) - ceiling, (statistics.fmean(ps), sd(ps)),
                   statistics.fmean(sps) if sps else None,
                   (statistics.fmean(flows), sd(flows)), first_drop_s, stop_s - first_drop_s,
                   max(cs) - min(cs), sd(cs),
                   sum(s >= ceiling - 0.05 for s in sps) / len(sps) if sps else math.nan,
                   min((sp for ti, sp in zip(t, setpoint) if ti >= first_drop_s), default=None)
                   if setpoint else None)


def shot_metrics(shot: Shot, ceiling: float) -> Metrics:
    return metrics(shot.t_s, shot.pressure_bar, shot.weight_g, shot.command_pct, shot.setpoint_bar,
                   shot.first_drop_s if shot.first_drop_s is not None else shot.stop_s,
                   shot.stop_s, ceiling)


def real_metrics(puck: Puck) -> Metrics:
    return metrics(puck.t_s, puck.pressure_bar, puck.weight_g, puck.command_pct, None,
                   puck.first_drop_s, puck.t_s[-1], puck.target_pressure_bar)


# --- rapports ------------------------------------------------------------------

def pm(pair: tuple[float, float], digits=2) -> str:
    return f"{pair[0]:.{digits}f}±{pair[1]:.{digits}f}"


def sanity(pucks, args) -> None:
    print("Validation du modèle, cible 0 (PI seul) : simulé / mesuré")
    print(f"{'capture':14s} {'V_sat':>6s} {'goutte s':>9s} {'pic bar':>12s} {'plateau bar':>16s} "
          f"{'débit g/s':>16s} {'goutte→19 g s':>14s}")
    for puck in pucks:
        real = real_metrics(puck)
        sim = shot_metrics(simulate_shot(puck, 0.0, **sim_kwargs(args)), puck.target_pressure_bar)
        print(f"{puck.name:14s} {puck.v_sat_ml:6.1f} "
              f"{sim.first_drop_s:4.1f}/{real.first_drop_s:<4.1f} "
              f"{sim.peak_bar:5.2f}/{real.peak_bar:<5.2f} "
              f"{pm(sim.plateau_pressure)}/{real.plateau_pressure[0]:.2f}±{real.plateau_pressure[1]:.2f} "
              f"{sim.plateau_flow[0]:5.2f}/{real.plateau_flow[0]:<5.2f}±{real.plateau_flow[1]:.2f} "
              f"{sim.to_stop_s:5.1f}/{real.to_stop_s:<5.1f}")


def sim_kwargs(args, **extra) -> dict:
    return dict(scale_delay_s=args.scale_delay, noise_bar=args.noise,
                tuning=Tuning(time_constant_s=args.tau, control_pulses=args.pulses,
                              estimator=args.estimator, rate_time_constant_s=args.rate_tau,
                              cup_flow_window_ms=args.window_ms,
                              rate_gate_bar=args.rate_gate,
                              activation_fraction=args.activation,
                              min_pressure_fraction=args.floor), **extra)


def report(pucks, targets, args) -> list[tuple[Puck, float, Shot, Metrics]]:
    print("\nRégulation de débit (plateau = de goutte + 4 s à l'arrêt) :")
    print(f"{'capture':14s} {'cible':>5s} {'consigne bar':>12s} {'pression bar':>13s} {'débit g/s':>11s} "
          f"{'|écart|':>7s} {'goutte→19 g':>11s} {'dépass.':>8s} {'cmd étendue/σ':>14s} {'plafond':>8s} "
          f"{'cons. min':>9s}")
    rows = []
    for puck in pucks:
        for target in targets:
            shot = simulate_shot(puck, target, **sim_kwargs(args))
            m = shot_metrics(shot, puck.target_pressure_bar)
            rows.append((puck, target, shot, m))
            print(f"{puck.name:14s} {target:5.1f} {m.plateau_setpoint:12.2f} {pm(m.plateau_pressure):>13s} "
                  f"{pm(m.plateau_flow):>11s} {abs(m.plateau_flow[0] - target):7.2f} "
                  f"{m.to_stop_s:10.1f}s {m.over_ceiling_bar:+8.2f} "
                  f"{m.command_range:6.0f}/{m.command_sd:<6.1f} {m.ceiling_fraction * 100:6.0f} % "
                  f"{m.setpoint_min:8.2f}")
    print("\nRésumé par cible (moyenne sur les captures) :")
    for target in targets:
        ms = [m for _, tg, _, m in rows if tg == target]
        mean = lambda f: statistics.fmean(f(m) for m in ms)
        print(f"  {target:.1f} g/s : écart débit {mean(lambda m: abs(m.plateau_flow[0] - target)):.2f} g/s, "
              f"σ débit {mean(lambda m: m.plateau_flow[1]):.2f}, pression {mean(lambda m: m.plateau_pressure[0]):.2f} bar, "
              f"σ pompe {mean(lambda m: m.command_sd):.1f} %, goutte→19 g {mean(lambda m: m.to_stop_s):.1f} s, "
              f"plafond atteint {mean(lambda m: m.ceiling_fraction) * 100:.0f} % du plateau, "
              f"consigne min {mean(lambda m: m.setpoint_min):.2f} bar")
    return rows


def sweep(pucks, targets, args) -> None:
    taus = (1.0, 1.5, 2.0, 3.0, 4.0)
    windows = (2, 3, 4, 5)
    print(f"\nBalayage constante de temps × impulsions (moyenne sur {len(pucks)} captures × cibles "
          f"{', '.join(f'{t:.1f}' for t in targets)} g/s)")
    print("écart = |débit moyen − cible| ; « hors plafond » ignore les essais dont la consigne reste au "
          "plafond plus de la moitié du plateau (galette trop serrée pour la cible)")
    print(f"{'τ s':>4s} {'imp.':>4s} {'écart g/s':>9s} {'hors plaf.':>10s} {'σ débit':>8s} {'σ pompe %':>10s} "
          f"{'σ pression':>10s} {'goutte→19 g':>11s} {'plafond':>8s} {'cons. min':>9s}")
    for tau in taus:
        for pulses in windows:
            sweep_args = argparse.Namespace(**{**vars(args), "tau": tau, "pulses": pulses})
            ms = [shot_metrics(simulate_shot(puck, tg, **sim_kwargs(sweep_args)), puck.target_pressure_bar)
                  for puck in pucks for tg in targets]
            tgs = [tg for _ in pucks for tg in targets]
            mean = lambda f: statistics.fmean(f(m) for m in ms)
            err = statistics.fmean(abs(m.plateau_flow[0] - tg) for m, tg in zip(ms, tgs))
            free = [abs(m.plateau_flow[0] - tg) for m, tg in zip(ms, tgs) if m.ceiling_fraction < 0.5]
            print(f"{tau:4.1f} {pulses:4d} {err:9.3f} {statistics.fmean(free):10.3f} "
                  f"{mean(lambda m: m.plateau_flow[1]):8.3f} "
                  f"{mean(lambda m: m.command_sd):10.1f} {mean(lambda m: m.plateau_pressure[1]):10.2f} "
                  f"{mean(lambda m: m.to_stop_s):10.1f}s {mean(lambda m: m.ceiling_fraction) * 100:6.0f} % "
                  f"{mean(lambda m: m.setpoint_min):9.2f}")


def plot(puck: Puck, target: float, shot: Shot, out: Path) -> None:
    """HTML + SVG en ligne : pression, consigne, débit tasse, cible."""
    width, height, margin = 900, 420, 50
    t_max = shot.t_s[-1]
    flows = cup_flow_series(shot.t_s, shot.weight_g, shot.t_s)

    def path(xs, ys, y_max, color, dash=""):
        pts = " ".join(f"{margin + x / t_max * (width - 2 * margin):.1f},"
                       f"{height - margin - min(max(y, 0.0), y_max) / y_max * (height - 2 * margin):.1f}"
                       for x, y in zip(xs, ys) if not math.isnan(y))
        return f'<polyline fill="none" stroke="{color}" stroke-width="1.5" stroke-dasharray="{dash}" points="{pts}"/>'

    body = [path(shot.t_s, shot.pressure_bar, 10, "#1f77b4"),
            path(shot.t_s, shot.setpoint_bar, 10, "#1f77b4", "5 3"),
            path(shot.t_s, [f * 5 for f in flows], 10, "#d62728"),
            path([0, t_max], [target * 5] * 2, 10, "#d62728", "5 3")]
    if shot.first_drop_s is not None:
        x = margin + shot.first_drop_s / t_max * (width - 2 * margin)
        body.append(f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{margin}" y2="{height - margin}" stroke="#888"/>')
    legend = ("pression (bleu), consigne (bleu pointillé), débit tasse × 5 (rouge), "
              "cible × 5 (rouge pointillé), première goutte (gris) ; échelle 0–10 bar, 0–2 g/s")
    out.write_text(
        f'<!doctype html><meta charset="utf-8"><title>{puck.name}</title>'
        f"<h3>{puck.name}, cible {target:.1f} g/s</h3><p>{legend}</p>"
        f'<svg width="{width}" height="{height}" style="border:1px solid #ccc">'
        + "".join(body) + f'<text x="{margin}" y="{height - 15}">0 – {t_max:.0f} s</text></svg>')
    print(f"graphique : {out}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("captures", type=Path, nargs="*",
                        help="captures explicites (défaut : infusions à la pompe à engrenage)")
    parser.add_argument("--targets", type=float, nargs="+", default=[1.0, 1.2, 1.4],
                        help="débits visés en g/s (défaut : 1,0 1,2 1,4)")
    parser.add_argument("--tau", type=float, default=2.0, help="FLOW_CONTROL_TIME_CONSTANT_S")
    parser.add_argument("--rate-tau", type=float, default=6.0,
                        help="constante de temps de l'anticipation de pente, s (0 = aucune)")
    parser.add_argument("--rate-gate", type=float, default=0.0,
                        help="écart consigne / pression voulue sous lequel la pente s'apprend, bar (0 = toujours)")
    parser.add_argument("--window-ms", type=int, default=1500,
                        help="CUP_FLOW_WINDOW_MS, multiple de 250")
    parser.add_argument("--pulses", type=int, default=3, help="CONTROL_FLOW_PULSES")
    parser.add_argument("--activation", type=float, default=0.9,
                        help="départ de la cascade, fraction du plafond (FLOW_CONTROL_ACTIVATION_FRACTION) ; 0 = à la goutte")
    parser.add_argument("--floor", type=float, default=2.0 / 3.0,
                        help="plancher de la consigne, fraction du plafond (FLOW_MIN_PRESSURE_FRACTION)")
    parser.add_argument("--estimator", choices=("complementary", "ratio"), default="complementary",
                        help="débit tasse : filtre complémentaire (actuel) ou ancien rapport tasse/Digmesa")
    parser.add_argument("--scale-delay", type=float, default=0.3, help="retard de la balance, s")
    parser.add_argument("--noise", type=float, default=0.02, help="bruit de pression, bar")
    parser.add_argument("--vsat", type=float, default=None,
                        help="volume de saturation unique, ml (défaut : celui de chaque capture)")
    parser.add_argument("--sweep", action="store_true", help="balaie τ et fenêtre d'impulsions")
    parser.add_argument("--plot", type=Path, help="HTML d'une capture (la première), première cible")
    args = parser.parse_args(argv)
    paths = args.captures or default_captures()
    if not paths:
        raise SystemExit("aucune capture d'infusion à la pompe à engrenage")
    plant = Plant()
    pucks = [load_puck(p, plant, args.scale_delay, args.vsat) for p in paths]
    if args.sweep:
        sweep(pucks, [t for t in args.targets if t > 0], args)
        return 0
    sanity(pucks, args)
    targets = [t for t in args.targets if t > 0]
    rows = report(pucks, targets, args)
    if args.plot and rows:
        puck, target, shot, _ = rows[0]
        plot(puck, target, shot, args.plot)
    return 0


if __name__ == "__main__":
    sys.exit(main())
