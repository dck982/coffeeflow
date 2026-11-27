# print/

Pièces FDM de coffeeflow. Vue d'ensemble, câblage et brochage : `../README.md` et `../docs/cablage.md`.

Cinq boîtiers autour de la machine :

- **`boitier_ps`** — alimentation RECOM et Wago 230 V, intérieur, face ouest le long du réservoir
- **`boitier_dc`** — XIAO ESP32-S3 + Grove Shield, M5Stack Unit CAN Bus, Wago 5 V ; intérieur, zone froide entre le module PID et le cadran manomètre
- **`boitier_ac`** — dimmer 4 A DimmerLink et M5Stack Unit SSR ; accolé au DC
- **`boitier_pid`** — HW-399 et Wago 5 V / GND pour commander le SSR de chaudière fourni avec la machine
- **UI** — `screen_wedge` + `screen_base`, façade, écran Waveshare 4,3", ADS1115 et sonde NTC chaudière ; l'emplacement prévu pour le LDO AMS1117 est inutilisé depuis le raccordement du pont NTC au port Sensor AD

`boitier_dc` et `boitier_ac` sont **côte à côte et reliés par un couvercle commun** (`couvercle_acdc`) ; l'assemblage des deux bacs est `ensemble_boitiers`.

nurb sert **ce** dossier (un projet nurb est un répertoire qui contient `parts/`) :

```
cd print
nurb dev          # http://127.0.0.1:7373
nurb export canal
```

**Python :** sur cette machine, préférer **`uv`** (`uv run …`, `uv run --with nurb …`). Le binaire système `python` / `python3` n’est pas fiable ici ; `nurb` lui-même est installé via `uv tool install nurb` et reste sur le PATH.

**Export :** format préféré **3MF** (`printer.toml` → `[export] formats = ["3mf"]`). Bambu Studio peut avertir sur la version 1.41 du 3MF nurb ; l’objet s’importe quand même. STL uniquement si besoin (`nurb export … --formats stl`).

## Les objets

| Fichier | Rôle |
| --- | --- |
| `parts/boitier_ps.py` | Bac de l'alimentation (RECOM, Wago 230 V, Wago 5 V) |
| `parts/couvercle_ps.py` | Couvercle du bac alimentation |
| `parts/boitier_dc.py` | Bac intérieur ouest : XIAO + Shield, Unit CAN Bus, Wago 5 V |
| `parts/boitier_ac.py` | Bac intérieur est : dimmer et SSR |
| `parts/boitier_pid.py` / `parts/couvercle_pid.py` | Boîtier du HW-399 et des Wago 5 V / GND, et son couvercle |
| `parts/ensemble_boitier_pid.py` | Assemblage du boîtier PID et de son couvercle |
| `parts/couvercle_acdc.py` | Couvercle unique des deux bacs |
| `parts/ensemble_boitiers.py` | Assemblage DC + AC |
| `parts/passe_cable.py` | Passe-câble fileté pour le trou Ø16 de l'ex-bouton brew (câble CAN) |
| `parts/ecrou_passe_cable.py` | Écrou SW22 du passe-câble |
| `parts/ensemble_passe_cable.py` | Assemblage passe-câble + écrou + tôle Ø16 |
| `parts/screen_wedge.py` | Cadre de l'écran Waveshare (vis M2.5 à l'arrière) |
| `parts/screen_base.py` | Berceau du wedge |
| `parts/screen_assembly.py` | Assemblage wedge + base |
| `parts/canal.py` | Goulotte de guidage des fils |
| `parts/goujon_indexage.py` | Goujon anti-rotation de `screen_base`, à 20 mm du passe-câble |
| `parts/scale_*.py` | Balance dans le drip tray (cellule 1 kg + carte `pcb/scale`), en PETG sauf mention : `scale_base` (socle : cellule, butée haute, boîtier du PCB), `scale_lid`, `scale_washer` (×3, sous la tôle), `scale_adapter`, `scale_tower`, `scale_grille_inner` (variante tôle 304 de 1 mm pour JLCCNC : `scale_grille_inner_sheet` sur la pièce imprimée `scale_grille_inner_mount`, assemblées dans `scale_grille_inner_sheet_assembly` ; tour entaillée pour leurs goujons : variante `scale_tower_studs`), `scale_grille_outer` (variante tôle 1 mm pour un devis JLCCNC : `scale_grille_outer_sheet`), `scale_tray` (imprimé debout sur sa face avant : variante `scale_tray_standing`), `scale_bumper` (TPU 90A), `scale_assembly`. Conception : [`../docs/tray-with-scale.md`](../docs/tray-with-scale.md), « Phase 2 » ; repère et niveaux communs : `scale_layout()` dans `system.py` |
| `measurements.toml` | Cotes (Wago, aimants, Helutherm, M3, modules) |
| `printer.toml` | P2S |
| `system.py` | Filet imprimable, puits d'aimant couchés, ouvertures des modules |

