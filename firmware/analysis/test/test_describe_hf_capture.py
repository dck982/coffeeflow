import json
import math
import re
from pathlib import Path

from describe_hf_capture import cup_flow_series, validate_capture, interactive_plot, report_weight_series, weight_flow_g_s


def test_weight_flow_does_not_bridge_a_hidden_weight():
    flow = weight_flow_g_s([0, 1, 2, 3, 4], [0, 1, math.nan, 3, 4], 4)
    assert all(math.isnan(value) for value in flow)


def test_cup_flow_ignores_negative_weights_and_cooldown():
    samples = [
        {"t_ms": 0, "weight_g": 0.0, "flags": 0x04, "mode": "infusion"},
        {"t_ms": 1000, "weight_g": 1.0, "flags": 0x04, "mode": "infusion"},
        {"t_ms": 2000, "weight_g": -100.0, "flags": 0x04, "mode": "infusion"},
        {"t_ms": 3000, "weight_g": 100.0, "flags": 0x04, "mode": "cooldown"},
        {"t_ms": 4000, "weight_g": 2.0, "flags": 0x04, "mode": "cooldown"},
    ]
    assert all(math.isnan(value) for value in cup_flow_series(samples, 4))


def test_report_weight_stops_after_negative_cooldown_measurement():
    samples = [
        {"weight_g": 20.0, "flags": 0x04, "mode": "infusion"},
        {"weight_g": 21.0, "flags": 0x04, "mode": "cooldown"},
        {"weight_g": -100.0, "flags": 0x04, "mode": "cooldown"},
        {"weight_g": 400.0, "flags": 0x04, "mode": "cooldown"},
    ]
    weights = report_weight_series(samples)
    assert weights[:2] == [20.0, 21.0]
    assert all(math.isnan(value) for value in weights[2:])


def test_ntc_slider_targets_temperature_and_drop_marker_not_ssr():
    samples = []
    for t_ms, temperature, heater_on in [(0, 90, False), (1000, 89, True),
                                          (2000, 88, True), (3000, 90, False)]:
        samples.append({
            "t_ms": t_ms, "flags": 15, "boiler_temperature_c": temperature,
            "boiler_temperature_valid": True, "pressure_bar": 1, "flow_ml_s": 0,
            "weight_g": 0, "pump_pct_commanded": 0, "pump_pct_reported": 0,
            "heating_power_pct": 50, "heater_on": heater_on, "volume_ml": 0,
            "mode": "thermal_preheat",
        })
    html = interactive_plot({"samples": samples, "started_at_us": 0,
                             "ended_at_us": 3_000_000}, 2)
    plot = json.loads(re.search(r"const plot = (\{.*?\});", html).group(1))
    traces = plot["traces"]
    controls = plot["controls"]

    assert traces[controls["temperatureTrace"]]["name"] == "température chaudière"
    assert traces[controls["dropTrace"]]["name"] == "baisse thermique maximale"
    assert controls["dropTrace"] != next(index for index, trace in enumerate(traces)
                                          if trace["name"] == "SSR chaudière actif")


def test_cup_flow_continues_after_pump_stop_until_first_zero():
    from describe_hf_capture import drip_truncated

    flows = [1.2, 1.1, 0.6, 0.2, -0.1, 0.3, -5.0]
    assert drip_truncated(flows, 2)[:4] == [1.2, 1.1, 0.6, 0.2]
    assert drip_truncated(flows, 2)[4] == 0.0
    assert all(math.isnan(value) for value in drip_truncated(flows, 2)[5:])
    hidden = drip_truncated([1.0, 0.5, math.nan, 0.4], 1)
    assert hidden[:2] == [1.0, 0.5] and all(math.isnan(value) for value in hidden[2:])


def test_shot_summary_matches_screen_definitions():
    # Même infusion synthétique que firmware/screen/test/test_shot_summary.cpp.
    from describe_hf_capture import shot_summary

    def sample(t):
        mode = ("thermal_preheat" if t < 5 else "filling" if t < 8 else "preinfusion" if t < 12
                else "infusion" if t < 40 else "cooldown")
        weight = 10 + max(0.0, min(t, 40) - 16) + (min(t - 40, 2) * 0.25 if t > 40 else 0)
        return {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                "pump_pct_reported": 60 if 5 <= t < 40 else 0,
                "pressure_bar": 0.3 if t < 12 else min(9.0, 0.3 + (t - 12) * 2),
                "weight_g": weight, "volume_ml": max(0.0, min(t, 40) - 5) * 1.5,
                "boiler_temperature_c": 90 - max(0.0, t - 5) * 0.1 if t < 16 else 88.9 + (t - 16) * 0.1}

    shot = shot_summary([sample(i / 10) for i in range(601)])
    assert abs(shot["segments"]["infusion"][0] - 15.9) < 0.01
    assert abs(shot["infusion_s"] - 24.1) < 0.01
    assert abs(shot["infusion_cup_g_s"] - 23.9 / 24.1) < 0.01
    assert abs(shot["infusion_ml_s"] - 1.5) < 0.02
    assert abs(shot["cup_weight_g"] - 24.5) < 0.06 and shot["drip_done"]
    assert abs(shot["drip_gain_g"] - 0.5) < 0.06
    assert abs(shot["cup_mean_c"] - 90.1) < 0.05
    assert abs(shot["min_temperature_c"] - 88.9) < 0.02 and abs(shot["max_temperature_c"] - 91.3) < 0.02


