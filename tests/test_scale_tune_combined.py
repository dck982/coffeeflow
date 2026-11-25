"""Étalonne la balance et affiche le poids en continu, pour régler ses butées.

NAU7802 de la carte scale sur J13 de combined v3, XIAO sous MicroPython.
Lancer avec `mpremote run tests/test_scale_tune_combined.py`, rien sur la
cellule. Les réglages sont les constantes ci-dessous, à modifier entre deux
lancements :

  1. tare (3 s) : ne rien toucher
  2. étalonnage, si COUNTS_PER_G vaut None : poser MASS_G au signal,
     le palier donne les comptes par gramme, à reporter dans COUNTS_PER_G
  3. affichage continu jusqu'à Ctrl-C : poids, écart en comptes, minimum et
     maximum depuis la tare, deux fois par seconde

L'affichage continu sert aux deux butées :

  - vis de butée basse : le poids qui cesse de suivre la charge, ou qui baisse
    quand on visse, signale le contact de la vis sur la base
  - barre du couvercle : on soulève l'adaptateur doucement, le poids devient
    négatif puis se bloque sur un palier quand la cellule touche la barre.
    S'arrêter à −OVERLOAD_G sans palier : la barre est trop haute, et tirer
    plus fort abîmerait la cellule (la A est morte à 5–6 kg)
"""

import time
from machine import I2C, Pin

# Masse posée pour l'étalonnage, en grammes
MASS_G = 100.0
# Comptes par gramme, mesurés par une étape 2 précédente ; None relance
# l'étalonnage. Cellule B (provisoire) : 670. Cellule du 25/11 : 185 002 et
# 185 049 comptes pour 100 g sur deux lancements de test_nau7802_combined.py,
# même réglage du NAU7802 qu'ici
COUNTS_PER_G = 1850.5
# Au-delà, la cellule de 1 kg sort de sa charge nominale : l'affichage le crie
OVERLOAD_G = 1200

NAU = 0x2A
SPS = 10
# Moyenne de 5 conversions par ligne affichée : deux lignes par seconde
GROUP = 5
# 24 bits signés : à ±(2^23 − 1) le convertisseur est saturé
ADC_FULL = (1 << 23) - 1

TARE_S = 3
PLACE_S = 6
PLATEAU_S = 3

i2c = I2C(0, sda=Pin(5), scl=Pin(6), freq=100_000)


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


def conversions(n):
    return [conversion() for _ in range(n)]


def mean(vals):
    return sum(vals) / len(vals)


def countdown(msg, n=3):
    print(msg)
    for i in range(n, 0, -1):
        print("   ", i)
        time.sleep(1)


def start():
    """Met le NAU7802 en route comme tests/test_nau7802_combined.py, au gain 128.

    CRSD (REG0x11 bit 7) reste à 0 : sinon le NAU7802 tient SDA bas pour
    signaler une conversion et bloque le bus partagé avec le TMP102 et l'ADS1115.
    """
    if NAU not in i2c.scan():
        raise RuntimeError("NAU7802 0x2A introuvable")
    wr(0x00, 0x01)  # RR
    time.sleep_ms(1)
    wr(0x00, 0x02)  # PUD
    wait(lambda: rd(0x00) & 0x08, 100, "PUR jamais levé")
    wr(0x11, (rd(0x11) | 0x10) & 0x7F)  # WPD = 1, CRSD = 0
    wr(0x01, 0x0F)  # VLDO = 001 (4,2 V), gain 128
    wr(0x02, 0x00)  # 10 SPS
    wr(0x15, 0x30)  # horloge du chopper coupée, comme le demande la fiche
    wr(0x1C, rd(0x1C) | 0x80)  # PGA_CAP_EN
    wr(0x00, 0x02 | 0x04 | 0x80)  # PUD, PUA, AVDDS
    time.sleep_ms(600)  # établissement du LDO et du pont
    wr(0x00, rd(0x00) | 0x10)  # CS
    wr(0x02, rd(0x02) | 0x04)  # CALS
    wait(lambda: not rd(0x02) & 0x04, 2000, "étalonnage bloqué")
    if rd(0x02) & 0x08:
        raise RuntimeError("CAL_ERR")
    conversions(6)


start()
print("== NAU7802 en route")

print()
print("== 1. Tare ({} s) — ne rien toucher".format(TARE_S))
rest = conversions(TARE_S * SPS)
zero = mean(rest)
print("  zéro={:.0f} comptes, crête-à-crête={}".format(zero, max(rest) - min(rest)))
print("  plage depuis le zéro : {:+.0f} à {:+.0f} comptes".format(-ADC_FULL - zero, ADC_FULL - zero))

if COUNTS_PER_G is None:
    print()
    countdown("== 2. Étalonnage — poser {:.0f} g dans…".format(MASS_G))
    print("  attendre {} s sans toucher".format(PLACE_S))
    loaded = conversions(PLACE_S * SPS)
    plateau = loaded[-PLATEAU_S * SPS:]
    counts_per_g = (mean(plateau) - zero) / MASS_G
    # Masse oubliée ou posée en retard : le palier reste dans le bruit du zéro
    if counts_per_g < 10:
        raise SystemExit("  palier de {:+.0f} comptes : masse absente ?".format(mean(plateau) - zero))
    print("  palier={:+.0f} comptes, crête-à-crête={}".format(
        mean(plateau) - zero, max(plateau) - min(plateau)))
    print("  {:.1f} comptes/g -> reporter dans COUNTS_PER_G ; retirer la masse".format(
        counts_per_g))
    countdown("  affichage continu dans…")
else:
    counts_per_g = COUNTS_PER_G

print()
print("== 3. Affichage continu ({:.1f} comptes/g), Ctrl-C pour finir".format(counts_per_g))
print("  poids g   écart comptes   min g   max g")
low = high = 0.0
while True:
    vals = conversions(GROUP)
    grams = (mean(vals) - zero) / counts_per_g
    low = min(low, grams)
    high = max(high, grams)
    flags = []
    if max(abs(v) for v in vals) >= ADC_FULL:
        flags.append("SATURÉ")
    if abs(grams) > OVERLOAD_G:
        flags.append("SURCHARGE, relâcher")
    print("  {:>9.2f}  {:>+12.0f}  {:>8.1f}  {:>8.1f}  {}".format(
        grams, mean(vals) - zero, low, high, " ".join(flags)))