Vers la façade : **câble CAN** (paire torsadée orange/gris) par le trou **Ø 16 mm** de l'ancien bouton brew, avec `passe_cable` ; la sonde NTC de chaudière rejoint le boîtier de l'écran voisin. Le 5 V de l'écran vient de `boitier_ps` par un bornier adaptateur USB-C. Le 230 V ne quitte pas le compartiment technique. Détail du pont NTC : [`docs/ntc_ads1115_calibration.md`](../docs/ntc_ads1115_calibration.md).

Encombrements machine : `../docs/profitec_go.html`.

## Matière

**PLA HT recuit** pour les boîtiers : après recuit, la tenue en température monte à **140 °C**, très au-dessus des 40–50 °C du compartiment technique, et sans le fluage du PLA standard dès ~45 °C. La machine tourne 10–15 min, deux fois par jour, et reste à l'ambiante le reste du temps.

Le recuit **retire les pièces** : vérifier les cotes fit-critiques (puits d'aimant, logements Wago, inserts, filet du passe-câble) **après** recuit, pas sur la pièce sortie du plateau.

`screen_wedge` est la pièce visible : l'*ironing* de sa face supérieure est la raison de son réglage à part.

`printer.toml` déclare `material = "petg"` : la P2S imprime en PETG. `nurb export` embarque le profil Bambu PETG Basic de la P2S, quelle que soit la matière d'une carte.

### Couvercles transparents (PETG)

La transparence vient de couches toutes posées dans le même sens, sans parois multiples ni coques : la lumière traverse alors des cordons parallèles au lieu de se diffuser sur des croisements. Recette retenue le 2026-11-05. Elle part de la recette « transparent PETG » du wiki Bambu, mais en couches de 0,2 au lieu de 0,1 : deux fois plus rapide, et jugée largement suffisante sur une éprouvette de 1,6 mm. Le 2026-11-05 toujours, des éprouvettes en 0,28 ont montré que la plaque la plus fine est la plus claire : 1,12 mm, en 4 couches, passe devant 1,40 et 1,6. Les lignes restent visibles, à cause du relief du dessus des cordons.

| Réglage | Valeur |
| --- | --- |
| Couche (et première couche) | 0,28, le maximum du profil A1 mini ; plaque d'un nombre entier de couches (1,12 = 4 couches) |
| Parois | 1 |
| Coques dessus / dessous | 0 / 0 |
| Remplissage | 100 %, rectiligne aligné, direction 0° |
| Largeur de ligne | 0,5 partout |
| Vitesses (parois, remplissage, première couche, ponts) | 30 mm/s, ralentissement en surplomb désactivé |
| Buse | 270 °C |
| Ventilateur | 0 % |
| Flow ratio | 1,01 |
| Rétraction | 0,3 mm |

Ces réglages sont enregistrés dans Bambu Studio comme deux profils utilisateur, un profil d'impression et un profil filament, à choisir à l'ouverture du 3MF : `nurb export` n'embarque que son profil par défaut (gyroïde 10 %, 3 parois). La face visible est celle du plateau : sur Textured PEI elle sort granuleuse et diffuse la lumière, un plateau lisse la rendrait plus claire.

## Wago et visserie

Côté machine : FASTON 6,3 × 0,8 mm isolées nylon. Côté mod : Wago 221 (412 / 415 / 423). Pas de piggyback.

- Vis **M3×10** classique (trou pilote 2,6 mm) ; **M2.5×8** pour l'écran dans le wedge
- Inserts laiton **M2.5×4** et **M3** (stock atelier) pour le montage des cartes
- Aimants **8 × 3 mm**, fond de puits 0,6 mm
- Helutherm 145 : **0,75 mm²** pour les ajouts 230 V pompe/vanne/alimentation (paires L/N sous gaine thermo), **0,25 mm²** en 5 V / signaux / CAN ; câblage de puissance chaudière : **1 mm²**

## Atelier

Bambu Lab P2S ; l'A1 Mini n'imprime plus que la pièce TPU, `scale_bumper`. Sécher le filament avant une pièce visible (le stringing se voit).

Contraintes d'une pièce : sa carte `parts/<nom>.md` (`## Don't`), pas un `docs/` à part.