def test_text_phase_table_integrates_heating_per_phase():
    from describe_hf_capture import text_events, text_phase_table

    samples = [{"t_ms": t * 1000, "mode": "thermal_preheat" if t < 2 else "filling", "flags": 0x0F,
                "heating_power_pct": 90 if t < 2 else 50, "heater_on": t < 2,
                "pressure_bar": 0.3 + max(0, t - 2), "volume_ml": max(0, t - 2) * 3.0,
                "weight_g": 0.0, "boiler_temperature_c": 90.0} for t in range(5)]
    lines = text_phase_table(samples, 5.0).splitlines()
    assert lines[1].split()[-3:] == ["180", "2.16", "2.40"]
    assert lines[2].split()[-3:] == ["150", "1.80", "0.00"]
    assert "pression ≥ 2 bar                    2.00     6.0    2.30  remplissage" in text_events(samples)


def _guided_capture(**extra):
    samples = [{"t_ms": t * 1000, "mode": "thermal_preheat" if t < 2 else "filling", "flags": 0x0F,
                "heating_power_pct": 0, "heater_on": False, "pressure_bar": 1.0,
                "volume_ml": 0.0, "weight_g": 0.0, "boiler_temperature_c": 90.0}
               for t in range(6)]
    return {"schema": "coffeeflow.hf_capture.v2", "origin": "brew", "samples": samples,
            "started_at_us": 0, "ended_at_us": 5_000_000, **extra}


RINSE = {"start_ms": -279400, "duration_ms": 5000, "volume_ml": 24.6, "weight_g": 23.1,
         "ntc_start_c": 85.9, "ntc_min_c": 74.2, "ntc_end_c": 74.8, "pressure_max_bar": 0.5}

GUIDED_SESSION = {
    "opened_ms": -412300, "opened_at_unix_s": 0, "setpoint_c": 92.0, "ntc_open_c": 88.1,
    "cup_g": 41.3, "rinse": RINSE,
    "wait": {"ntc_min_c": 74.0, "setpoint_reached_ms": -233800, "heater_on_ms": 31200,
             "early_removals": 0},
    "cup_removed_ms": -118900, "cup_returned_ms": -21400, "start_pressed_ms": 0,
    "scale_lost_ms": 0,
}

# Format d'avant le 15 octobre 2026 : purge sans porte-filtre puis rinçage
# du porte-filtre, sans poids de tasse.
OLD_SESSION = {
    **{k: v for k, v in GUIDED_SESSION.items() if k not in ("cup_g", "rinse")},
    "purges": [
        {"start_ms": -301200, "duration_ms": 5000, "volume_ml": 24.9, "weight_g": None,
         "ntc_start_c": 91.2, "ntc_min_c": 84.0, "ntc_end_c": 84.6, "pressure_max_bar": 0.4},
        RINSE,
    ],
}


def test_session_durations_follow_the_recorded_instants():
    from describe_hf_capture import session_durations

    for session in (GUIDED_SESSION, OLD_SESSION):
        durations = session_durations(session)
        assert abs(durations["setpoint_return_s"] - 40.6) < 1e-9
        assert abs(durations["holder_in_place_s"] - 114.9) < 1e-9
        assert abs(durations["preparation_s"] - 118.9) < 1e-9


def test_report_shows_the_guided_session_block():
    from pathlib import Path
    from describe_hf_capture import render_report

    page = render_report(_guided_capture(session=GUIDED_SESSION), Path("brew.json"))
    assert "Infusion guidée" in page
    assert "Rinçage du porte-filtre" in page and "85.9 → 74.2 → 74.8 °C" in page
    assert "Purge sans porte-filtre" not in page
    assert "40.6 s" in page and "114.9 s" in page and "118.9 s" in page
    assert "41.3 g" in page


def test_report_reads_the_two_purges_of_older_captures():
    from pathlib import Path
    from describe_hf_capture import render_report

    page = render_report(_guided_capture(session=OLD_SESSION), Path("brew.json"))
    assert "Purge sans porte-filtre" in page and "91.2 → 84.0 → 84.6 °C" in page
    assert "Rinçage du porte-filtre" in page and "40.6 s" in page
    assert "Tasse" not in page


def test_report_has_no_guided_block_without_a_session():
    from pathlib import Path
    from describe_hf_capture import render_report

    assert "Infusion guidée" not in render_report(_guided_capture(), Path("brew.json"))
    assert "Infusion guidée" not in render_report(_guided_capture(session=None), Path("brew.json"))


def test_guided_block_tolerates_unknown_values():
    from pathlib import Path
    from describe_hf_capture import render_report

    session = {**GUIDED_SESSION, "cup_g": None, "rinse": {**RINSE, "weight_g": None},
               "wait": {**GUIDED_SESSION["wait"], "setpoint_reached_ms": None,
                        "ntc_min_c": None},
               "cup_removed_ms": None}
    page = render_report(_guided_capture(session=session), Path("brew.json"))
    assert "Infusion guidée" in page and "—" in page


def test_a_v3_capture_is_accepted():
    capture = dict(_guided_capture(), schema="coffeeflow.hf_capture.v3",
                   firmware={"screen": "0.4.23", "sensors": "0.4.19"}, profile={"name": "single espresso"})
    assert validate_capture(capture) is capture


