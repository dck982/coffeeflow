import time
from array import array
from machine import PWM, RTC, Pin

# Bench test of a gear pump (MPB010, MPB015) on combined v3, free outlet.
# Run with: mpremote rtc --set run tests/test_gear_pump_bench.py  (Ctrl-C stops
# the pump). rtc --set copies the Mac's local time, printed at each step to
# line up with the XDB401 capture.
#
# PUMP_SPEED on GPIO1: 1 kHz PWM through U8 channel 1 and a 2 x 2.2 kOhm /
# 2.2 uF filter to the brown wire. Setpoint = duty x 4.86 V (0.976 x yellow
# at 4.98 V, measured on the MPB003; the other models are assumed to use
# the same electronics).
# PUMP_TACHO on GPIO3: follows the blue wire through U8 channel 2,
# 2 pulses per turn. Falling edges are timestamped.
#
# PLAN is run in order, with no stop between steps. Each step is
# ("pct", duty in %, seconds), ("V", setpoint, seconds) or
# ("rpm", target, seconds). An "rpm" target
# goes through the MPB003 law, V = (rpm + 115) / 1045; the measured rpm
# tells the pump's own law. A step where the tachometer stays silent for
# SILENT_MS ends there: setpoint to 0 for 500 ms, which also clears the
# stall protection, then the next step starts from rest. The run ends
# when MAX_ML is reached.

PLAN = [
    ("V", 2.0, 3),
]

SETTLE_MS = 1000  # left out of the step summary
SILENT_MS = 1000

FULL_SCALE_V = 4.86
RPM_PER_V = 1045
RPM_OFFSET = 115

ML_PER_TURN = 0.36  # MPB015, maker's curve; MPB010: 0.28, datasheet
MAX_ML = 100  # stop before the outlet tray overflows

PWM_PIN = 1
TACH_PIN = 3

N_EDGES = 2048
stamps = array("L", bytes(4 * N_EDGES))
n_edges = 0
total_edges = 0
last_us = 0


def on_edge(pin):
    global n_edges, total_edges, last_us
    t = time.ticks_us()
    last_us = t
    total_edges += 1
    if n_edges < N_EDGES:
        stamps[n_edges] = t
        n_edges += 1


def rpm_stats(first):
    # Mean rpm from edge `first` on, and the slowest and fastest interval.
    n = n_edges
    if n - first < 2:
        return None
    span = time.ticks_diff(stamps[n - 1], stamps[first])
    mean = (n - 1 - first) * 30000000 / span
    lo = hi = time.ticks_diff(stamps[first + 1], stamps[first])
    for i in range(first + 2, n):
        d = time.ticks_diff(stamps[i], stamps[i - 1])
        if d < lo:
            lo = d
        if d > hi:
            hi = d
    return mean, 30000000 / hi, 30000000 / lo, n - first


def clock():
    d = RTC().datetime()
    return "%02d:%02d:%02d.%03d" % (d[4], d[5], d[6], d[7] // 1000)


def step_volts(kind, value):
    if kind == "pct":
        return value / 100 * FULL_SCALE_V
    if kind == "V":
        return value
    return (value + RPM_OFFSET) / RPM_PER_V


def set_volts(v):
    duty = min(max(v / FULL_SCALE_V, 0.0), 1.0)
    pwm.duty_u16(int(duty * 65535 + 0.5))
    return duty


def displaced_ml():
    return total_edges / 2 * ML_PER_TURN


def run_step(kind, value, seconds):
    # Returns "ok", "stopped" or "water".
    global n_edges, last_us
    v = step_volts(kind, value)
    duty = set_volts(v)
    n_edges = 0
    start = time.ticks_ms()
    last_us = time.ticks_us()
    settled = None
    second = 1
    print("\n%s  %s %g for %d s: %.3f V, duty %.2f %%" % (clock(), kind, value, seconds, v, duty * 100))
    result = "ok"
    while True:
        time.sleep_ms(20)
        elapsed = time.ticks_diff(time.ticks_ms(), start)
        if settled is None and elapsed >= SETTLE_MS:
            settled = n_edges
        if elapsed >= second * 1000:
            print("  %d s: %d edges, about %d ml so far" % (second, n_edges, int(displaced_ml())))
            second += 1
        if elapsed >= seconds * 1000:
            break
        if time.ticks_diff(time.ticks_us(), last_us) > SILENT_MS * 1000:
            print("  stopped: no tacho edge for %d ms" % SILENT_MS)
            result = "stopped"
            break
        if displaced_ml() > MAX_ML:
            print("  water limit: about %d ml displaced" % int(displaced_ml()))
            result = "water"
            break
    print("  %s  end of step" % clock())
    s = rpm_stats(settled if settled is not None else 0)
    if s:
        mean, slow, fast, n = s
        print("  %.0f rpm (intervals %.0f-%.0f rpm, %d edges)" % (mean, slow, fast, n))
    return result


Pin(PWM_PIN, Pin.OUT, value=0)
pwm = PWM(Pin(PWM_PIN), freq=1000, duty_u16=0)
tach = Pin(TACH_PIN, Pin.IN)
tach.irq(trigger=Pin.IRQ_FALLING, handler=on_edge)

try:
    if RTC().datetime()[0] < 2025:
        print("clock not set: run with mpremote rtc --set run ...")
    print("setpoint 0, tacho level %d, waiting 1 s" % tach.value())
    time.sleep(1)
    if total_edges:
        print("warning: %d tacho edges at rest" % total_edges)
    total_edges = 0
    for kind, value, seconds in PLAN:
        result = run_step(kind, value, seconds)
        if result == "water":
            break
        if result == "stopped":
            set_volts(0)
            time.sleep_ms(500)
finally:
    pwm.duty_u16(0)
    pwm.deinit()
    Pin(PWM_PIN, Pin.OUT, value=0)
    tach.irq(handler=None)
    print(
        "\n%s  setpoint 0, %d edges = %.1f turns, about %d ml displaced at %.2f ml/turn"
        % (clock(), total_edges, total_edges / 2, int(displaced_ml()), ML_PER_TURN)
    )
