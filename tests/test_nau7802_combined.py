"""Vérifie le NAU7802 de la carte scale, branchée sur J13 de combined v3.

Lancer avec `mpremote run tests/test_nau7802_combined.py`, la cellule à vide.
Le script met le NAU7802 en route (LDO 4,2 V, 10 SPS), lit sa température
puis passe au gain 128 et enchaîne trois phases minutées, chacune annoncée :

  1. repos   : la cellule ne doit pas être saturée, ni figée, ni bruyante
  2. appui   : appuyer franchement sur la barre, le brut doit bouger
  3. relâche : lâcher, le brut doit revenir près du zéro de la phase 1 ;
     le retour est suivi pendant 20 s, par demi-seconde, pour voir s'il
     rebondit, revient lentement ou reste décalé

Après chaque phase, une lecture de l'ADS1115 (AIN0 = +3V3) et du TMP102
vérifie que le bus partagé n'est pas bloqué.

CRSD (REG0x11 bit 7) reste à 0 : sinon le NAU7802 tient SDA bas pour signaler
une conversion et bloque le bus qu'il partage avec le TMP102 et l'ADS1115.
"""

import time
from machine import I2C, Pin

NAU = 0x2A
TMP102 = 0x48
ADS1115 = 0x49

# Code de révision lu dans REG0x1F une fois le circuit numérique alimenté (PUD)
REVISION = 0x0F
VREF = 4.2  # LDO interne, VLDO = 001
SPS = 10

# Capteur de température : 109 mV à 25 °C et 360 µV/°C, valeurs typiques sans
# étalonnage ni tolérance dans la fiche. L'écart au TMP102 est indicatif, et
# les deux puces ne sont pas sur la même carte
TEMP_V25 = 0.109
TEMP_V_PER_C = 0.000360

# 24 bits signés : saturation à ±8 388 608
ADC_LIMIT = 8_000_000
# Mesuré le 23/11 à 10 SPS : environ 75 comptes crête-à-crête au repos, et
# +67 000 comptes pour 100 g, soit 670 comptes par gramme. 20 000 comptes, c'est
# une trentaine de grammes, bien moins qu'un appui à la main
PRESS_MIN = 20_000
REST_P2P_MAX = 500
# Le zéro a dérivé d'une centaine de comptes entre deux lancements (mise en
# température) ; au-delà de 500 comptes, moins d'un gramme, la barre frotte
RETURN_MAX = 500
# AIN0 de l'ADS1115 lit +3V3
V3V3_MIN = 3.1
V3V3_MAX = 3.5

REST_S = 3
PRESS_S = 6
RELEASE_S = 20
# Le zéro retrouvé se juge sur les dernières secondes du retour
RELEASE_TAIL_S = 3

i2c = I2C(0, sda=Pin(5), scl=Pin(6), freq=100_000)
failures = []


def check(ok, label):
    print("  [{}] {}".format("OK " if ok else "KO ", label))
    if not ok:
        failures.append(label)
    return ok


def rd(reg):
    return i2c.readfrom_mem(NAU, reg, 1)[0]


def wr(reg, val):
    i2c.writeto_mem(NAU, reg, bytes([val]))


def wait(cond, timeout_ms, what):
    t = time.ticks_ms()
    while not cond():
        if time.ticks_diff(time.ticks_ms(), t) > timeout_ms:
            raise RuntimeError(what)


def conversion():
    wait(lambda: rd(0x00) & 0x20, 500, "CR jamais levé")
    b = i2c.readfrom_mem(NAU, 0x12, 3)
    v = b[0] << 16 | b[1] << 8 | b[2]
    return v - (1 << 24) if v & 0x800000 else v


def conversions(n, show_every=0, zero=None):
    vals = []
    for i in range(n):
        v = conversion()
        vals.append(v)
        if show_every and i % show_every == 0:
            print("    brut={:>9}  écart={:>+9.0f}".format(v, v - zero))
    return vals