def test_dew_point_and_absolute_humidity_match_reference_values():
    from describe_hf_capture import absolute_humidity_g_m3, dew_point_c

    # Tables de référence : 20 °C à 50 % → rosée 9,3 °C, 8,6 g/m³.
    assert abs(dew_point_c(20.0, 50.0) - 9.26) < 0.05
    assert abs(absolute_humidity_g_m3(20.0, 50.0) - 8.63) < 0.05
    # À 100 %, le point de rosée est la température elle-même.
    assert abs(dew_point_c(37.75, 100.0) - 37.75) < 1e-9
    # Réchauffer l'air sans y ajouter d'eau garde la pression de vapeur, donc
    # le point de rosée ; les g/m³ baissent à peine, l'air se dilate.
    saturation = lambda t: math.exp(17.62 * t / (243.12 + t))
    warm_rh = 50.0 * saturation(20.0) / saturation(35.0)
    assert abs(dew_point_c(35.0, warm_rh) - dew_point_c(20.0, 50.0)) < 1e-9
    assert 0.94 < absolute_humidity_g_m3(35.0, warm_rh) / absolute_humidity_g_m3(20.0, 50.0) < 0.96
    assert math.isnan(dew_point_c(20.0, 0.0))


def test_report_shows_the_enclosure_reading_with_its_dew_point():
    from pathlib import Path
    from describe_hf_capture import render_report

    page = render_report(_guided_capture(enclosure={"temperature_c": 37.75, "humidity_pct": 37.2}),
                         Path("brew.json"))
    assert "Boîtier de l’écran" in page
    assert "37.8 °C · 37.2 %" in page
    assert "point de rosée 20.6 °C, 16.9 g/m³" in page


def test_report_has_no_enclosure_card_without_a_reading():
    from pathlib import Path
    from describe_hf_capture import render_report

    for extra in ({}, {"enclosure": None}):
        assert "Boîtier de l’écran" not in render_report(_guided_capture(**extra), Path("brew.json"))


def test_report_shows_the_target_flow_and_plots_the_pressure_setpoint():
    from pathlib import Path
    from describe_hf_capture import render_report

    for flow, text in ((0, "∞ (pression)"), (1.3, "1.30 g/s")):
        capture = _guided_capture(profile={"brew": {"target_flow_g_s": flow}})
        for sample in capture["samples"]:
            sample["pressure_setpoint_bar"] = 9.0
        page = render_report(capture, Path("brew.json"))
        assert "Cible débit" in page and text in page
        assert "consigne de pression" in page


def test_report_without_target_flow_or_setpoint_is_unchanged():
    from pathlib import Path
    from describe_hf_capture import render_report

    page = render_report(_guided_capture(profile={"brew": {}}), Path("brew.json"))
    assert "Cible débit" not in page and "consigne de pression" not in page


def test_puck_resistance_spans_the_settled_plateau_to_the_pump_stop():
    from describe_hf_capture import puck_resistance, scaled_resistance

    def sample(t):
        mode = "preinfusion" if t < 10 else "infusion" if t < 30 else "purge"
        return {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                "pump_pct_reported": 70 if t < 30 else 0,
                "pressure_bar": 1.0 if t < 10 else min(9.0, 1.0 + (t - 10) * 2),
                "weight_g": max(0.0, t - 10) * 1.5, "volume_ml": t * 1.6}

    plateau = puck_resistance([sample(i / 10) for i in range(351)])
    assert abs(plateau["start_s"] - 15.5) < 1e-6 and abs(plateau["end_s"] - 29.9) < 1e-6
    assert abs(plateau["pressure_bar"] - 9.0) < 1e-6 and abs(plateau["cup_g_s"] - 1.5) < 1e-6
    assert abs(plateau["resistance_bar_s_g"] - 6.0) < 1e-6
    assert abs(scaled_resistance(6.0, 7.2, 7.5) - 6.25) < 1e-9
    assert scaled_resistance(6.0, None, 7.5) is None


def test_puck_resistance_reports_pump_speed_and_slip_when_captured():
    from describe_hf_capture import puck_resistance, resistance_text

    def sample(t, with_rpm):
        mode = "preinfusion" if t < 10 else "infusion" if t < 30 else "purge"
        result = {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                  "pump_pct_reported": 70 if t < 30 else 0,
                  "pressure_bar": 1.0 if t < 10 else min(9.0, 1.0 + (t - 10) * 2),
                  "weight_g": max(0.0, t - 10) * 1.5, "volume_ml": t * 1.6}
        if with_rpm:
            result["pump_rpm"] = 3000  # 5 ml/s refoulés
        return result

    plateau = puck_resistance([sample(i / 10, True) for i in range(351)])
    assert abs(plateau["pump_rpm"] - 3000) < 1e-6
    assert abs(plateau["pump_displaced_ml_s"] - 5.0) < 1e-6
    assert abs(plateau["slip_ml_s"] - (5.0 - plateau["ml_s"])) < 1e-9
    assert "glissement" in resistance_text(plateau, None, None)
    old = puck_resistance([sample(i / 10, False) for i in range(351)])
    assert math.isnan(old["pump_rpm"]) and math.isnan(old["slip_ml_s"])
    assert "glissement" not in resistance_text(old, None, None)


