import json
import statistics

import pytest

from simulate_brew_pressure import REGULATIONS, Controller
from simulate_flow_control import (
    FIRST_GEAR_CAPTURE, ML_PER_PULSE, Config, Input, Machine, Puck, ScreenFlow, Tuning,
    cup_flow_series, default_captures, is_gear_brew, shot_metrics, simulate_shot,
)


def constant_puck(resistance: float, *, v_sat_ml: float = 3.0, ceiling: float = 9.0) -> Puck:
    t = [0.0, 90.0]
    return Puck("constante", t, [resistance] * 2, [0.0] * 2, 2.0, v_sat_ml, 1.0, 2000.0, 100,
                ceiling, [1.0] * 2, [0.0] * 2, [50.0] * 2)


def test_disabled_target_reproduces_the_pressure_only_controller():
    pressures = [6.9, 7.0, 8.0, 9.0, 9.0, 9.5, 9.5, 9.5, 9.2, 8.8, 8.6, 9.0, 9.4]
    reference = Controller(REGULATIONS["0.5.6"])
    machine = Machine(Config(target_flow_g_s=0.0), Tuning(), now_ms=1_900)
    for k, pressure in enumerate(pressures):
        now_ms = 2_000 + 100 * k
        expected = reference.sample(2.0 + 0.1 * k, pressure)
        command = machine.tick(now_ms, Input(0.0, pressure, True, now_ms, 0.0, False, 0.0))
        assert command == expected
        assert machine.setpoint_bar == 9.0


def test_flow_converges_to_the_target_on_a_permeable_puck():
    # 7 bar·s/g : 1 g/s demande 7 bar, entre le plancher et le plafond.
    # La consigne met ≈ 12 s à se poser (la pression suit avec retard) : on
    # juge les 3 dernières secondes avant l'arrêt.
    shot = simulate_shot(constant_puck(7.0), 1.0)
    last = [i for i, t in enumerate(shot.t_s) if shot.stop_s - 3.5 <= t <= shot.stop_s - 0.5]
    flows = cup_flow_series(shot.t_s, shot.weight_g, [shot.t_s[i] for i in last])
    assert abs(statistics.fmean(flows) - 1.0) <= 0.08  # reste ≈ +5 % : la pression suit avec retard
    assert statistics.fmean(shot.pressure_bar[i] for i in last) == pytest.approx(7.0, abs=0.4)


def test_setpoint_stays_within_the_ceiling_and_the_floor():
    for resistance in (1.0, 6.0, 20.0):
        shot = simulate_shot(constant_puck(resistance), 1.4)
        assert max(shot.setpoint_bar) <= 9.0 + 1e-9
        assert min(shot.setpoint_bar) >= 6.0 - 1e-9


def test_permeable_puck_holds_the_floor_at_two_thirds_of_the_ceiling():
    # 3 bar·s/g : 1,4 g/s demanderaient 4,2 bar, la consigne reste à 6 bar.
    shot = simulate_shot(constant_puck(3.0), 1.4, max_s=30.0)
    assert min(shot.setpoint_bar) == pytest.approx(6.0)
    old = simulate_shot(constant_puck(3.0), 1.4, max_s=30.0,
                        tuning=Tuning(activation_fraction=0.0, min_pressure_fraction=1.0 / 9.0))
    assert min(old.setpoint_bar) < 5.0


def test_puck_below_ninety_percent_stays_on_pressure_alone():
    # 2 bar·s/g : la pompe plafonne à ≈ 8,07 bar, sous les 8,1 bar du départ.
    shot = simulate_shot(constant_puck(2.0), 1.4, max_s=30.0)
    assert max(shot.pressure_bar) < 8.1
    assert set(shot.setpoint_bar) == {9.0}


def _brewing(**tuning):
    machine = Machine(Config(target_flow_g_s=1.2), Tuning(**tuning), now_ms=1_900)
    return machine


def test_cascade_waits_for_ninety_percent_of_the_ceiling():
    machine = _brewing()
    for k in range(20):
        now_ms = 2_000 + 100 * k
        machine.tick(now_ms, Input(0.3 + 0.1 * k, 5.0 + 0.1 * k, True, now_ms, 2.0, True, 2.0 * k / 10))
    assert machine.first_drop_ms and not machine.flow_control_started
    machine.tick(4_000, Input(2.5, 8.1, True, 4_000, 2.0, True, 4.0))
    assert machine.flow_control_started
    # Démarrée, elle garde la main sous le seuil.
    machine.tick(4_100, Input(2.6, 6.5, True, 4_100, 2.0, True, 4.2))
    assert machine.flow_control_started


def test_zero_activation_starts_the_cascade_at_the_first_drop():
    machine = _brewing(activation_fraction=0.0)
    machine.tick(2_000, Input(0.3, 5.0, True, 2_000, 2.0, True, 0.0))
    assert machine.flow_control_started


def test_tight_puck_holds_the_ceiling():
    # 20 bar·s/g : 1,4 g/s demanderait 28 bar, la consigne reste au plafond.
    m = shot_metrics(simulate_shot(constant_puck(20.0), 1.4, max_s=30.0), 9.0)
    assert m.ceiling_fraction > 0.9


def test_disabled_target_keeps_the_setpoint_at_the_ceiling():
    shot = simulate_shot(constant_puck(6.0), 0.0)
    assert set(shot.setpoint_bar) == {9.0}


def test_control_flow_uses_the_pulse_window_and_the_time_since_the_last_edge():
    flow = ScreenFlow(3)
    # une impulsion toutes les 400 ms : 0,4016 ml par 0,4 s
    for k in range(5):
        flow.on_status(0.4 * k, 1000 + k, (400 * k) & 0xFFFF)
    rate = flow.control_flow_ml_s(1.6)
    assert rate == pytest.approx(0.4016 / 0.4, rel=1e-3)
    # sans nouvelle impulsion pendant 1 s, la lecture retombe sous une impulsion par seconde
    assert flow.control_flow_ml_s(2.6) <= ML_PER_PULSE / 1.0 + 1e-9
    assert ScreenFlow(3).control_flow_ml_s(0.0) is None


def test_gear_pump_capture_rule(tmp_path):
    brew = tmp_path / "261115-214106.json"
    brew.write_text(json.dumps({"origin": "brew"}))
    purge = tmp_path / "261116-100000.json"
    purge.write_text(json.dumps({"origin": "purge"}))
    old = tmp_path / "261111-082554.json"
    old.write_text(json.dumps({"origin": "brew"}))
    assert is_gear_brew(brew)
    assert not is_gear_brew(purge)
    assert not is_gear_brew(old)
    assert FIRST_GEAR_CAPTURE == "261115-214106"


def test_default_captures_start_at_the_first_gear_pump_brew():
    names = [p.stem for p in default_captures()]
    if names:
        assert names[0] == FIRST_GEAR_CAPTURE
        assert all(n >= FIRST_GEAR_CAPTURE for n in names)