def mean(vals):
    return sum(vals) / len(vals)


def tmp102_c():
    raw = i2c.readfrom_mem(TMP102, 0x00, 2)
    t = (raw[0] << 8 | raw[1]) >> 4
    if t & 0x800:
        t -= 0x1000
    return t * 0.0625


def ads_ain0_v():
    # Single-shot, AIN0 contre GND, PGA ±4,096 V, 128 SPS, comparateur coupé
    cfg = 0x8000 | 0x4 << 12 | 0x1 << 9 | 0x1 << 8 | 0x4 << 5 | 0x3
    i2c.writeto_mem(ADS1115, 0x01, bytes([cfg >> 8, cfg & 0xFF]))
    time.sleep_ms(10)
    raw = i2c.readfrom_mem(ADS1115, 0x00, 2)
    v = raw[0] << 8 | raw[1]
    if v & 0x8000:
        v -= 0x10000
    return v * 4.096 / 32768


def bus_check(when):
    try:
        v = ads_ain0_v()
        t = tmp102_c()
    except OSError as e:
        check(False, "bus libre {} (erreur I2C : {})".format(when, e))
        return None
    check(V3V3_MIN < v < V3V3_MAX,
          "bus libre {} : ADS1115 AIN0 = {:.3f} V, TMP102 = {:.2f} °C".format(when, v, t))
    return t


def countdown(msg, n=3):
    print(msg)
    for i in range(n, 0, -1):
        print("   ", i)
        time.sleep(1)


print("== Bus I2C")
found = i2c.scan()
print("  scan:", [hex(a) for a in found])
check(TMP102 in found, "TMP102 présent en 0x48")
check(ADS1115 in found, "ADS1115 présent en 0x49")
if not check(NAU in found, "NAU7802 présent en 0x2A"):
    raise SystemExit
bus_check("avant la mise en route")

print()
print("== Mise en route du NAU7802")
# Remise à zéro des registres (RR), puis alimentation du circuit numérique (PUD)
wr(0x00, 0x01)
time.sleep_ms(1)
wr(0x00, 0x02)
wait(lambda: rd(0x00) & 0x08, 100, "PUR jamais levé")
check(rd(0x1F) & 0x0F == REVISION, "révision 0x{:X}".format(rd(0x1F) & 0x0F))

wr(0x11, (rd(0x11) | 0x10) & 0x7F)  # WPD = 1 (les 2,2 kΩ suffisent), CRSD = 0
wr(0x02, 0x00)  # 10 SPS
wr(0x15, 0x30)  # horloge du chopper coupée, comme le demande la fiche
wr(0x1C, rd(0x1C) | 0x80)  # PGA_CAP_EN : Cfilter sur VIN2
wr(0x00, 0x02 | 0x04 | 0x80)  # PUD, PUA, AVDDS (LDO interne)

print()
print("== Température")
# La fiche demande le gain 2 pour le capteur : au-delà, le PGA écrête
wr(0x01, 0x09)  # VLDO = 001 (4,2 V), gain 2
wr(0x11, rd(0x11) | 0x02)  # TS : entrée du PGA sur le capteur de température
time.sleep_ms(600)  # établissement du LDO
wr(0x00, rd(0x00) | 0x10)  # CS
conversions(6)
raw_t = mean(conversions(10))
# Pleine échelle différentielle : ±0,5 × VREF pour ±2^23 à l'entrée de l'ADC.
# Les 109 mV de la fiche se lisent après le ×2 du PGA : on ne divise pas par
# le gain (le 23/11, diviser donnait 54 mV, soit −127 °C pour 23,75 °C au TMP102)
v_t = raw_t / (1 << 23) * 0.5 * VREF
nau_c = 25 + (v_t - TEMP_V25) / TEMP_V_PER_C
tmp_c = tmp102_c()
print("  NAU7802 : {:.1f} mV -> {:.1f} °C (typique, non étalonné)".format(v_t * 1000, nau_c))
print("  TMP102  : {:.2f} °C".format(tmp_c))
print("  écart NAU7802 − TMP102 : {:+.1f} °C".format(nau_c - tmp_c))