def test_puck_resistance_takes_the_cylinder_from_the_firmware_displacement():
    from describe_hf_capture import pump_ml_per_turn, puck_resistance

    def sample(t, with_displaced):
        mode = "preinfusion" if t < 10 else "infusion" if t < 30 else "purge"
        result = {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                  "pump_pct_reported": 45 if t < 30 else 0,
                  "pressure_bar": 1.0 if t < 10 else min(9.0, 1.0 + (t - 10) * 2),
                  "weight_g": max(0.0, t - 10) * 1.5, "volume_ml": t * 1.6,
                  "pump_rpm": 1200}
        if with_displaced:
            # MPB015 : 0,36 ml par tour, 1 200 tr/min = 7,2 ml/s.
            result["pump_displaced_ml"] = t * 1200 / 60 * 0.36
        return result

    samples = [sample(i / 10, True) for i in range(351)]
    assert abs(pump_ml_per_turn(samples) - 0.36) < 1e-3
    plateau = puck_resistance(samples)
    assert abs(plateau["pump_displaced_ml_s"] - 7.2) < 0.01
    assert abs(plateau["slip_ml_s"] - (7.2 - plateau["ml_s"])) < 0.01
    assert pump_ml_per_turn([sample(i / 10, False) for i in range(351)]) == 0.1


def test_puck_resistance_needs_the_plateau_pressure():
    from describe_hf_capture import puck_resistance

    samples = [{"t_ms": i * 100, "mode": "infusion", "flags": 0x0F, "pump_pct_reported": 70,
                "pressure_bar": 5.0, "weight_g": i * 0.1, "volume_ml": i * 0.1} for i in range(200)]
    assert puck_resistance(samples) is None


def _journal_capture(**extra):
    def sample(t):
        mode = ("thermal_preheat" if t < 2 else "filling" if t < 5 else "preinfusion" if t < 8
                else "infusion" if t < 30 else "purge")
        weight = max(0.0, t - 9) * 1.0 if t < 30 else 21.0 + min(t - 30, 2) * 0.5
        return {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                "pump_pct_reported": 70 if 2 <= t < 30 else 0,
                "pressure_bar": 1.0 if t < 8 else min(9.0, 1.0 + (t - 8) * 2),
                "weight_g": weight, "volume_ml": t * 1.5,
                "boiler_temperature_c": 90.0 + (1.0 if t >= 5 else 0.0) - (0.5 if t >= 8 else 0.0)}

    return {"schema": "coffeeflow.hf_capture.v2", "origin": "brew",
            "samples": [sample(i / 10) for i in range(341)],
            "started_at_us": 0, "ended_at_us": 34_000_000, **extra}


def test_journal_measures_follow_the_journal_definitions():
    from describe_hf_capture import journal_measures

    m = journal_measures(_journal_capture(profile={"dose_g": 7.0, "heating": {"brew_temperature_c": 90.0}}))
    assert [row["phase"] for row in m["phases"]] == ["chauffe", "remplissage", "pré-infusion", "infusion"]
    assert abs(m["phases"][3]["start_s"] - 8.0) < 1e-9 and abs(m["phases"][3]["duration_s"] - 22.0) < 1e-9
    assert abs(m["phases"][3]["flow_ml_s"] - 1.5) < 1e-6 and abs(m["phases"][3]["pressure_max_bar"] - 9.0) < 1e-9
    assert abs(m["infusion_start_s"] - 8.0) < 1e-9 and abs(m["stop_s"] - 30.0) < 1e-9
    assert abs(m["drop"]["t_s"] - 9.3) < 1e-9 and abs(m["drop"]["since_s"] - 1.3) < 1e-9
    assert abs(m["drop"]["pressure_bar"] - 3.6) < 1e-9 and abs(m["drop"]["volume_ml"] - 13.95) < 1e-9
    assert abs(m["reached"]["t_s"] - 11.5) < 1e-9 and abs(m["reached"]["since_s"] - 3.5) < 1e-9
    assert abs(m["reached"]["weight_g"] - 2.5) < 1e-9
    assert abs(m["peak"]["pressure_bar"] - 9.0) < 1e-9 and abs(m["peak"]["t_s"] - 12.0) < 1e-9
    assert abs(m["from_threshold"]["duration_s"] - 18.5) < 1e-9
    assert abs(m["from_threshold"]["cup_g_s"] - 1.0) < 1e-6 and abs(m["from_threshold"]["ml_s"] - 1.5) < 1e-6
    assert abs(m["stop_weight_g"] - 21.0) < 1e-9 and abs(m["final_weight_g"] - 22.0) < 1e-9
    assert abs(m["drips_g"] - 1.0) < 1e-9
    assert abs(m["pump_running_s"] - 28.0) < 1e-9 and abs(m["drop_to_stop_s"] - 20.7) < 1e-9
    assert m["plateau"] is not None and abs(m["plateau"]["resistance_bar_s_g"] - 9.0) < 1e-6
    assert [round(v, 2) for v in m["arrivals_s"].values()] == [2.0, 6.0, 11.0, 19.0]
    thermal = m["thermal"]
    assert abs(thermal["start_c"] - 90.0) < 1e-9 and abs(thermal["filling_delta_c"] - 1.0) < 1e-9
    assert abs(thermal["preinfusion_delta_c"] + 0.5) < 1e-9
    assert abs(thermal["infusion_start_c"] - 90.5) < 1e-9 and abs(thermal["stop_c"] - 90.5) < 1e-9
    assert thermal["setpoint_source"] == "profil" and abs(thermal["setpoint_c"] - 90.0) < 1e-9
    assert abs(thermal["cup_mean_delta_c"] - (thermal["cup_mean_c"] - 90.0)) < 1e-9
    assert m["dose_source"] == "profil" and abs(m["ratio"] - 22.0 / 7.0) < 1e-9


def test_journal_filling_delta_ends_at_the_infusion_without_preinfusion():
    from describe_hf_capture import journal_measures

    capture = _journal_capture()
    for sample in capture["samples"]:
        if sample["mode"] == "preinfusion":
            sample["mode"] = "infusion"
    thermal = journal_measures(capture)["thermal"]
    assert abs(thermal["filling_delta_c"] - 1.0) < 1e-9
    assert math.isnan(thermal["preinfusion_delta_c"])


def test_journal_first_drop_ignores_the_tare_settling_before_filling():
    from describe_hf_capture import journal_measures

    capture = _journal_capture()
    capture["samples"][0]["weight_g"] = 0.45
    m = journal_measures(capture)
    assert abs(m["drop"]["t_s"] - 9.3) < 1e-9


def test_journal_threshold_weight_survives_a_negative_reading_near_zero():
    from describe_hf_capture import journal_measures

    capture = _journal_capture()
    capture["samples"][114]["weight_g"] = 2.4
    capture["samples"][115]["weight_g"] = -0.01
    m = journal_measures(capture)
    assert abs(m["reached"]["t_s"] - 11.5) < 1e-9
    assert abs(m["reached"]["weight_g"] - 2.4) < 1e-9
    assert abs(m["from_threshold"]["cup_g_s"] - (21.0 - 2.4) / 18.5) < 1e-6


def test_journal_dose_option_overrides_the_profile_dose():
    from describe_hf_capture import journal_measures

    m = journal_measures(_journal_capture(profile={"dose_g": 7.0}), dose_g=8.0)
    assert m["dose_source"] == "--dose-g" and abs(m["ratio"] - 22.0 / 8.0) < 1e-9


def test_journal_tolerates_missing_profile_session_and_infusion():
    from pathlib import Path
    from describe_hf_capture import journal_measures, journal_rows, journal_text, render_report

    m = journal_measures(_journal_capture())
    assert math.isnan(m["ratio"]) and m["thermal"]["setpoint_source"] == "—"
    assert math.isnan(m["rinse_pressure_max_bar"])
    assert not any(group == "Session guidée" for group, _label, _value in journal_rows(m))
    empty = journal_measures(_guided_capture())
    assert math.isnan(empty["stop_s"]) and empty["plateau"] is None
    assert "—" in journal_text(empty)
    assert "Mesures du journal" in render_report(_guided_capture(), Path("brew.json"))


def test_journal_text_is_one_measure_per_line_and_adds_the_session_values():
    from describe_hf_capture import journal_measures, journal_text

    text = journal_text(journal_measures(_journal_capture(session=GUIDED_SESSION), dose_g=7.0))
    lines = text.splitlines()
    assert lines[0] == "mesures du journal :"
    assert "  Première goutte · depuis le début de l'infusion : 1.30 s" in lines
    assert "  Seuil 8 bar · poids en tasse : 2.5 g" in lines
    assert "  Poids · gouttes après l'arrêt : 1.0 g" in lines
    assert "  Ratio · poids final / dose (7.0 g, --dose-g) : 3.14" in lines
    assert "  Session guidée · pression maximale au rinçage : 0.50 bar" in lines
    assert "  Session guidée · NTC à l'ouverture du guide : 88.10 °C" in lines


def test_report_has_the_journal_section_and_the_resistance_trace():
    from pathlib import Path
    from describe_hf_capture import render_report

    capture = _journal_capture(session=GUIDED_SESSION)
    page = render_report(capture, Path("brew.json"))
    assert "Mesures du journal" in page and "Pression max" in page and "ouverture" in page
    plot = json.loads(re.search(r"const plot = (\{.*?\});", page).group(1))
    traces = {trace["name"]: trace for trace in plot["traces"]}
    resistance = traces["résistance"]
    assert resistance["yaxis"] == "y9" and "yaxis9" in plot["layout"]
    values = [(x, y) for x, y in zip(resistance["x"], resistance["y"]) if y is not None]
    assert values and all(8.0 <= x < 30.0 for x, _y in values)
    assert all(abs(y - 9.0) < 0.5 for x, y in values if 15 < x < 28)
    assert traces["résistance · plateau"]["line"]["dash"] == "dash"


def test_journal_reports_the_regulation_recorded_by_the_screen():
    from pathlib import Path
    from describe_hf_capture import journal_measures, journal_rows, render_report

    capture = _journal_capture()
    for sample in capture["samples"]:
        t = sample["t_ms"] / 1000
        sample["regulation"] = ("none" if t < 8 else "ramp" if t < 9 else "pressure" if t < 12
                                else "flow" if t < 20 else "flow_floor" if t < 30 else "none")
        sample["pressure_setpoint_bar"] = (0.0 if t < 8 or t >= 30 else 9.0 if t < 12
                                           else 9.0 - (t - 12) * 0.375 if t < 20 else 6.0)
        sample["cup_flow_g_s"] = 1.0 if 9 <= t < 30 else None
    regulation = journal_measures(capture)["regulation"]
    durations = regulation["durations_s"]
    assert abs(durations["ramp"] - 1.0) < 1e-6 and abs(durations["pressure"] - 3.0) < 1e-6
    assert abs(durations["flow"] - 8.0) < 1e-6 and abs(durations["flow_floor"] - 10.0) < 1e-6
    start = regulation["flow_start"]
    assert abs(start["t_s"] - 12.0) < 1e-6 and abs(start["since_s"] - 4.0) < 1e-6
    assert abs(start["pressure_bar"] - 9.0) < 1e-6 and abs(start["weight_g"] - 3.0) < 1e-6
    assert abs(regulation["setpoint_min_bar"] - 6.0) < 1e-6
    rows = {(group, label): value for group, label, value in journal_rows(journal_measures(capture))}
    assert rows[("Régulation", "durées en infusion")] == (
        "rampe 1.0 s, pression 3.0 s, débit 8.0 s, débit au plancher 10.0 s")
    assert rows[("Régulation", "démarrage au débit")] == "12.00 s"
    assert "débit tasse · régulation" in render_report(capture, Path("brew.json"))