# Retour sur le pont au gain 128 ; l'étalonnage d'offset se refait après
# chaque changement de gain ou d'entrée
wr(0x11, rd(0x11) & ~0x02 & 0xFF)
wr(0x01, 0x0F)  # VLDO = 001 (4,2 V), gain 128
wr(0x02, rd(0x02) | 0x04)  # CALS
wait(lambda: not rd(0x02) & 0x04, 2000, "étalonnage bloqué")
check(not rd(0x02) & 0x08, "étalonnage d'offset sans CAL_ERR")
conversions(6)

print()
print("== 1. Repos ({} s) — ne rien toucher".format(REST_S))
rest = conversions(REST_S * SPS)
zero = mean(rest)
p2p = max(rest) - min(rest)
print("  moyenne={:.0f}  crête-à-crête={}  n={}".format(zero, p2p, len(rest)))
check(abs(zero) < ADC_LIMIT, "brut hors saturation (|{:.0f}| < {})".format(zero, ADC_LIMIT))
check(p2p > 0, "brut vivant (il varie d'une lecture à l'autre)")
check(p2p < REST_P2P_MAX, "bruit au repos < {} comptes".format(REST_P2P_MAX))
bus_check("après le repos")

print()
countdown("== 2. Appui ({} s) — appuyer sur la barre ou poser la masse dans…".format(PRESS_S))
press = conversions(PRESS_S * SPS, show_every=SPS // 2, zero=zero)
peak = max(press, key=lambda v: abs(v - zero))
delta = peak - zero
# Une masse posée donne un palier : sa moyenne sur les 2 dernières secondes,
# sans la secousse de la pose, sert à estimer les comptes par gramme
settled = mean(press[-2 * SPS:]) - zero
print("  écart max={:+.0f} comptes, palier des 2 dernières s={:+.0f} comptes".format(delta, settled))
if check(abs(delta) > PRESS_MIN, "la cellule répond à l'appui (> {} comptes)".format(PRESS_MIN)):
    check(abs(peak) < ADC_LIMIT, "pas de saturation sous l'appui")
    print("  sens: {}".format("positif" if delta > 0 else
                              "NÉGATIF — fils S+/S- ou E+/E- inversés, ou cellule retournée"))
bus_check("après l'appui")

print()
countdown("== 3. Relâche ({} s) — lâcher ou retirer la masse dans…".format(RELEASE_S))
# Par demi-seconde : moyenne, plus bas et plus haut des 5 lectures, en écart
# au zéro de la phase 1. À 10 SPS, une vibration au-delà de 5 Hz ne se voit
# pas, mais un rebond lent ou un retour qui traîne, si
release = []
half = SPS // 2
print("     t   moyenne     min     max")
for k in range(RELEASE_S * 2):
    block = [v - zero for v in conversions(half)]
    release += block
    print("  {:>4.1f}  {:>+8.0f} {:>+7.0f} {:>+7.0f}".format(
        (k + 1) / 2, mean(block), min(block), max(block)))
tail = release[-RELEASE_TAIL_S * SPS:]
drift = mean(tail)
after_1s = release[SPS:]
print("  écart au zéro : à 1 s={:+.0f}  {} dernières s={:+.0f}  plage après 1 s={:+.0f}..{:+.0f}".format(
    mean(release[SPS:2 * SPS]), RELEASE_TAIL_S, drift, min(after_1s), max(after_1s)))
check(abs(drift) < RETURN_MAX, "retour au zéro (< {} comptes)".format(RETURN_MAX))
bus_check("à la fin")

print()
if failures:
    print("ÉCHEC — {} point(s) :".format(len(failures)))
    for f in failures:
        print("  -", f)
else:
    print("MONTAGE OK")