def test_journal_without_regulation_fields_is_unchanged():
    from pathlib import Path
    from describe_hf_capture import journal_measures, journal_rows, render_report

    m = journal_measures(_journal_capture())
    assert m["regulation"] is None
    assert not any(group == "Régulation" for group, _, _ in journal_rows(m))
    assert "débit tasse · régulation" not in render_report(_journal_capture(), Path("brew.json"))


def test_resistance_course_reads_the_loss_of_an_opening_puck():
    from describe_hf_capture import resistance_course

    def sample(t, opening):
        mode = "preinfusion" if t < 10 else "infusion" if t < 30 else "purge"
        cup = max(0.0, t - 10) * 1.0
        if opening and t > 22:
            cup += (t - 22) * 0.5  # 1,0 puis 1,5 g/s : la galette s'ouvre
        return {"t_ms": round(t * 1000), "mode": mode, "flags": 0x0F,
                "pump_pct_reported": 70 if t < 30 else 0,
                "pressure_bar": 1.0 if t < 10 else min(9.0, 1.0 + (t - 10) * 2),
                "weight_g": cup, "volume_ml": t * 1.6}

    steady = resistance_course([sample(i / 10, False) for i in range(351)])
    assert abs(steady["max_bar_s_g"] - 9.0) < 1e-6 and abs(steady["last_bar_s_g"] - 9.0) < 1e-6
    assert abs(steady["loss_pct"]) < 1e-6
    opening = resistance_course([sample(i / 10, True) for i in range(351)])
    assert abs(opening["first_bar_s_g"] - 9.0) < 1e-6 and abs(opening["max_bar_s_g"] - 9.0) < 1e-6
    assert abs(opening["max_t_s"] - 16.5) < 1e-6
    assert abs(opening["last_bar_s_g"] - 6.0) < 1e-6
    assert abs(opening["loss_pct"] - 100 / 3) < 1e-6


def test_resistance_course_needs_the_plateau():
    from describe_hf_capture import resistance_course

    samples = [{"t_ms": i * 100, "mode": "infusion", "flags": 0x0F, "pump_pct_reported": 70,
                "pressure_bar": 5.0, "weight_g": i * 0.1, "volume_ml": i * 0.1} for i in range(200)]
    assert resistance_course(samples) is None


def test_journal_time_above_the_threshold_counts_only_samples_at_pressure():
    from describe_hf_capture import journal_measures, journal_text

    m = journal_measures(_journal_capture())
    assert abs(m["time_above_s"] - 18.5) < 1e-6
    capture = _journal_capture()
    for sample in capture["samples"]:
        if 20_000 <= sample["t_ms"] < 25_000:
            sample["pressure_bar"] = 7.0
    assert abs(journal_measures(capture)["time_above_s"] - 13.5) < 1e-6
    text = journal_text(m)
    assert "temps à ≥ 8 bar" in text and "perte du maximum à la fin" in text


def _v4_capture(**extra):
    """Infusion v4 synthétique : pré-chauffe 2 s, remplissage 3 s, pré-infusion 3 s,
    montée 2 s, deux phases `brew` (6 bar puis 9 bar), gouttes 2 s."""
    phases = [
        {"name": "fill", "kind": "filling", "pump": {"control": "flow", "flow_ml_s": 4.0}, "duration_s": 10,
         "exits": [{"measure": "pressure", "op": ">=", "value": 0.8}]},
        {"name": "soak", "kind": "preinfusion", "pump": {"control": "pressure", "pressure_bar": 2.0},
         "duration_s": 3, "exits": []},
        {"name": "rise", "kind": "ramp", "pump": {"control": "pressure", "pressure_bar": 6.0},
         "duration_s": 2, "exits": []},
        {"name": "hold", "kind": "brew", "pump": {"control": "pressure", "pressure_bar": 6.0},
         "duration_s": 10, "exits": [{"measure": "pumped", "op": ">=", "value": 100.0}]},
        {"name": "finish", "kind": "brew", "pump": {"control": "pressure", "pressure_bar": 9.0},
         "duration_s": 60, "exits": [{"measure": "weight", "op": ">=", "value": 36.0}]},
    ]

    def sample(t):
        # Bornes : 2 / 5 / 8 / 10 / 20 / 30 s (arrêt de la pompe), gouttes jusqu'à 32 s.
        if t < 2:
            mode, index = "thermal_preheat", None
        elif t < 5:
            mode, index = "filling", 0
        elif t < 8:
            mode, index = "preinfusion", 1
        elif t < 10:
            mode, index = "ramp", 2
        elif t < 20:
            mode, index = "infusion", 3
        elif t < 30:
            mode, index = "infusion", 4
        else:
            mode, index = "cooldown", None
        pressure = {None: 0.2, 0: 0.9, 1: 2.0, 2: 4.0, 3: 6.0, 4: 9.0}[index]
        setpoint = {None: 0.0, 0: 0.0, 1: 2.0, 2: 6.0, 3: 6.0, 4: 9.0}[index]
        weight = max(0.0, t - 12) * 2.0 if t < 30 else 36.0 + min(t - 30, 2) * 0.25
        return {"t_ms": round(t * 1000), "mode": mode, "phase_index": index, "flags": 0x0F,
                "pump_pct_reported": 60 if 2 <= t < 30 else 0, "pressure_bar": pressure,
                "pressure_setpoint_bar": setpoint,
                "flow_setpoint_ml_s": 4.0 if index == 0 else None,
                "regulation": "off" if index is None else "pressure",
                "weight_g": weight, "volume_ml": max(0.0, min(t, 30) - 2) * 5.0,
                "boiler_temperature_c": 93.0}

    samples = [sample(i / 10) for i in range(321)]
    return {"schema": "coffeeflow.hf_capture.v4", "origin": "brew", "view": "calibrated",
            "started_at_us": 0, "ended_at_us": 32_000_000, "sample_count": len(samples),
            "profile": {"format": 1, "name": "synthetic", "dose_g": 18.0, "temperature_c": 93.0,
                        "stop_lead_g": 0.5, "phases": phases},
            "session": None, "samples": samples, **extra}


def test_a_v4_capture_is_accepted():
    capture = _v4_capture()
    assert validate_capture(capture) is capture


def test_v4_target_pressure_comes_from_the_profile_then_the_setpoints():
    from describe_hf_capture import resolve_target_pressure

    capture = _v4_capture()
    # Première phase `brew` : 6 bar, pas les 9 bar de la suivante.
    assert resolve_target_pressure(capture, None) == 6.0
    assert resolve_target_pressure(capture, 8.0) == 8.0
    capture["profile"]["phases"][3]["pump"] = {"control": "flow", "flow_ml_s": 2.0}
    assert resolve_target_pressure(capture, None) == 9.0
    assert resolve_target_pressure(_v4_capture(profile=None), None) == 9.0
    assert resolve_target_pressure(_journal_capture(), None) == 9.0


def test_v4_shot_summary_segments_follow_the_kinds_and_infusion_starts_at_the_first_brew():
    from describe_hf_capture import shot_summary

    shot = shot_summary(_v4_capture()["samples"])
    segments = shot["segments"]
    assert segments["filling"][0] == 2.0 and segments["preinfusion"][0] == 5.0
    assert segments["ramp"][0] == 8.0 and segments["infusion"][0] == 10.0
    assert segments["drip"][0] == 30.0
    # Du début de la première phase `brew` à l'arrêt de la pompe, sans seuil de pression.
    assert abs(shot["infusion_s"] - 20.0) < 0.01
    assert abs(shot["infusion_ml_s"] - 5.0) < 0.05
    assert abs(shot["infusion_cup_g_s"] - 36.0 / 20.0) < 0.02


def test_v4_infusion_without_brew_starts_at_the_first_ramp():
    from describe_hf_capture import shot_summary

    capture = _v4_capture()
    for sample in capture["samples"]:
        if sample["mode"] == "infusion":
            sample["mode"] = "ramp"
    assert abs(shot_summary(capture["samples"])["infusion_s"] - 22.0) < 0.01


def test_v4_plateau_starts_two_seconds_after_the_first_brew():
    from describe_hf_capture import puck_resistance

    plateau = puck_resistance(_v4_capture()["samples"])
    assert abs(plateau["start_s"] - 12.0) < 0.01 and abs(plateau["end_s"] - 29.9) < 0.01
    assert plateau["cup_g_s"] == 2.0


def test_v4_journal_lists_the_profile_phases_with_their_end_reason():
    from describe_hf_capture import journal_measures, journal_rows

    measures = journal_measures(_v4_capture())
    assert measures["thermal"]["setpoint_c"] == 93.0 and measures["thermal"]["setpoint_source"] == "profil"
    assert measures["threshold_bar"] == 5.0
    assert measures["stop_s"] == 30.0
    rows = {row["name"]: row for row in measures["profile_phases"]}
    assert rows["fill"]["duration_s"] == 3.0 and rows["fill"]["reason"] == "pressure >= 0.8"
    assert rows["soak"]["kind"] == "preinfusion" and rows["soak"]["reason"] == "durée 3.0 s"
    assert abs(rows["fill"]["volume_ml"] - 15.0) < 0.01
    assert rows["soak"]["pressure_end_bar"] == 2.0 and rows["finish"]["pressure_end_bar"] == 9.0
    assert rows["hold"]["duration_s"] == 10.0 and rows["hold"]["reason"] == "durée 10.0 s"
    # Le dernier échantillon de la phase est à 35,8 g : l'arrêt anticipe de 0,5 g.
    assert rows["finish"]["reason"] == "weight >= 36 (anticipation)"
    phase_rows = [row for row in journal_rows(measures) if row[0] == "Phases du profil"]
    assert [row[1] for row in phase_rows] == ["1. fill (filling)", "2. soak (preinfusion)", "3. rise (ramp)",
                                              "4. hold (brew)", "5. finish (brew)"]
    assert "pression de fin 2.00 bar, fin : durée 3.0 s" in phase_rows[1][2]


def test_v4_phase_never_reached_is_reported_as_such():
    from describe_hf_capture import journal_measures

    capture = _v4_capture()
    capture["profile"]["phases"].append(dict(capture["profile"]["phases"][-1], name="late"))
    assert journal_measures(capture)["profile_phases"][-1]["reason"] == "non atteinte"


def test_v4_report_keeps_the_usual_lines_and_adds_the_profile():
    from describe_hf_capture import journal_rows, journal_measures, render_report

    labels = {(group, label) for group, label, _ in journal_rows(journal_measures(_v4_capture(), 9.0))}
    old = {(group, label) for group, label, _ in journal_rows(journal_measures(_journal_capture()))}
    # Mêmes lignes qu'une capture antérieure, hors régulation, session et cible débit.
    # Les libellés qui citent la consigne ou la dose dépendent de ce que la capture sait du profil.
    assert {item for item in old if item[0] not in ("Régulation", "Session guidée", "Profil")
            and not item[1].startswith(("écart à la consigne", "poids final / dose"))} <= labels
    assert ("Profil", "nom") in labels
    html = render_report(_v4_capture(), Path("capture.json"))
    assert "Phases du profil" in html and "synthetic" in html and "depuis la phase d&#x27;infusion" in html
    assert "montée" in html


def test_v4_report_leaves_the_threshold_to_an_explicit_option():
    from describe_hf_capture import journal_measures

    assert journal_measures(_v4_capture(), 8.0)["threshold_bar"] == 7.0


def test_v4_journal_counts_from_the_end_of_the_preinfusion_like_older_captures():
    from describe_hf_capture import journal_measures, journal_rows

    capture = _v4_capture()
    for sample in capture["samples"]:
        t = sample["t_ms"] / 1000
        sample["boiler_temperature_c"] = 90.0 + t / 10
        # Fin de montée au-dessus du seuil de 5 bar, avant la phase `brew` à 10 s.
        if 9.0 <= t < 10.0:
            sample["pressure_bar"] = 5.5
        if 20.0 <= t < 21.0:
            sample["regulation"] = "cup_flow"
    measures = journal_measures(capture)
    assert measures["infusion_start_s"] == 10.0 and measures["preinfusion_end_s"] == 8.0
    assert abs(measures["preinfusion_end_to_stop_s"] - 22.0) < 1e-9
    # Goutte à 12,2 s (poids = 2 × (t − 12)).
    assert abs(measures["drop"]["since_s"] - 2.2) < 1e-9
    assert abs(measures["drop"]["since_preinfusion_end_s"] - 4.2) < 1e-9
    # Seuil cherché dès la montée, comme avant v4 quand la montée faisait partie de l'infusion.
    assert measures["reached"]["t_s"] == 9.0
    assert abs(measures["reached"]["since_preinfusion_end_s"] - 1.0) < 1e-9
    assert abs(measures["reached"]["since_s"] + 1.0) < 1e-9
    assert abs(measures["from_threshold"]["duration_s"] - 21.0) < 1e-9
    assert abs(measures["time_above_s"] - 21.0) < 0.11
    assert abs(measures["arrivals_since_preinfusion_end_s"][18] - (21.0 - 8.0)) < 1e-9
    assert abs(measures["arrivals_s"][18] - (21.0 - 10.0)) < 1e-9
    # Δ NTC de la pré-infusion : de 5 à 8 s, sans la montée ; la montée à part.
    thermal = measures["thermal"]
    assert abs(thermal["preinfusion_delta_c"] - 0.3) < 1e-9
    assert abs(thermal["preinfusion_end_c"] - 90.8) < 1e-9
    assert abs(thermal["ramp_delta_c"] - 0.2) < 1e-9
    rows = {(group, label): value for group, label, value in journal_rows(measures)}
    assert rows[("Repères", "fin de la pré-infusion (début de la montée)")] == "8.00 s"
    assert rows[("Première goutte", "depuis la fin de la pré-infusion")] == "4.20 s"
    assert rows[("Arrivée en tasse", "18 g, depuis la fin de la pré-infusion")] == "13.00 s"
    assert rows[("Thermique", "Δ NTC pendant la montée")] == "+0.20 °C"
    assert "débit en tasse 1.0 s" in rows[("Régulation", "durées en infusion")]


def test_older_captures_have_no_preinfusion_end_lines():
    from describe_hf_capture import journal_measures, journal_rows

    measures = journal_measures(_journal_capture())
    assert measures["preinfusion_end_s"] == measures["infusion_start_s"]
    labels = {label for _, label, _ in journal_rows(measures)}
    assert not any("fin de la pré-infusion" in label or label == "Δ NTC pendant la montée" for label in labels)


def test_weights_count_from_the_first_filling_sample():
    from describe_hf_capture import journal_measures

    tared = _journal_capture(profile={"dose_g": 7.0})
    untared = json.loads(json.dumps(tared))
    for sample in untared["samples"]:
        sample["weight_g"] += 1.7
        sample["weight_mean_g"] = sample["weight_g"]
    shifted = validate_capture(untared)
    filling = next(s for s in shifted["samples"] if s["mode"] == "filling")
    assert filling["weight_g"] == 0.0 and filling["weight_mean_g"] == 0.0
    assert untared["samples"][0]["weight_g"] == 1.7
    m, ref = journal_measures(shifted), journal_measures(tared)
    for key in ("stop_weight_g", "final_weight_g", "ratio"):
        assert abs(m[key] - ref[key]) < 1e-9
    assert abs(m["reached"]["weight_g"] - ref["reached"]["weight_g"]) < 1e-9
    assert [round(v, 2) for v in m["arrivals_s"].values()] == [round(v, 2) for v in ref["arrivals_s"].values()]


def test_a_capture_without_filling_keeps_its_weights():
    capture = {"schema": "coffeeflow.hf_capture.v4", "origin": "purge",
               "samples": [{"t_ms": 0, "mode": "purge", "flags": 0x0F, "weight_g": 3.0}]}
    assert validate_capture(capture) is capture
