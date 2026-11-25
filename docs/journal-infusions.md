# Journal des infusions

Ce journal consigne l'analyse de chaque infusion capturée tant que le
firmware n'est pas stabilisé. Il couvre l'hydraulique (remplissage,
pré-infusion, montée, débit) autant que la chauffe. Il ne décrit pas les
lois ; il dit ce que chaque infusion a montré et ce qu'on règle ensuite.

| Sujet | Document |
| --- | --- |
| Loi de chauffe pendant l'infusion, simulation, remboursement de la précharge | [chauffe-infusion.md](chauffe-infusion.md) |
| Régulation de la chaudière, sonde, journal thermique jusqu'au 4 octobre | [chauffe-chaudiere.md](chauffe-chaudiere.md) |
| Régulation au repos | [chauffe-repos.md](chauffe-repos.md) |
| Débit libre selon la puissance de pompe, choix de remplissage et de pré-infusion | [purge_sans_resistance.html](purge_sans_resistance.html) |
| Réglages (`filling.*`, `preinfusion.*`) et règles de fin de phase | [firmware.md](firmware.md) |

Les fichiers `captures/` sont locaux et ignorés par Git.

## Analyser une capture

La dernière capture HF se télécharge depuis l'écran, depuis la racine du
dépôt :

```sh
COFFEEFLOW_IP=192.168.2.58 \
COFFEEFLOW_HTTP_TOKEN=op://Private/CoffeeFlow/token \
op run -- firmware/rust/target/release/coffeetool download-hf
```

Elle est écrite dans `captures/yymmdd-HHMMSS.json`, horodatée au
téléchargement ; l'heure de l'infusion est `started_at_unix_s`.

Les mesures d'une entrée sortent de
`uv run firmware/analysis/describe_hf_capture.py captures/<capture>.json`,
avec `--dose-g` quand la dose a été pesée. Ne pas les recalculer avec du
Python écrit à la main pour l'occasion : une définition qui change d'une
entrée à l'autre rend les entrées incomparables. Le bloc « mesures du
journal » imprimé dans le terminal donne toutes les valeurs d'une entrée :
phases, première goutte, seuil de 8 bar, poids à l'arrêt et final,
plateau, arrivées en tasse, thermique, ratio et session guidée. Une mesure qui manque au
rapport s'ajoute au script, avec un test, avant d'entrer au journal.

La **résistance au plateau** est celle du script, imprimée dans le
terminal et affichée dans le rapport : pression moyenne de consigne − 1 bar
+ 2 s jusqu'au dernier échantillon d'infusion avant l'arrêt de la pompe,
divisée par le poids gagné en tasse sur cette fenêtre par seconde, en
bar·s/g. Elle ne dépend pas de la dose ; avec `--dose-g`, le script la
ramène aussi à la dose du profil, proportionnellement à la dose.

## Réglages en cours

Profil actif « single espresso » : **ViCafé neuf** à partir de l'infusion qui suit le 25 novembre à 9 h 07 (Cozy Chocolate du 15 au 25 novembre,
ViCafé du 29 octobre au 11 novembre), panier LM1 41 mm, **porte-filtre
sans fond**. Dernière configuration sauvegardée : `configs/261031-154935.json`
(schéma 13) ; les changements suivants sont lus dans les captures. Le profil
« turbo shot » et ses essais sont dans [turboshot.md](turboshot.md).
L'historique des réglages avant le 4 novembre est dans
`git show 7c17133:docs/journal-infusions.md`.

| Réglage | Valeur | Depuis |
| --- | --- | --- |
| Firmware | écran et carte sensors **0.5.8** | 17 novembre, 14 h 30 (0.5.7 à 8 h 08 ; écran 0.5.4 et sensors 0.5.3 le 14 novembre, écran 0.4.28 au 11 novembre) |
| Pompe | **à engrenage MPB003**, validée au goût le 17 novembre, fuite interne ≈ 3,2 ml/s à 9 bar, plateau de 9 bar vers 66 à 71 % pour ≈ 1 ml/s ; Digmesa à 2 490 imp/L. Voir [pompe-engrenage.md](pompe-engrenage.md) | 14 novembre (vibratoire OLAB avant) |
| Dose | **7,5 g**, pesée à chaque infusion | 30 octobre ; pesée depuis le 2 novembre |
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 28** à partir de l'infusion qui suit le 24/11 à 14 h 18 (30 et 32 avant) ; Cozy Chocolate. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | 8 s à 90 % | 4 octobre |
| Consigne | **92 °C** | 17 novembre (90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | pompe à **100 %**, fin à 0,8 bar (10 s au plus) | 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | pompe à 50 %, fin à 4 s ou au premier poids en tasse | 5 octobre, 7 h 59 |
| Infusion | pompe jusqu'à 100 %, cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **1,0 g** avant la cible | cible depuis le 1er novembre, 13 h 31 ; anticipation depuis le 4 novembre après 9 h 44 (1,5 g du 31 octobre) |
| Purge | pompe à **80 %**, 10 s au plus | 24 octobre, 10 h 22 |
| Machine | fermée (panneaux posés), filtre ECM Aqua Aroma Crema dans le réservoir ; état final. Remplissage à 70 % : 2,9 à 3,3 ml/s avec la vibratoire, 3,6 ml/s avec la MPB003 | 10 octobre |

Depuis l'écran 0.4.22, la capture (schéma v3) enregistre les versions du
firmware et le profil utilisé.

## Méthode

### Commandes

```sh
uv run firmware/analysis/describe_hf_capture.py captures/<capture>.json
uv run firmware/analysis/analyze_hf_capture.py captures/<capture>.json
uv run firmware/analysis/simulate_boiler.py --capture captures/<capture>.json
```

Le rapport HTML contient, sous le graphe, une table texte par phase (durée,
volume, débit, pression, poids, NTC, commande et énergie SSR) et les
repères hydrauliques comptés depuis le début du remplissage. Ce sont les
sources des chiffres de chaque entrée. `shot_summary()` du même script
donne la durée et les débits depuis 8 bar.

### Grandeurs relevées

Toujours avec ces définitions, pour que les entrées restent comparables :

| Grandeur | Définition |
| --- | --- |
| Remplissage | durée, volume et pression de sortie de la table par phase |
| Pression de fin réelle | premier paquet au-dessus du seuil (repère « pression ≥ … ») et passage en pré-infusion ; noter l'écart |
| Pré-infusion | durée, volume, et ce qui l'a terminée : première goutte (firmware, +0,1 g) ou échéance |
| Première goutte | repère du rapport (poids ≥ 0,3 g), en temps et en volume depuis le remplissage ; le firmware déclenche plus tôt (+0,1 g) |
| Marge de remplissage | volume à la première goutte − volume à la fin du remplissage |
| Montée | temps de la fin de pré-infusion à 8 bar |
| Infusion | durée **depuis 8 bar** et débits moyens (tasse en g/s, amont en ml/s) depuis 8 bar ; la durée de la phase « infusion » (fin de pré-infusion → arrêt) est notée à part, c'est celle des tableaux de `chauffe-infusion.md` |
| Rendement | poids en tasse à l'arrêt de la pompe et poids final (gouttes comprises) |
| Thermique | NTC pondérée par la tasse (`analyze_hf_capture.py`, critère de la consigne) ; minimum pendant l'écoulement ; minimum total et son instant ; NTC à l'arrêt et en fin de capture (20 s après jusqu'à 0.4.19, 10 s depuis 0.4.20) ; maximum du rebond relevé à l'écran |
| Routine guidée | durée du porte-filtre sur le groupe (retour à la consigne + porte-filtre en place après la consigne, depuis la fin du rinçage du porte-filtre) et préparation, rapprochées de l'écart du modèle avec l'énergie SSR ; voir [wizard.md](wizard.md#piste--temps-minimal-sur-le-groupe) |
| Énergie | commande et SSR par phase ; l'écart entre les deux dit ce que le simulateur surestime |

### Simulation

`simulate_boiler.py` ne modélise que la NTC, sur l'hydraulique réelle de la
capture. Il ne simule ni le remplissage ni la pré-infusion : un effet de
réglage hydraulique s'estime sur la courbe pression–volume de la capture et
se présente comme une estimation.

Le modèle se trompe de 1 à 2 °C en valeur absolue (moyenne en tasse,
minimum, récupération). Ne lire que les **écarts entre variantes** rejouées
sur la même capture, et rejouer aussi avec l'énergie SSR (`heater_on`), pas
seulement la commande. Tout résultat « confirmé » doit l'être par une
mesure ; un résultat du modèle s'écrit « en simulation ».

### Rédaction d'une entrée

1. **Contexte** : capture, réglages changés depuis l'entrée précédente,
   observations de David (visuel, goût), telles quelles.
2. **Hydraulique** puis **thermique** : chiffres mesurés, comparés aux
   entrées précédentes avec les mêmes définitions.
3. **Attendus vérifiés** : reprendre un par un les attendus de l'entrée
   précédente, avec la mesure en regard. Un attendu non atteint se dit.
4. **Lecture** : causes probables, chacune marquée mesurée, estimée ou
   simulée. Une hypothèse non testée s'écrit comme telle.
5. **Décision et attendus suivants** : réglages retenus et valeurs
   attendues à la prochaine infusion, chiffrées.

Règles :

- deux réglages changés à la fois : dire quelle mesure sépare leurs effets,
  ou que rien ne les sépare ;
- ne pas reprendre un chiffre d'une autre doc sans vérifier sa définition ;
- une erreur découverte dans une entrée passée se corrige en place, avec
  une ligne « Correction du <date> » ;
- ne modifier ni le firmware ni les réglages : les décisions viennent de
  David ;
- une entrée de plus de 7 jours sort des entrées : on la résume dans
  le [chemin de recherche](#chemin-de-recherche), et on donne le commit
  qui garde son détail ;
- reporter la moyenne en tasse et la capture dans les tableaux « Écart au
  critère » et « Captures de référence » de
  [chauffe-infusion.md](chauffe-infusion.md) ; changer
  [firmware.md](firmware.md) seulement si un défaut ou une règle de fin de
  phase change.

## Synthèse

Valeurs du rapport (définitions ci-dessus). « NTC tasse » est dans le
domaine de l'offset de −10,5 °C jusqu'au 9 octobre, de −14 °C ensuite :
retirer 3,5 °C aux premières pour les comparer. Les infusions avant le
5 octobre finissaient le remplissage sur +0,1 bar au-dessus du plancher
(schéma 8) et pré-infusaient à 60 % (35 % le 4 octobre à 13 h 24).

| Infusion | Remplissage | Pré-infusion | 1re goutte | Montée à 8 bar | Depuis 8 bar | Tasse | NTC tasse |
| --- | --- | --- | ---: | ---: | --- | ---: | ---: |
| 30/09 14 h 25 | 4,05 s, 13,6 ml, 0,42 bar | 3,30 s, 11,0 ml, goutte | 24,6 ml | 5,3 s | 9,3 s, 1,47 g/s, 1,90 ml/s | 22,3 g | 89,60 °C |
| 01/10 8 h 29 | 4,40 s, 14,8 ml, 0,42 bar | 1,30 s, 4,1 ml, goutte | 18,8 ml | 6,4 s | 7,3 s, 1,59 g/s, 2,06 ml/s | 22,5 g | 88,42 °C |
| 04/10 10 h 01 | 3,00 s, 10,1 ml, 0,33 bar | 4,00 s, 12,5 ml, échéance | 38,0 ml | 4,6 s | 29,8 s, 0,71 g/s, 0,91 ml/s | 22,2 g | 92,50 °C |
| 04/10 13 h 24 | 4,50 s, 15,4 ml, 0,39 bar | 4,00 s, 2,0 ml, échéance | 35,1 ml | 6,4 s | 17,8 s, 1,10 g/s, 1,40 ml/s | 22,2 g | 87,58 °C |
| 05/10 7 h 26 | 7,00 s, 24,1 ml, 1,19 bar | 1,20 s, 1,2 ml, goutte | 25,8 ml | 4,5 s | 13,3 s, 1,28 g/s, 1,85 ml/s | 22,4 g | 88,64 °C |
| 06/10 7 h 19 | 6,10 s, 21,2 ml, 0,90 bar | 2,10 s, 4,1 ml, goutte | 25,5 ml | 4,8 s | 11,8 s, 1,35 g/s, 1,89 ml/s | 22,6 g | 88,47 °C |
| 08/10 8 h 43 | 6,30 s, 20,0 ml, 0,88 bar | 3,40 s, 6,1 ml, goutte | 26,7 ml | 4,5 s | 16,0 s, 1,07 g/s, 1,16 ml/s | 22,2 g | 87,69 °C |
| 08/10 13 h 44 | 5,80 s, 20,3 ml, 0,83 bar | 3,40 s, 6,7 ml, goutte | 27,0 ml | 4,0 s | 15,0 s, 1,15 g/s, 1,39 ml/s | 22,2 g | 88,80 °C |
| 09/10 7 h 01 | 6,00 s, 20,6 ml, 0,89 bar | 3,10 s, 6,7 ml, goutte | 29,3 ml | 4,4 s | 13,7 s, 1,27 g/s, 1,93 ml/s | 22,2 g | 89,26 °C |
| **10/10 11 h 01**, offset −14 °C | 8,30 s, 24,9 ml, 0,83 bar | 0,84 s, 1,4 ml, goutte | 27,2 ml | 5,4 s | 9,1 s, 1,52 g/s, 1,98 ml/s | 22,8 g | 87,11 °C |
| 10/10 13 h 22 | 8,28 s, 24,9 ml, 0,87 bar | 3,65 s, 7,5 ml, goutte | 32,8 ml | 4,0 s | 13,7 s, 1,27 g/s, 1,69 ml/s | 22,4 g | 88,53 °C |
| 11/10 9 h 47 | 6,67 s, 23,5 ml, 0,90 bar | 3,56 s, 6,7 ml, goutte | 30,1 ml | 3,7 s | 13,3 s, 1,32 g/s, 2,23 ml/s | 22,5 g | 87,38 °C |
| **11/10 13 h 40**, cible 23 g | 6,07 s, 21,2 ml, 0,85 bar | 2,34 s, 4,6 ml, goutte | 25,8 ml | 4,6 s | 11,9 s, 1,39 g/s, 1,98 ml/s | 23,7 g | 87,29 °C |
| **12/10 9 h 12**, mouture affinée | 5,35 s, 18,6 ml, 0,89 bar | 4,03 s, 8,7 ml, échéance | 30,1 ml | 3,3 s | 18,7 s, 1,04 g/s, 1,85 ml/s | 23,3 g | 88,75 °C |
| 12/10 13 h 34 | 5,43 s, 18,6 ml, 0,86 bar | 2,47 s, 6,4 ml, goutte | 25,5 ml | 4,3 s | 14,4 s, 1,26 g/s, 1,99 ml/s | 23,3 g | 87,96 °C |
| **13/10 8 h 18**, consigne 92 °C | 5,12 s, 17,7 ml, 0,96 bar | 4,00 s, 8,1 ml, échéance | 28,7 ml | 3,2 s | 18,5 s, 1,09 g/s, 2,03 ml/s | 23,6 g | 89,71 °C |
| **13/10 13 h 29**, cible 22 g | 6,35 s, 21,7 ml, 0,98 bar | 3,28 s, 7,8 ml, goutte | 30,1 ml | 3,2 s | 15,6 s, 1,18 g/s, 2,06 ml/s | 22,4 g | 91,96 °C |
| **14/10 9 h 42**, mode guidé | 7,08 s, 24,3 ml, 0,92 bar | 1,76 s, 4,9 ml, goutte | 31,0 ml | 3,9 s | 16,1 s, 1,10 g/s, 2,04 ml/s | 22,5 g | 90,89 °C |
| 14/10 14 h 48 | 6,88 s, 24,1 ml, 0,87 bar | 2,84 s, 7,2 ml, goutte | 32,2 ml | 3,9 s | 16,0 s, 1,10 g/s, 2,13 ml/s | 22,7 g | 91,65 °C |
| 15/10 9 h 08 | 7,34 s, **26,1 ml**, 0,89 bar | 4,18 s, 9,3 ml, goutte ou échéance | 36,5 ml | 2,9 s | 16,2 s, 1,16 g/s, 2,26 ml/s | 22,8 g | 90,63 °C |
| **15/10 14 h 46**, guide à un rinçage | 6,92 s, 24,1 ml, 0,81 bar | 3,01 s, 6,4 ml, goutte | 32,2 ml | 3,8 s | 14,8 s, 1,21 g/s, 2,25 ml/s | 22,9 g | 90,76 °C |
| **16/10 9 h 34**, écran 0.4.13, dette effacée | 6,61 s, 22,9 ml, 0,96 bar | 1,99 s, 5,2 ml, goutte | 28,1 ml | 3,7 s | 14,7 s, 1,21 g/s, 2,17 ml/s | 22,5 g | **93,16 °C** |
| 16/10 14 h 10 | 6,63 s, 23,2 ml, 0,92 bar | 1,71 s, 4,1 ml, goutte | 29,0 ml | 4,3 s | 13,2 s, 1,31 g/s, 2,14 ml/s | 22,7 g | 90,77 °C |
| **17/10 10 h 36**, écran 0.4.14 | 7,24 s, 24,9 ml, 0,85 bar | 3,10 s, 6,7 ml, goutte | 33,0 ml | 3,7 s | 13,4 s, 1,32 g/s, 2,40 ml/s | 22,9 g | 92,42 °C |
| 17/10 13 h 57 | 8,24 s, **28,4 ml**, 0,94 bar | 3,07 s, 7,0 ml, goutte | 36,2 ml | 3,6 s | 13,8 s, 1,29 g/s, 2,41 ml/s | 22,7 g | 90,50 °C |
| **18/10 12 h 40**, porte-filtre à bec | 7,30 s, 25,2 ml, 0,87 bar | 3,79 s, 8,1 ml, goutte | 33,3 ml | 3,9 s | **8,4 s, 1,71 g/s**, 2,53 ml/s | 23,6 g | 90,44 °C |
| **20/10 14 h 29**, mouture affinée, sans fond, écran 0.4.15 | 6,24 s, 21,4 ml, 0,86 bar | 3,75 s, 8,1 ml, goutte | 30,1 ml | 3,6 s | **18,8 s, 0,98 g/s**, 2,01 ml/s | 22,3 g | 92,57 °C |
| **23/10 14 h 38**, nouveau café, carte sensors, débit faible inexpliqué | **10,01 s**, 23,8 ml, **0,62 bar** | 4,18 s, 3,8 ml, échéance | 40,6 ml | 4,9 s | **29,7 s, 0,70 g/s**, 0,72 ml/s | 22,3 g | **89,15 °C** |
| 23/10 14 h 57, mouture ouverte, hors guide | 6,90 s, 22,0 ml, 0,85 bar | 4,02 s, 4,3 ml, échéance | 36,2 ml | 3,8 s | **26,4 s, 0,82 g/s**, 0,91 ml/s | 22,4 g | 92,42 °C |
| 23/10 15 h 08, mouture ouverte, guide | 7,03 s, 24,3 ml, 0,91 bar | 3,99 s, 5,5 ml, échéance | 37,1 ml | 3,5 s | 15,9 s, 1,26 g/s, 1,58 ml/s | 22,7 g | 92,86 °C |
| **24/10 10 h 22**, consigne 91 °C, remplissage à 70 % | **8,98 s, 28,1 ml**, 0,86 bar | 3,90 s, 5,8 ml, échéance | 35,1 ml | 3,5 s | 13,9 s, 1,32 g/s, 1,63 ml/s | 23,1 g | 92,15 °C |
| 24/10 13 h 23 | 6,46 s, 20,0 ml, 0,89 bar | 4,08 s, 5,8 ml, échéance | 27,5 ml | 3,4 s | 14,1 s, 1,36 g/s, 1,55 ml/s | 23,0 g | 91,82 °C |
| **25/10 9 h 11**, écran 0.4.23, tassage plus ferme | 6,84 s, 21,4 ml, 0,85 bar | 3,50 s, 5,2 ml, goutte | 26,7 ml | 3,6 s | **16,8 s, 1,09 g/s**, 1,29 ml/s | 22,5 g | 91,17 °C |
| **26/10 9 h 34**, **turbo shot** (11 g, panier 58 mm 15 g, cible 45 g, 6 bar), écran 0.4.24 | **10,05 s**, 28,7 ml, 0,77 bar | 1,92 s, 2,6 ml, goutte | 32,2 ml | jamais (2,17 bar max) | **10,9 s depuis la goutte, 5,05 g/s**, 3,44 ml/s | 48,5 g | **89,37 °C** |
| **26/10 13 h 32**, turbo shot, cible 40 g, **consigne 88 °C** | 7,90 s, 25,2 ml, 0,89 bar | 0,79 s, 1,2 ml, goutte | 26,4 ml | jamais (1,98 bar max) | **9,6 s depuis la goutte, 4,93 g/s**, 3,51 ml/s | 44,2 g | **88,74 °C** |
| **26/10 15 h 35**, turbo shot, **15 g**, cible 45 g | 6,28 s, 19,7 ml, 0,97 bar | 4,08 s, 5,5 ml, échéance | 28,4 ml | jamais (4,91 bar max) | **9,9 s depuis la goutte, 4,40 g/s**, 3,29 ml/s | 43,9 g | **89,37 °C** |
| **26/10 16 h 32**, turbo shot, 15 g, **mouture grosse**, channelling | 6,28 s, 18,3 ml, 0,87 bar | 2,43 s, 3,2 ml, goutte | 21,4 ml | jamais (2,53 bar max) | **10,6 s depuis la goutte, 4,72 g/s**, 3,53 ml/s | 44,0 g | **88,77 °C** |
| **27/10 7 h 44**, turbo shot, **pompe à 70 %**, **puck screen** | 7,98 s, 24,3 ml, 0,88 bar | 0,50 s, 1,2 ml, goutte | 26,1 ml | jamais (1,92 bar max) | **12,5 s depuis la goutte, 3,78 g/s**, 2,83 ml/s | 43,0 g | **88,20 °C** |
| **27/10 13 h 16**, turbo shot, **pompe et remplissage à 100 %**, **86 °C, précharge 2 s** | 5,10 s, 19,7 ml, 0,94 bar | **sautée** (seuil de poids franchi pendant le remplissage) | 21,4 ml | jamais (2,54 bar max) | **9,6 s depuis la goutte, 4,60 g/s**, 3,61 ml/s | 43,7 g | **82,52 °C** |
| **27/10 13 h 49**, turbo shot, **mouture espresso**, 86 °C, précharge 2 s | 6,10 s, 23,2 ml, 0,95 bar | 4,12 s, 5,8 ml, échéance | 30,4 ml | jamais (5,61 bar max, PI dès 4 bar) | **10,6 s depuis la goutte, 4,03 g/s**, 3,08 ml/s | 42,9 g | **83,16 °C** |
| **28/10 10 h 09**, single espresso, **porte-filtre à bec**, 1re goutte à 8,98 bar | **5,42 s, 17,1 ml**, 0,81 bar | 4,11 s, 5,8 ml, échéance | **33,0 ml** | 3,4 s | 18,3 s, 1,16 g/s, 1,38 ml/s | 23,1 g | 92,04 °C |
| **28/10 13 h 47**, single espresso, bec, **fin du sachet**, 1re goutte à 2,65 bar | **10,01 s, 26,7 ml**, 0,83 bar, **2,69 ml/s** | 4,03 s, 5,2 ml, échéance | 36,5 ml | 3,9 s | **11,3 s, 1,57 g/s**, 1,52 ml/s | 23,8 g | **90,12 °C** |
| **29/10 9 h 19**, single espresso, bec, **dernière dose du Cozy Chocolate**, longue chauffe du porte-filtre | 7,29 s, 22,9 ml, 0,85 bar, 3,14 ml/s | **sautée** (balance de −0,1 à 0,0 g pendant le remplissage) | 34,8 ml | 4,4 s | 14,5 s, 1,40 g/s, 1,28 ml/s | 23,2 g | 90,58 °C |
| **29/10 14 h 07**, single espresso, **ViCafé**, **sans fond**, mouture trop fine, pic à 9,46 bar | 7,23 s, 22,6 ml, 0,85 bar, 3,13 ml/s | 4,10 s, 5,8 ml, échéance | 35,9 ml | 3,3 s | **20,1 s, 1,03 g/s**, 1,24 ml/s | 22,6 g | 90,50 °C |
| **29/10 14 h 21**, ViCafé, sans fond, **mouture ouverte**, **consigne 90 °C** | 6,74 s, 21,2 ml, 0,93 bar, 3,14 ml/s | 4,09 s, 5,2 ml, échéance | 31,6 ml | 3,6 s | 14,4 s, 1,34 g/s, 1,35 ml/s | 23,1 g | **91,30 °C** |
| **30/10 7 h 55**, ViCafé, sans fond, **7,5 g** (profil à 8,0 g, cible 22 g), 1re goutte à 1,16 bar | 7,36 s, 22,9 ml, 0,84 bar, 3,11 ml/s | 2,42 s, 3,8 ml, goutte | 27,8 ml | 4,9 s | **8,2 s, 1,77 g/s**, 1,76 ml/s | 22,9 g | 90,34 °C |
| **30/10 14 h 44**, ViCafé, sans fond, 7,5 g, **un cran plus fin** (cible restée à 22 g), 1re goutte à 2,22 bar | 6,70 s, 20,3 ml, 0,83 bar, 3,03 ml/s | 4,06 s, 5,2 ml, échéance | 29,3 ml | 4,0 s | 12,1 s, 1,47 g/s, 1,42 ml/s | 22,8 g | 89,93 °C |
| **31/10 10 h 16**, mêmes réglages, **circuit à 0,83 bar au départ**, rinçage à 9,04 bar, 1re goutte à 1,05 bar | 5,17 s, 15,7 ml, 0,81 bar, 3,03 ml/s | 2,12 s, 3,2 ml, goutte | 19,1 ml | 5,2 s | **8,5 s, 1,70 g/s**, 1,61 ml/s | 22,8 g | **92,47 °C** |
| **31/10 14 h 06**, mêmes réglages, **anticipation d'arrêt de 1,5 g** (écran 0.4.25), rinçage à 0,26 bar, 1re goutte à 1,26 bar | 6,69 s, 19,7 ml, 0,88 bar, 2,94 ml/s | 3,63 s, 5,2 ml, goutte | 25,2 ml | 4,6 s | **8,4 s, 1,76 g/s**, 1,79 ml/s | 22,5 g | 91,48 °C |
| **31/10 15 h 10**, **un cran plus fin**, 79 s sur le groupe, brûlé/amer, 1re goutte à 1,48 bar | 6,73 s, 20,6 ml, 0,88 bar, 3,06 ml/s | 3,61 s, 4,6 ml, goutte | 26,7 ml | 4,2 s | 10,3 s, 1,58 g/s, 1,66 ml/s | 21,9 g | 90,54 °C |
| **01/11 9 h 07**, mêmes réglages, **matin**, écran 0.4.26, 1re goutte à 1,21 bar, pic à 9,37 bar | 7,93 s, 24,6 ml, 0,90 bar, 3,11 ml/s | 2,34 s, 3,5 ml, goutte | 29,3 ml | 4,3 s | **13,0 s, 1,26 g/s**, 1,53 ml/s | 22,2 g | 90,51 °C |
| **01/11 13 h 31**, mêmes réglages, **cible 20 g**, après-midi, rinçage à 1,12 bar, 1re goutte à 1,67 bar | 9,00 s, 27,8 ml, 0,91 bar, 3,09 ml/s | 3,56 s, 4,9 ml, goutte | 34,2 ml | 3,7 s | **10,6 s, 1,41 g/s**, 1,48 ml/s | 20,0 g | 90,38 °C |
| **02/11 9 h 08**, **dose pesée (7,4 g)**, circuit à 0,64 bar au départ, 1re goutte à 1,14 bar | 5,83 s, 18,0 ml, 0,85 bar, 3,08 ml/s | 2,06 s, 2,9 ml, goutte | 21,7 ml | 4,4 s | 9,8 s, 1,35 g/s, 1,48 ml/s | 19,6 g | 90,48 °C |
| **04/11 9 h 44**, 7,4 g pesés, matin purgé, pic à 9,41 bar, 6,9 bar·s/g | 7,17 s, 22,3 ml, 0,85 bar, 3,11 ml/s | 4,04 s, 5,5 ml, échéance | 31,3 ml | 3,7 s | 12,9 s, 1,30 g/s, 1,49 ml/s | 19,6 g | 91,07 °C |
| **04/11 13 h 48**, **anticipation d'arrêt de 1,0 g**, 7,5 bar·s/g | 8,70 s, 26,4 ml, 0,94 bar, 3,03 ml/s | 4,01 s, 5,2 ml, échéance | 32,5 ml | 3,7 s | 13,0 s, 1,24 g/s, 1,47 ml/s | 20,1 g | 90,82 °C |
| **05/11 8 h 54**, matin sans purge, 7,7 bar·s/g, amer | 7,31 s, 22,3 ml, 0,91 bar, 3,05 ml/s | 1,75 s, 2,6 ml, goutte | 26,1 ml | 4,1 s | 13,5 s, 1,20 g/s, 1,26 ml/s | 20,4 g | 90,81 °C |
| **05/11 9 h 11**, **un cran plus gros**, 5,0 bar·s/g, plus fade | 7,88 s, 24,6 ml, 0,80 bar, 3,13 ml/s | 4,02 s, 5,5 ml, échéance | 32,2 ml | 4,1 s | 8,9 s, 1,76 g/s, 1,80 ml/s | 20,7 g | 90,26 °C |
| 05/11 14 h 31, même cran, 6,8 bar·s/g, 87,9 s après la consigne | 5,71 s, 17,4 ml, 0,90 bar, 3,05 ml/s | 2,86 s, 4,3 ml, goutte | 21,7 ml | 4,3 s | 11,2 s, 1,35 g/s, 1,45 ml/s | 20,4 g | 90,41 °C |
| 06/11 7 h 39, même cran, matin sans purge, 7,6 bar·s/g, amer | **10,02 s**, 29,6 ml, **0,68 bar**, 2,95 ml/s | 4,07 s, 5,5 ml, échéance | **38,3 ml** | 3,4 s | 14,3 s, 1,18 g/s, 1,44 ml/s | 20,0 g | 90,55 °C |
| 06/11 13 h 19, même cran, **4,7 bar·s/g**, rinçage à 8,31 bar | 7,65 s, 22,0 ml, 0,84 bar, 2,88 ml/s | 2,94 s, 3,8 ml, goutte | 26,1 ml | 4,9 s | **6,9 s, 1,87 g/s**, 1,73 ml/s | 20,9 g | 90,19 °C |
| **10/11 13 h 42**, **un pas plus serré**, 6,5 bar·s/g, très satisfaisant | 7,65 s, 22,6 ml, 0,87 bar, 2,95 ml/s | 1,92 s, 2,9 ml, goutte | 27,0 ml | 4,1 s | 11,3 s, 1,34 g/s, 1,43 ml/s | 20,7 g | 90,60 °C |
| 11/11 8 h 25, même cran, **machine froide**, rinçage à 9,12 bar, 6,7 bar·s/g, −4,89 °C pompe en marche | 7,47 s, 22,0 ml, 0,89 bar, 2,95 ml/s | 0,46 s, 0,9 ml, goutte | 23,5 ml | 5,0 s | 9,2 s, 1,39 g/s, 1,48 ml/s | 20,2 g | **88,08 °C** |

## Pistes pour le goût

Recette : grain ViCafé (100 % arabica), 8,0 g en panier, jusqu'au
20 octobre ; depuis le 23 octobre, « Cozy Chocolate » de Coffee Coaching
Club (100 % arabica du Brésil, nature, torréfié le 8 octobre), 8,0 g,
jusqu'au 29 octobre au matin ; depuis le 29 octobre à 14 h 07, retour au
ViCafé (sachet du 28 octobre), 8,0 g, porte-filtre sans fond. Routine de
David avant chaque infusion : purge de 5 à 6 s sans porte-filtre dans la
tasse (rinçage du circuit, tasse chauffée), puis aussitôt une seconde
purge de 5 à 6 s avec le porte-filtre, dans la même tasse ; attente que
la NTC revienne à la consigne, porte-filtre en place avec l'eau restée
dedans ; porte-filtre vidé et séché, galette préparée, tasse vidée et
rincée, infusion. La durée de l'attente à la consigne varie ; depuis le
14 octobre, le mode guidé de l'écran suit cette routine et la capture
enregistre ses durées. Depuis le 15 octobre, la purge sans porte-filtre
se fait au bouton purge, avant d'ouvrir le guide (elle giclait autour de
la tasse et mouillait la balance) ; le guide ne mène plus que le rinçage
du porte-filtre, de 5,0 s. Les pistes
ci-dessous attendent que la chauffe soit stabilisée ; on n'en change
qu'une à la fois. Les repères « avant » viennent du journal de dégustation
tenu avant la modification de la machine (juillet–août 2026, local, hors
Git).

| Piste | Priorité | Lecture |
| --- | --- | --- |
| Température | **première** | Les meilleurs cafés d'avant étaient à « 93 °C » affichés par la machine. Avec l'offset de −14 °C (10 octobre), la consigne désigne l'eau au panier : les infusions jusqu'au 9 octobre, 87,7 à 89,3 °C en tasse à l'ancien offset, avaient environ 84 à 86 °C au panier, 4 à 6 °C sous la consigne. Le goût un peu sous-extrait de ces infusions va dans ce sens. Reprendre à 90 °C avec 0.4.4. Le 13 octobre, 92 °C ne donne que +1,0 °C en NTC tasse (besoin de l'eau calculé pour 90 °C), avec un peu d'amertume. L'après-midi, à 22 g, la NTC tasse arrive au critère (91,96 °C, cause non identifiée) et le goût est impeccable : la température n'était pas la cause de l'amertume |
| Pression | basse | Peu de marge attendue, mais une pression plus basse (≈ 8,5 bar) vaut un essai. Avant, 9 → 8 bar à débit égal avait donné de la rondeur, mais sur un grain avec 30 % de robusta ; sur le ViCafé, tous les bons cafés étaient à 9 bar. Les « 9 bar » d'avant venaient de la machine, ceux d'aujourd'hui du XDB401 (plateau à 8,87 bar). Essai à débit égal : baisser la pression ralentit le débit, ouvrir la mouture en même temps, sinon l'amertume du ralentissement se lit comme un effet de la pression |
| Poids | basse | 22 g (ratio 2,75) est le point retenu pour 8 g. Avant : ratio 2,70 à 2,85 retenu, 24 g (ratio 3,00) amer à galette impeccable. Le filet blondit déjà à 22 g. Seul ajustement possible : jusqu'à ≈ 23 g si la mouture plus grosse laisse le filet encore crémeux à 22 g, une galette rapide s'épuisant plus tard. 23 g essayé du 11 au 13 octobre ; à 92 °C, filet fin et blond à la fin : retour à 22 g, impeccable le 13 octobre à 13 h 29 |

### Repère : recette du torréfacteur pour le mélange ViCafé

Recette donnée par le torréfacteur le 28 octobre, avec un nouveau sachet
du « mélange de la maison ViCafé » : **18 g en panier de 58 mm, 40 g en
tasse, 24 à 26 s depuis le démarrage de la pompe**. Machine La Marzocco
professionnelle, pompe rotative, très probablement à 9 bar ; porte-filtre
à bec. Première goutte à **5 s** sur le chronomètre de l'écran de la
machine, relevée par David ; sous le panier, elle tombe un peu plus tôt.
La tasse n'est pas pesée pendant l'infusion : l'arrêt est probablement
volumétrique, réglé pour viser 40 g, et la mouture se règle sur la durée
affichée à l'arrêt. Les 40 g sont donc un poids visé, pas mesuré ; une
dose volumétrique de 40 ml d'eau admise ne donnerait que 10 à 15 g en
tasse (28 à 36 ml admis avant la goutte avec 8 g dans le LM1). Prochaine
visite : relever la durée affichée à l'arrêt.

| Grandeur | ViCafé, 58 mm | Ramené au panier LM1 41 mm, 8 g | 28/10 10 h 09 (Cozy Chocolate) |
| --- | ---: | ---: | ---: |
| Ratio | 1:2,2 | 17,6 g en tasse | 1:2,9 (23,1 g) |
| Durée depuis la goutte | 19 à 21 s | ≈ 16 s pour 17,6 g | 18,3 s depuis 8 bar (goutte à 8,98 bar) |
| Débit moyen en tasse | **1,9 à 2,1 g/s** | **1,07 à 1,18 g/s** | 1,16 g/s |
| Résistance à 9 bar | ≈ 4,5 bar·s/g | **≈ 8,0 bar·s/g** (7,6 à 8,4) | 7,4 bar·s/g |

- Mise à l'échelle : à mouture égale, le débit suit la surface divisée par
  l'épaisseur de la galette (dose divisée par la surface). Le panier de
  41 mm a la moitié de la surface (1320 mm² contre 2642 mm²) et une
  galette 11 % plus mince (6,1 contre 6,8 mg/mm²) : 0,56 fois le débit
  du panier de 58 mm. Les diamètres sont nominaux ; le fond des paniers
  n'est pas mesuré.
- Le débit est la moyenne de la goutte à l'arrêt, montée comprise ; une
  seconde d'écart sur la goutte le change de 5 %.
- La galette du 28 octobre, avec le Cozy Chocolate, est déjà au débit
  visé par le torréfacteur ; les galettes sans fond du ViCafé, de 6,6 à
  7,2 bar·s/g les 16 et 17 octobre, étaient un peu plus rapides.
- L'écart est dans le ratio : 1:2,2 chez le torréfacteur, 1:2,75 retenu
  ici (voir la piste « Poids »). C'est un arrêt plus tôt au même débit
  équivalent, dans le sens contraire de l'hypothèse du 20 octobre (à débit
  faible, l'arrêt à 22 g ne garde que la partie acide de l'extraction).

## Chemin de recherche

Le journal garde en entrées détaillées les infusions des **7 derniers
jours**. Les plus anciennes sont résumées ici, par étape. Leur détail
(tables, attendus, lectures) reste dans l'historique Git :
`git show 7fdee50:docs/journal-infusions.md` pour les entrées jusqu'au
18 octobre, `git show 02dc5fc:docs/journal-infusions.md` pour celle du
20 octobre, `git show 7c17133:docs/journal-infusions.md` pour celles du
23 octobre au 3 novembre, `git show 8dc00d4:docs/journal-infusions.md`
pour celles du 4 au 6 novembre, `git show 5cf7747:docs/journal-infusions.md`
pour celles du 10 au 11 novembre. Les chiffres de chaque infusion restent dans la
table de synthèse ; ceux des turbo shots, dans [turboshot.md](turboshot.md).

### Du 5 au 6 octobre — fin de remplissage et pré-infusion

Firmware 0.3.40, précharge de 8 s, espresso de 8 g en LM1, cible de 22 g,
consigne de 90 °C (offset de −10,5 °C).

- La fin de remplissage passe à **0,8 bar** et la pré-infusion à
  **50 %** : à 35 %, avec un seuil à 0,7 bar, la pause ne comblait pas
  les ≈ 4,9 ml de marge, et la pré-infusion finissait à l'échéance. À
  50 %, la galette est mouillée jusqu'à la goutte, sans pause sans débit.
- Remplissage gardé à 75 % : plus lent, il dégradait la galette.
- Chauffe : la coupure de fin de chauffe est supprimée (0.3.39) ; le
  remboursement de la précharge tient la commande à 0 % ≈ 10 à 16 s.
  Les tasses froides (−1 à −2 °C sous la consigne) ne viennent pas d'un
  manque d'énergie mais de son moment.

### Du 6 au 9 octobre — mouture pas à pas, sonde XDB401

- La **résistance au plateau** (bar·s/g) devient la mesure de la
  mouture : 8,3 → 7,5 → 7,1 bar·s/g sur trois pas de mouture vers le plus
  gros. Galette trop perméable le 6 octobre (débit élevé, amertume),
  trop fine le 8 au matin, juste le 8 à 13 h 44.
- Pression lue sur le XDB401 analogique depuis le 8 octobre (écran
  0.3.46, [xdb401_swap.md](xdb401_swap.md)), plateau régulé à ≈ 8,9 bar.
- Le modèle thermique se trompe de 1 à 2 °C, surtout sur les infusions
  courtes à long 0 % ; il sous-estime les minima. D'où la règle de ne lire
  que des écarts entre variantes.

### 10 octobre — offset de −14 °C

La sonde SCACE au panier ([sonde-scace.md](sonde-scace.md#infusions-10-octobre-2026))
montre que le panier était ≈ 3,5 °C plus froid que ne le disait la NTC.
Offset porté à
**−14 °C** (écran 0.4.4), consigne bornée à 95 °C, coupure à 100 °C
utilisateur. Les NTC tasse d'avant se comparent en leur retirant 3,5 °C.

### Du 10 au 12 octobre — recette à 90 °C

- Goût bon dès l'offset ; une faible amertume reste. Cible à **23 g** le
  11 octobre : l'amertume baisse, mais la résistance a changé en même
  temps.
- Le **tassage** fait varier la résistance de ± 18 % à mouture égale
  (5,9 à 8,5 bar·s/g). Accepté : goût excellent de 7,0 à 8,5 bar·s/g et
  de 88,0 à 88,8 °C en NTC tasse.
- Repère de David : la meilleure pré-infusion finit quand la goutte
  apparaît sous le panier (12 octobre, galette parfaite).
- La SCACE du 12 octobre montre que le creux de la NTC atteint à peine
  l'eau au-dessus de la galette : un écart de NTC tasse de moins de 1 °C
  ne se transpose pas tel quel au panier.

### 13 octobre — consigne de 92 °C, retour à 22 g

- +2 °C de consigne ne donnent que **+0,96 °C** en NTC tasse : la
  précharge et le remboursement sont fixés en énergie, et l'appoint
  suppose un écart d'eau froide fixe de 70,5 K.
- Un peu d'amertume à 23 g et 92 °C, filet blond en fin. Retour à
  **22 g** : impeccable l'après-midi à 91,96 °C, donc la température
  n'était pas la cause de l'amertume. ≈ 1,6 °C de cette tasse restent
  hors modèle (porte-filtre resté longtemps sur le groupe, hypothèse).

### Du 14 au 15 octobre — mode guidé

- Mode guidé (écran 0.4.10), puis guide à un seul rinçage (0.4.12) ; la
  capture enregistre la routine.
- Piste du **temps minimal sur le groupe** : au-delà de ≈ 2,5 min, l'écart
  au modèle ne bouge plus ; elle perd son appui
  ([wizard.md](wizard.md#piste--temps-minimal-sur-le-groupe)).
- **Trou de chauffe** : le SSR coupé ≈ 2 s au début du remplissage sur
  presque toutes les infusions, ≈ 1 °C de variation en tasse en
  simulation. Corrigé en 0.4.13.
- Goût : le plus équilibré le 15 à 9 h 08 (90,63 °C). Hypothèse non
  testée : le goût suit le volume de pré-infusion (4,9 ml légèrement
  acide, 7 à 8 ml très bon).
- Conclusion de David le 15 : la différence entre deux tasses se fait
  maintenant au moulin et à la préparation ; le montage a atteint son
  objectif.

### Du 16 au 18 octobre — écrans 0.4.13 et 0.4.14

- 0.4.13 : une lecture NTC manquante remettait la loi à zéro et effaçait
  la dette ; ≈ 7 kJ de trop, **97,2 °C** après l'infusion du 16 au matin.
  0.4.14 coupe la chauffe sur une lecture manquante d'au plus 1 s et
  garde la dette.
- Le gain de +1 °C attendu de 0.4.13 ne se voit pas en tasse (une seule
  capture) ; goût impeccable à 90,77 °C. La rétention du moulin (café du
  matin plus amer) devient une variable hors machine.
- Écarts au modèle de −0,5 à +0,7 °C selon la routine, non expliqués ;
  acidité sur les deux routines les plus courtes sur le groupe (hypothèse).
- Porte-filtre à bec le 18 : galette plus rapide (8,4 s depuis 8 bar,
  tassage moins fort sur le support troué), acidité ; le bec rend 2 g
  après l'arrêt.

### 20 octobre — mouture affinée, retour au sans fond

- Mouture plus fine et retour au porte-filtre sans fond le même jour :
  9,0 bar·s/g, 18,8 s depuis 8 bar, dépassement à 9,61 bar au passage de
  8 bar. Rien ne sépare les deux effets ; la mouture suffit à les
  expliquer. Le sans fond retire les 2,0 g de gouttes du bec (0,8 g).
- Remplissage court (21,4 ml) : moins d'eau froide sous la précharge,
  NTC +2,25 °C pendant le remplissage, tasse à 92,57 °C, rebond jusqu'à
  94,1 °C après la capture. Le modèle ne suit pas cette hausse
  (+0,85 °C au-dessus).
- Beaucoup plus acide, pas désagréable. Hypothèse de David, non testée :
  à débit faible, l'arrêt à 22 g ne garde que la première partie de
  l'extraction, acide. Mouture rendue moins fine ensuite.

### Ce qui reste établi au 18 octobre

| Sujet | Acquis |
| --- | --- |
| Hydraulique | remplissage fini à 0,8 bar ; pré-infusion à 50 % finie sur la goutte ou à 4 s ; volume de remplissage variable (17 à 28 ml) sans cause identifiée |
| Mouture | se lit dans la résistance au plateau ; le tassage la fait varier de ± 18 % |
| Chauffe | la consigne ne passe qu'à moitié en NTC tasse ; remboursement de 9 à 12 s à 0 % ; le modèle se trompe de 1 à 2 °C en absolu et sous-estime les minima |
| Goût | la chauffe n'est plus la source principale des écarts ; moulin, préparation et temps d'extraction le sont |

### Du 23 au 25 octobre — Cozy Chocolate, carte sensors

- Première infusion sur la carte `pcb/sensors` le 23 et nouveau café
  (« Cozy Chocolate », arabica nature du Brésil) : 12,5 bar·s/g,
  0,70 g/s, acide. Débitmètre et sonde lus plus bas ce jour-là
  (estimé), sans cause établie ; le défaut ne revient pas.
- Mouture ouverte deux fois : 10,9 puis 6,8 bar·s/g. Sur ce café, la
  goutte attend la pression (5,6 à 9,1 bar), même à résistance égale au
  ViCafé : une galette qui résiste au mouillage (dégazage ou nature, non
  séparés).
- Le 24, consigne de 91 °C, remplissage à 70 % et purge à 80 % ensemble :
  goût bon deux fois, 6,5 à 6,8 bar·s/g. Le remplissage lent ne fait pas
  perdre de résistance ; le volume admis avant 0,5 bar varie de 15,7 à
  23,8 ml sans changement de réglage.
- Le 25, écran 0.4.23 (profils) et tassage plus ferme : 7,8 bar·s/g
  (+20 %), amertume ; la galette dégradée à l'œil ne se lit pas dans la
  capture.

### Du 26 au 27 octobre, puis du 2 au 3 novembre — turbo shots

Résumé et détail dans [turboshot.md](turboshot.md). À retenir pour
l'espresso : dans le panier 58 mm, la mouture espresso ne laisse monter la
pression qu'à 2 bar avec 11 g, 4,9 bar avec 15 g ; la mouture grosse érode
la galette (channelling) ; à hydraulique proche, la mouture espresso
plaisait plus à 89,4 °C en tasse (26 octobre) qu'à 83,2 °C avec 86 °C de
consigne (27 octobre). Le 3 novembre,
retour au single espresso, turbo mis en pause.

### Du 28 au 29 octobre — porte-filtre à bec, fin du Cozy Chocolate

- Avec le bec, rien n'arrive en tasse avant 8 bar et la pré-infusion
  finit à l'échéance : la balance ne voit plus la goutte.
- 7,4, 5,5 puis 6,0 bar·s/g en trois infusions au même réglage ; goût
  « vraiment bien » à « excellent ».
- **La tasse suit le volume de remplissage** (mesuré) : 17,1 ml, NTC
  +2,30 °C au remplissage ; 22,9 ml, +1,06 °C ; 26,7 ml, +0,13 °C ; moins
  d'eau froide entre sous la précharge quand le remplissage est court.
- Le 28 à 13 h 47, rinçage et remplissage plus faibles (pompe ou
  débitmètre, non tranché), revenus à la normale le 29. Le 29, la
  pré-infusion est sautée quand la balance repasse de −0,1 à 0,0 g.

### Du 29 au 31 octobre — ViCafé sans fond, 7,5 g, mouture pas à pas

- Retour au ViCafé sans fond : 8,7 bar·s/g, trop fin ; deux crans plus
  ouverts et 90 °C : 6,3 bar·s/g, « très bien » (≈ 15 % par cran).
- **7,5 g** au lieu de 8,0 g : 4,9 bar·s/g (−22 % pour 6 % de dose),
  léger et un peu acide ; un cran plus fin : 6,0, « très bonne », cible
  restée à 22 g (ratio 3,04).
- Le 31, galettes plus rapides sans rien changer (5,2 puis 5,0 bar·s/g),
  rinçage à 9,04 bar le matin ; douchette nettoyée au porte-filtre
  aveugle, sans effet sur la résistance. Écran 0.4.25 et anticipation
  d'arrêt de 1,5 g. Un cran plus fin : 5,6 bar·s/g, « brûlé/amer » à
  1,58 g/s.

### Du 1er au 3 novembre — cible de 20 g, dose pesée

- Le 1er au matin, 6,9 bar·s/g au même cran que la veille (5,6) : le
  moulin semble demander deux infusions pour se stabiliser (estimé).
  Bon, un peu amer, ratio 2,96.
- **Cible de 20 g** l'après-midi : 6,1 bar·s/g, ratio 2,67, dans la plage
  des cafés notés 2 avant la modification (2,63 à 2,86) ; David est
  satisfait de l'arrêt à 20 g.
- Le 2, dose pesée (7,4 g pour 7,5 g réglés) et moulin calibré : 6,4
  bar·s/g ramené à 7,5 g, bon, petite amertume au centre de la langue.
  Un circuit déjà à 0,64 bar au départ raccourcit le remplissage
  (18,0 ml).

### Ce qui reste établi au 3 novembre

| Sujet | Acquis |
| --- | --- |
| Mouture | ≈ 12 à 23 % de résistance par cran ; le moulin peut demander deux infusions après un changement de cran |
| Dose | 7,5 g en LM1, cible 20 g (ratio ≈ 2,7) ; dose pesée à chaque infusion |
| Porte-filtre | sans fond retenu ; le bec retient le filet de basse pression et rend plus de gouttes |
| Chauffe | la tasse suit le volume de remplissage, de 17 à 27 ml ; à 90 °C de consigne, ≈ 90 à 92,5 °C en tasse |
| Rinçage | au-dessus de 0,7 bar par moments (1,12 et 9,04 bar), sans cause établie |

### Du 4 au 6 novembre — anticipation de 1,0 g, variabilité du moulin

- Le 4 au matin, l'anticipation d'arrêt de 1,5 g laissait ≈ 0,4 g sous
  la cible : **1,0 g** retenu (pas de 0,5 g dans le firmware). Elle laisse
  1,0 g de gouttes vers 1,2 g/s, jusqu'à 1,7 g vers 1,8 g/s. Premier matin
  avec purge du canal du moulin, sans amertume.
- Le 5 au matin, sans purge, 7,7 bar·s/g et amer : **un cran plus gros**
  donne 4,9 (−36 %), « plus fade », puis 6,8 au même cran l'après-midi
  (+39 %), « bon, peut-être un peu trop rapide ». Ce jour-là, le moulin a
  donné 7,2 g pour 7,5 g : dose pesée et complétée. Porte-filtre 87,9 s
  sur le groupe après la consigne : −2,25 °C pompe en marche.
- Le 6, au même cran, 7,6 le matin (remplissage fini sur l'échéance à
  0,68 bar, goutte à 38,3 ml, amer, sans purge) puis 4,7 l'après-midi
  sans rien changer. **À cran fixe, ce moulin donne 4,7 à 7,6 bar·s/g
  (+62 %)**, au-delà de la dispersion de préparation (± 18 %) ; ni l'âge
  de la mouture retenue ni l'humidité ne suivent l'écart. Variabilité
  acceptée (David), moulin single dose envisagé. Rinçage à 8,31 bar
  l'après-midi, sans cause établie.

### Ce qui reste établi au 6 novembre

| Sujet | Acquis |
| --- | --- |
| Mouture | à cran fixe, 4,7 à 7,6 bar·s/g : une infusion seule ne juge plus un cran ; un cran vaut ≈ 12 à 23 %, dans la dispersion |
| Arrêt | anticipation de 1,0 g : 1,0 g de gouttes vers 1,2 g/s, 1,7 g vers 1,8 g/s |
| Chauffe | porte-filtre posé peu après la consigne : baisse pompe en marche sous la plage |
| Amertume | sur les matins sans purge (1/11, 2/11, 5/11, 6/11), absente le matin purgé ; plus suivie depuis le 11/11 |

### Du 10 au 11 novembre — cran resserré, départ à froid

ViCafé, 7,5 g, cible 20 g, anticipation de 1,0 g, consigne de 90 °C,
pompe vibratoire ; écran 0.4.27 puis 0.4.28, qui affiche la résistance au
plateau (6,7 bar·s/g à l'écran comme au script).

- Le 10, **un pas plus serré** que le 6/11, les infusions vers 1,6 g/s
  étant trop rapides au goût : 6,5 bar·s/g, 1,34 g/s depuis 8 bar,
  **« très satisfaisant »**. Rinçage à 0,70 bar.
- Le 11 au matin, même cran, **machine partie froide** (chauffe coupée
  la veille pour une mise à jour, NTC à 11,3 °C à l'ouverture du guide) :
  6,7 bar·s/g, mais **−4,89 °C pompe en marche** et tasse à 88,1 °C. Le
  départ à froid pèse plus que le temps passé après la consigne ;
  hypothèse : groupe et porte-filtre pas encore en équilibre. Goût « tout
  à fait bon » ; David en tire que le meilleur café serait assez froid,
  non séparé du reste par une seule infusion. Rinçage à **9,12 bar**,
  porte-filtre propre : cause toujours non établie.
- Sans purge du moulin et trémie presque vide, l'amertume des matins sans
  purge ne revient pas : **purge et niveau de la trémie ne sont plus
  suivis** (David). L'humidité ne suit toujours pas la résistance. Essai
  de 89 °C envisagé ; estimé, il mettrait la tasse vers 89,3 à 89,5 °C
  sur une machine chaude, 88 °C ou une précharge plus courte
  rapprocheraient des 88,1 °C du 11.


## Entrées

### 15 novembre, 21 h 41 — `261115-214106`

**Contexte.** **Première infusion avec la pompe à engrenage MPB003**,
remontée dans la machine le 14 novembre (voir
[pompe-engrenage.md](pompe-engrenage.md#dans-la-machine-contre-lopv-14-novembre-2026)).
Écran 0.5.4, sensors 0.5.3. **Retour au Cozy Chocolate**, probablement
**deux crans plus serré** que le cran ViCafé du 10/11 selon David ; il y
voit la cause de la galette résistante. Single espresso, porte-filtre
sans fond, profil inchangé : 7,5 g (pesée non précisée), cible 20 g,
anticipation d'arrêt de 1,0 g, consigne de 90 °C. Boîtier de l'écran à
28,9 °C et 45 %. **Café non bu** : David attend avant d'en boire et fera
d'abord une purge de 2 L ; pas de goût noté.

Deux changements à la fois, la pompe et le café avec sa mouture. La
résistance au plateau (pression divisée par le débit en tasse) ne dépend
pas de la pompe : elle appartient à la galette. Le remplissage, la
première goutte et la montée dépendent des deux : rien ne les sépare
dans cette infusion.

**Routine** : guide ouvert à 87,2 °C ; rinçage de 5,1 s, 21,7 ml, 26,9 g,
**pression maximale 0,96 bar**. **Retour à la consigne en 750,7 s**,
minimum 81,6 °C, chauffe allumée 82,3 s pendant l'attente ; porte-filtre
en place 113,9 s après la consigne ; préparation de 99,2 s. Tasse de
114,6 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,08 s | — | 0,17 → 0,26 bar |
| Remplissage | 8,08 s | **10,08 s, échéance** | **36,1 ml (3,59 ml/s)** | 0,26 → **0,48 bar** |
| Pré-infusion | 18,16 s | **3,96 s, échéance** | 8,4 ml | 0,48 → 0,70 bar |
| Infusion | 22,12 s | 24,84 s | 47,4 ml | **9,92 bar max** |

- **Première goutte (0,3 g) à 27,73 s, à 3,95 bar**, **67,1 ml**, 5,6 s
  après le début de l'infusion ; marge de remplissage de 31,0 ml.
- 8 bar à 28,73 s (6,6 s après le début de l'infusion), 1,1 g en tasse.
  **Pic à 9,92 bar** à 29,04 s, 0,3 s après 8 bar : la pompe était à
  100 % (≈ 4 500 tr/min) de 25,0 s jusqu'au seuil, et la pression a
  gagné 5 bar dans la dernière seconde.
- Depuis 8 bar : **18,2 s**, **0,99 g/s** en tasse, 1,17 ml/s en amont.
  **19,2 g à l'arrêt de la pompe**, **20,7 g final**, **1,5 g de
  gouttes**. Pompe en marche 38,9 s. Goutte → arrêt de la pompe :
  19,2 s.
- Plateau (de 8 bar + 2 s à l'arrêt) : **8,97 ± 0,05 bar**, pompe à
  66–71 %, 0,99 g/s, soit **9,05 bar·s/g** à 7,5 g. Pompe à
  2 550 tr/min, 4,25 ml/s refoulés, 1,08 ml/s au Digmesa : **fuite
  interne de 3,17 ml/s**.
- Après l'arrêt, la pression reste à **6,6 bar** et remonte à 6,8 bar en
  4 s, chauffe rallumée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 15/11 21 h 41 | 6,4 s | 11,0 s | 16,4 s | 24,0 s |
  | 11/11 8 h 25 | 1,5 s | 4,4 s | 7,8 s | 13,6 s |
  | 10/11 13 h 42 | 2,1 s | 4,8 s | 8,7 s | 14,7 s |

**Thermique.** NTC de 90,16 °C au départ, **+2,56 °C** pendant le
remplissage (36,1 ml), **+1,42 °C** pendant la pré-infusion ; 94,70 °C au
début de l'infusion, **maximum de 96,73 °C** à 27,5 s, chauffe à 0 %
depuis 21,0 s ; 89,48 °C à l'arrêt. Baisse pompe en marche **−0,62 °C**.
**Tasse : 91,72 °C, +1,72 °C** ; 93,35 °C pondérée par le volume.

**Attendus vérifiés** (entrée du 11/11, prévue pour la vibratoire et le
ViCafé, machine chaude).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Dose | pesée ; ratio = final / dose pesée | pesée non précisée ; ratio **2,76** à la dose du profil |
| Hydraulique | 4,7 à 7,6 bar·s/g (≈ 7 à 14 s depuis 8 bar, ≈ 1,2 à 1,9 g/s) ; plateau sous 9,2 bar | **9,05 bar·s/g, 18,2 s, 0,99 g/s : au-dessus** ; plateau 8,97 bar atteint, **pic à 9,92 bar** |
| Rinçage | 0,1 à 0,7 bar | **0,96 bar, au-dessus** |
| Remplissage | 2,9 à 3,3 ml/s à 70 % ; 17 à 30 ml ; noter la fin | **3,59 ml/s, au-dessus ; 36,1 ml, au-dessus** ; fin sur l'échéance |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,0 g final | 19,2 g ; 20,7 g : atteint |
| Chauffe | NTC +0,1 à +2,3 °C au remplissage ; −1,7 à +1,9 °C pompe en marche | **+2,56 °C, au-dessus** ; −0,62 °C : atteint |
| Tasse | 89,0 à 92,5 °C ; goût noté au regard de la température | 91,72 °C : atteint ; goût non noté |

**Lecture.**

- *Résistance, mesuré.* 9,05 bar·s/g, au-dessus de la plage du moulin à
  cran fixe (4,7 à 7,6) et la plus haute depuis le ViCafé trop fin du
  29/10 (8,7). Elle ne doit rien à la pompe : c'est la galette, comme le
  dit David (Cozy Chocolate, deux crans plus serré). Le Cozy Chocolate
  donnait 5,5 à 7,4 bar·s/g fin octobre, au porte-filtre à bec et à
  un autre cran.
- *Pompe au plateau, mesuré.* 66 à 71 % tiennent 9 bar pour 1,08 ml/s,
  avec une fuite de 3,17 ml/s : les mesures du 14/11 contre l'OPV
  (70 % → 1,19 ml/s à 9,68 bar, fuite de 3,18 ml/s) se retrouvent sur
  une galette. Le plateau est aussi lisse qu'avec la vibratoire
  (± 0,05 bar, ± 0,07 le 11/11).
- *Pic, mesuré.* 9,92 bar, contre 9,26 à 9,46 bar au plus avec la
  vibratoire, et souvent pas de pic. La pompe reste à 100 % (7,5 ml/s
  refoulés) jusqu'à 8 bar, et la commande ne retombe à 54 % qu'au-dessus
  de la cible. Hypothèse : la régulation de la montée, réglée sur la
  vibratoire, coupe trop tard pour cette pompe sur une galette serrée,
  qui fait monter la pression vite une fois mouillée. À revoir sur une
  galette moins résistante.
- *Remplissage, mesuré.* Fini sur l'échéance de 10 s à 0,48 bar, avec
  36,1 ml à 3,59 ml/s. Ce volume est réel : à 70 %, la pompe tourne à
  3 150 tr/min (5,25 ml/s refoulés) et le Digmesa compte ≈ 4,0 ml/s,
  76 % du refoulé, comme les 75 % des purges sans porte-filtre du 14/11.
  44,5 ml entrent avant 0,7 bar, contre 17 à 30 ml avant 0,8 bar avec la
  vibratoire.
- *Remplissage, ce qui ne se sépare pas.* Le 6/11 à 7 h 39, la galette la
  plus résistante de la vibratoire (7,6 bar·s/g) finissait déjà sur
  l'échéance, à 0,68 bar, avec la goutte la plus tardive (38,3 ml) : une
  galette serrée mouille lentement. La pompe peut aussi y être pour
  quelque chose. Les rinçages en donnent un indice : 1,84 à 2,16 g en
  tasse par ml au Digmesa avec la vibratoire (10/11, 11/11, 6/11 à
  13 h 19), 1,24 g/ml ce soir. Hypothèse : le Digmesa sous-comptait la
  vibratoire à basse pression, sous sa pulsation, et les volumes de
  remplissage et de goutte des entrées précédentes ne se comparent pas à
  celui de ce soir. Non établi.
- *Première goutte, mesuré.* À 3,95 bar, contre 0,95 à 2,30 bar avec la
  vibratoire : elle arrive pendant la montée, pas pendant la
  pré-infusion, et la pré-infusion finit sur l'échéance.
- *Chauffe, mesuré.* +3,98 °C entre le remplissage et la pré-infusion, et
  la NTC monte encore jusqu'à 96,73 °C, 6,7 °C au-dessus de la consigne,
  chauffe coupée. Le remplissage chauffe à 90 % sur toute sa durée, et ce
  soir il a duré 10 s. Le 6/11 à 7 h 39, un remplissage de 10 s ne donnait
  pourtant que +0,04 °C : la durée seule ne l'explique pas. Cause non
  établie. La tasse reste dans sa plage (91,72 °C), avec une baisse pompe
  en marche faible (−0,62 °C).
- *Machine ouverte, remarque de David.* La machine est ouverte depuis le
  changement de pompe. Elle devrait perdre plus d'énergie, mais elle peut
  aussi en transmettre davantage à la sonde ou au groupe : son effet sur la
  NTC n'est pas connu.
- *Retour à la consigne, mesuré.* 750,7 s après le rinçage, chauffe
  allumée 82,3 s seulement, depuis un minimum de 81,6 °C. Le 11/11, la
  machine partie froide (11,3 °C) revenait en 270,2 s. Cause non
  établie : la capture ne garde que la durée de chauffe de l'attente.
- *Pression retenue, mesuré.* Après l'arrêt, le clapet garde 6,6 bar dans
  la chaudière, comme au banc le 14/11, et la chauffe la fait remonter
  (6,8 bar en 4 s). Le départ de ce soir était à 0,17 bar : elle était
  retombée depuis la purge précédente.
- *Rinçage, mesuré.* 0,96 bar, au-dessus de la plage, sans lien établi avec
  la pompe : la vibratoire donnait déjà 0,14 à 9,12 bar.
- *Concentration, mesuré.* Premier relevé au réfractomètre DiFluid R2 :
  **TDS de 7,75 %** (indice 1,34676, à 25,1 °C). Rendement d'extraction =
  TDS × poids final / dose : 7,75 % × 20,7 g / 7,5 g = **21,4 %**, avec les
  masses de la capture. Second relevé plus tard, par `coffeetool tds
  --capture` : 7,63 % (indice 1,34653, à 24,4 °C), soit 21,1 %.

**Décision** (David). **Mouture desserrée de deux crans** pour l'infusion
de demain ; **purge de 2 L** avant de boire le café de la nouvelle pompe.
Profil inchangé : 7,5 g, cible 20 g, anticipation de 1,0 g, 90 °C.
**Temps de réaction de la montée en pression à reprendre** pour la MPB003,
qui monte plus vite que la vibratoire : 6,7 bar/s de 6 à 8,5 bar ce soir,
contre 3,1 bar/s le 11/11 et 5,5 bar/s le 6/11 à 7 h 39, la galette la
plus serrée de la vibratoire (pic à 9,47 bar). **Loi de chauffe pas
reprise pour l'instant** : on y revient si la montée de la NTC au
remplissage se répète sur plusieurs infusions.

*Estimé.* Avec 12 à 23 % par cran (ViCafé), deux crans plus gros
ramènent 9,05 vers **6,0 à 7,2 bar·s/g**, soit ≈ 1,25 à 1,5 g/s à 9 bar ;
la dispersion du moulin à cran fixe (+62 %) peut porter la mesure de
4,7 à 7,6. Au plateau, la pompe tiendrait alors 9 bar vers 70 à 75 %
(14/11 : 70 % → 1,19 ml/s, 80 % → 2,18 ml/s). Le remplissage sépare la
pompe et la galette : s'il finit sur la pression avant 10 s, la galette
expliquait l'échéance de ce soir ; s'il finit encore sur l'échéance
vers 36 ml, c'est la pompe.

| Point | Attendu (prochaine infusion, deux crans plus gros, machine chaude) |
| --- | --- |
| Dose | pesée ; ratio = final / dose pesée |
| Hydraulique | 4,7 à 7,6 bar·s/g (≈ 1,2 à 1,9 g/s) ; plateau vers 9,0 bar, pompe à 70 à 75 % ; pic au-dessus de 9,2 bar possible |
| Remplissage | ≈ 3,6 ml/s ; noter la fin (pression ou échéance) et le volume |
| Première goutte | sous 3,95 bar ; noter si elle finit la pré-infusion |
| Rinçage | 0,1 à 0,7 bar |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,0 g final |
| Chauffe | NTC +0,1 à +2,6 °C au remplissage ; −1,7 à +1,9 °C pompe en marche ; retour à la consigne à noter s'il dépasse 300 s |
| Tasse | 89,0 à 92,5 °C ; goût noté, après la purge de 2 L |
| Extraction | TDS au DiFluid R2, avec la dose pesée et le poids final de la capture |

### 16 novembre, 11 h 29 — `261116-112941`

**Contexte.** Deuxième infusion avec la MPB003, **première en 0.5.5** (écran
et sensors) : le PI de pression tourne à chaque mesure (≈ 100 ms au lieu de
200 ms) et reçoit un terme dérivé, Kd = 7,5 %/(bar/s). Cozy Chocolate,
**mouture desserrée de deux crans** et purge de 2 L faite, comme décidé le
15/11. Single espresso, porte-filtre sans fond, profil inchangé : 7,5 g
(pesée non précisée), cible 20 g, anticipation de 1,0 g, consigne de
90 °C. Boîtier de l'écran à 30,4 °C et 38,9 %.

**Observé par David.** Le café apparaît sur la couronne du panier à la fin
de la pré-infusion, mais ne couvre le fond qu'une fois l'infusion lancée :
« comme si le remplissage ne fournissait pas assez de volume ». Au plateau,
l'aiguille du manomètre fait des allers-retours et la pompe tourne par
à-coups, « comme une visseuse ».

**Routine** : guide ouvert à 88,2 °C ; rinçage de 5,0 s, 27,7 ml, 28,6 g,
pression maximale 0,51 bar. **Retour à la consigne en 897,0 s**, minimum
82,0 °C, chauffe allumée 94,5 s pendant l'attente ; porte-filtre en place
524,0 s après la consigne ; préparation de 155,9 s. Tasse de 125,2 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,15 → 0,25 bar |
| Remplissage | 8,02 s | **10,00 s, échéance** | **36,1 ml (3,61 ml/s)** | 0,25 → **0,46 bar** |
| Pré-infusion | 18,02 s | 4,04 s, échéance | 8,4 ml (2,09 ml/s) | 0,46 → 0,66 bar |
| Infusion | 22,06 s | 19,41 s | 52,6 ml | 9,68 bar max |

- **Première goutte (0,3 g) à 26,80 s, à 2,78 bar**, 63,5 ml, 4,7 s après
  le début de l'infusion.
- 8 bar à 29,69 s (7,6 s après le début de l'infusion), 4,2 g en tasse.
  Depuis 8 bar : 11,8 s, **1,27 g/s** en tasse, 2,01 ml/s en amont.
  **19,1 g à l'arrêt de la pompe**, **21,2 g final**, 2,1 g de gouttes.
  Pompe en marche 33,4 s.
- Plateau (31,7 à 41,3 s) : **8,65 ± 0,64 bar**, pompe à **10–100 %**,
  1,29 g/s, soit **6,72 bar·s/g** à 7,5 g. Pompe à 2 807 tr/min en
  moyenne, 4,68 ml/s refoulés, 2,06 ml/s au Digmesa : fuite interne de
  2,62 ml/s.
- **Oscillation** : la pression va de 7,34 à 9,68 bar avec une période de
  **0,78 s** (13 passages vers le haut de 31,9 à 41,3 s) ; le moteur passe
  de ≈ 830 à ≈ 4 500 tr/min à chaque cycle. La veille, en 0.5.4, le même
  plateau tenait 8,86 à 9,11 bar avec une commande de 66 à 71 %.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 16/11 11 h 29 | 5,1 s | 8,3 s | 12,7 s | 18,4 s |
  | 15/11 21 h 41 | 6,4 s | 11,0 s | 16,4 s | 24,0 s |
  | 11/11 8 h 25 | 1,5 s | 4,4 s | 7,8 s | 13,6 s |

**Thermique.** NTC de 90,00 °C au départ, **+3,23 °C** pendant le
remplissage, +1,12 °C pendant la pré-infusion ; 95,04 °C au début de
l'infusion, maximum de 96,04 °C pompe en marche ; 89,75 °C à l'arrêt.
Baisse pompe en marche −0,17 °C. **Tasse : 92,87 °C, +2,87 °C** ;
93,51 °C pondérée par le volume.

**Attendus vérifiés** (entrée du 15/11, deux crans plus gros, machine
chaude).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Dose | pesée ; ratio = final / dose pesée | pesée non précisée ; ratio **2,83** à la dose du profil |
| Hydraulique | 4,7 à 7,6 bar·s/g ; plateau vers 9,0 bar, pompe à 70 à 75 % ; pic au-dessus de 9,2 bar possible | 6,72 bar·s/g : atteint ; **plateau 8,65 ± 0,64 bar, pompe à 10–100 % : oscillation** ; pic 9,68 bar |
| Remplissage | ≈ 3,6 ml/s ; noter la fin et le volume | 3,61 ml/s : atteint ; **fin sur l'échéance, 36,1 ml** |
| Première goutte | sous 3,95 bar ; noter si elle finit la pré-infusion | 2,78 bar : atteint ; pendant l'infusion, pas la pré-infusion |
| Rinçage | 0,1 à 0,7 bar | 0,51 bar : atteint |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,0 g final | 19,1 g : atteint ; **21,2 g, au-dessus** |
| Chauffe | NTC +0,1 à +2,6 °C au remplissage ; −1,7 à +1,9 °C pompe en marche ; retour à la consigne à noter s'il dépasse 300 s | **+3,23 °C, au-dessus** ; −0,17 °C : atteint ; **retour en 897,0 s** |
| Tasse | 89,0 à 92,5 °C ; goût noté, après la purge de 2 L | **92,87 °C, au-dessus de 0,4 °C** ; goût noté |
| Extraction | TDS au DiFluid R2 | **7,63 %, 21,5 %** |

**Lecture.**

- *Galette, mesuré.* Deux crans plus gros ramènent la résistance de 9,05 à
  6,72 bar·s/g, dans la fourchette estimée le 15/11 (6,0 à 7,2).
- *Remplissage : c'est la pompe, mesuré.* Avec une galette dans la plage,
  le remplissage finit encore sur l'échéance à 36,1 ml et 0,46 bar, comme
  la veille. Selon la règle posée le 15/11, la galette n'expliquait pas
  l'échéance. La pression au repos est de 0,25 bar ; le débit de 3,6 ml/s
  n'y ajoute que 0,21 bar.
- *Le Digmesa sous-comptait la vibratoire, indice fort.* Au rinçage, la
  vibratoire donnait 15 à 19 ml au Digmesa pour 18,6 à 36,5 g en tasse
  (1,07 à 2,15 g/ml, ≈ 1,5 en médiane, 17 infusions du 1er au 11/11) ; la
  MPB003 donne 1,24 puis 1,03 g/ml. Les 17 à 30 ml de remplissage de la
  vibratoire valaient donc plutôt ≈ 25 à 45 ml réels, à ≈ 4,5 ml/s contre
  3,6 ml/s ce matin. Les volumes de remplissage et de goutte de la
  vibratoire ne servent plus de référence. Moins de débit, c'est moins de
  pression dans le même circuit : le seuil de 0,8 bar n'est jamais atteint,
  et la pré-infusion à 50 % (2,1 ml/s) n'ajoute que 0,2 bar. C'est
  l'impression de David.
- *Oscillation : le terme dérivé, mesuré et simulé.* Entre une commande et
  son effet sur la pression, il passe ≈ 0,25 à 0,4 s. À la période de
  l'oscillation (1,3 Hz), le terme dérivé pèse ≈ 60 %/bar, quatre fois le
  proportionnel (15 %/bar). Le calcul de 0.5.5 avait mesuré le bruit de la
  pente sur un plateau régulé sans dérivée (±1,3 % de commande) ; boucle
  fermée, la dérivée entretient sa propre oscillation. Le premier pic
  baisse (9,56 bar contre 9,92), mais chaque cycle remonte à 9,4–9,7 bar.
- *Simulation.* Modèle pompe + galette (retard, moteur du premier ordre,
  fuite interne de 0,33 ml/s par bar, compliance, galette linéaire), calé
  en boucle fermée pour reproduire les deux infusions : en 0.5.5,
  7,42–9,42 bar, commande 28–100 %, période 0,90 s (mesuré 7,34–9,68,
  10–100 %, 0,78 s) ; en 0.5.4, pic à 10,07 bar et plateau stable
  9,00–9,08 (mesuré 9,92 et 8,86–9,11). Pic simulé sur la galette de la
  veille, montée depuis 3 bar à 100 %, retard de 0,25 / 0,35 / 0,4 s :

  | Régulation | Pic | Plateau |
  | --- | --- | --- |
  | 0.5.4 (PI toutes les 200 ms) | 10,06 bar (retard 0,25 s) | stable |
  | 0.5.5 (Kd 7,5 permanent) | 9,59 bar | **oscille, 7,4–9,6 bar** |
  | 1 : Kd = 0, PI toutes les 100 ms | 9,39 / 9,78 / 9,96 bar | stable, ±1 % |
  | 2 : Kd 7,5 jusqu'au premier pic | 9,44 bar ; 8,7 bar atteint 0,8 s plus tard | stable |
  | 2 : Kd 2 jusqu'au premier pic | 8,93 / 9,20 / 9,41 bar | stable, ±1 % |
  | 2 : Kd 3 jusqu'au premier pic | 8,93 / 9,04 / 9,26 bar | stable, ±1 % |
  | 3 : Kd 2 permanent | 8,93 / 9,20 / 9,41 bar | stable, ±2 % |

  Une bonne part du gain sur 0.5.4 vient du PI à chaque mesure (10,06 →
  9,39 bar). Kd = 7,5 est trop fort même pendant la seule montée : la
  pression cale avant la cible, puis dépasse. Avec Kd = 2 à 3, le pic baisse
  encore de 0,4 à 0,7 bar ; limité à la montée, le terme dérivé ne touche
  plus le plateau, et reste stable à 0,5 s de retard (±0,2 bar, contre
  ±0,34 pour Kd = 3 permanent). Simulé seulement : un modèle calé sur deux
  infusions, galette à résistance constante.
- *Chauffe, mesuré.* +3,23 °C au remplissage, après +2,56 °C la veille :
  deuxième dépassement de suite, le critère posé le 15/11 pour reprendre la
  loi de chauffe. Tasse à 92,87 °C, 0,4 °C au-dessus de la plage. Retour à
  la consigne encore long : 897,0 s, chauffe allumée 94,5 s.
- *Concentration, mesuré.* Deux moyennes de trois tests au DiFluid R2 :
  **7,62 et 7,64 %** (indice 1,34652 et 1,34655, échantillon à 24,1–24,2 °C),
  soit **21,5 et 21,6 %** d'extraction avec 21,2 g / 7,5 g. Proche de la
  veille (7,63 à 7,75 %, 21,1 à 21,4 %) avec une mouture plus grosse de deux
  crans et un ratio plus haut.
- *Goût, David.* **Très bon, acidulé et fruité, « probablement dans les
  meilleurs cafés que j'ai goûtés »**. Peu de crème, que David attribue au
  peu de temps passé à 9 bar.

**Décision** (David). **Remplissage à 100 %** pour voir s'il finit sur la
pression. **Écran 0.5.6** : terme dérivé de **Kd = 3 %/(bar/s) pendant la
seule montée**, éteint à la première pente nulle ou négative une fois le PI
actif ; PI à chaque mesure comme en 0.5.5. Profil inchangé par ailleurs. La
simulation est reprise dans `firmware/analysis/simulate_brew_pressure.py`
(`calibrate` sur les deux captures, `compare` pour les variantes).

*Estimé.* À 100 %, la pompe tournait à ≈ 4 500 tr/min et le Digmesa
comptait ≈ 5,1 ml/s à 1,5 bar ce matin : ≈ 5 à 5,5 ml/s au remplissage,
50 ml et plus en 10 s. La pression au repos est de 0,25 bar et le débit
ajoutait 0,21 bar à 3,6 ml/s ; à 5,3 ml/s, elle irait vers 0,55 bar si la
perte de charge suit le débit, 0,7 bar si elle suit son carré. **Le seuil
de 0,8 bar reste donc incertain** ; l'échéance à ≈ 50 ml est le cas
probable.

| Point | Attendu (prochaine infusion, remplissage à 100 %) |
| --- | --- |
| Dose | pesée ; ratio = final / dose pesée |
| Remplissage | ≈ 5 à 5,5 ml/s ; fin sur la pression possible, sinon échéance vers 50 ml ; noter la fin et la pression |
| Première goutte | plus tôt qu'à 4,7 s dans l'infusion ; noter si elle arrive pendant la pré-infusion |
| Hydraulique | 4,7 à 7,6 bar·s/g ; en 0.5.6, pic sous 9,4 bar, plateau stable vers 9,0 bar, commande à ± 5 % au plus, plus d'à-coups audibles |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final |
| Chauffe | NTC au remplissage à noter : un remplissage plus court ou plus long change la durée de chauffe à 90 % |
| Tasse | 89,0 à 92,5 °C ; goût noté |
| Extraction | TDS au DiFluid R2 |

### 16 novembre, 15 h 02 — `261116-150255`

**Contexte.** **Première infusion en écran 0.5.6** (terme dérivé de
Kd = 3 %/(bar/s) pendant la seule montée) ; sensors encore en 0.5.5, qui ne
diffère de 0.5.6 que par son numéro. **Remplissage à 100 %** au lieu de
70 %. Cozy Chocolate, même mouture que le matin. Single espresso,
porte-filtre sans fond, 7,5 g (pesée non précisée), cible 20 g, anticipation
de 1,0 g, consigne de 90 °C. Boîtier de l'écran à 29,0 °C et 40,8 %.

**Observé par David.** Au retrait du porte-filtre, **encore pas mal d'eau
au-dessus de la galette**, « comme si la pression avait baissé avant la
fermeture de la vanne » : pas de grande décharge.

**Routine** : guide ouvert à 84,4 °C ; rinçage de 5,0 s, 28,5 ml, 28,9 g,
pression maximale 0,16 bar. **Retour à la consigne en 512,6 s**, minimum
78,3 °C, chauffe allumée 78,6 s pendant l'attente ; porte-filtre en place
679,9 s après la consigne ; préparation de 87,7 s. Tasse de 110,8 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,28 → 0,37 bar |
| Remplissage | 8,01 s | **5,58 s, sur la pression** | **30,5 ml (5,47 ml/s)** | 0,37 → **0,91 bar** |
| Pré-infusion | 13,59 s | 4,13 s, échéance | 8,4 ml (2,04 ml/s) | 0,91 → 1,14 bar |
| Infusion | 17,72 s | 20,07 s | 29,7 ml | **9,05 bar max** |

- **Première goutte (0,3 g) à 19,46 s, à 1,60 bar**, 42,6 ml, **1,7 s**
  après le début de l'infusion (4,7 s le matin).
- 8 bar à 21,89 s (4,2 s après le début de l'infusion), 2,2 g en tasse.
  **Pic à 9,05 bar** à 22,96 s. La commande descend à 66 % vers 7,4 bar ;
  la pression marque un palier à 7,8 bar (21,4 à 21,7 s), où la pente nulle
  éteint le terme dérivé, puis le PI finit la montée.
- Depuis 8 bar : 15,9 s, **1,08 g/s** en tasse, 1,14 ml/s en amont.
  **19,3 g à l'arrêt de la pompe**, **20,6 g final**, 1,3 g de gouttes.
  Pompe en marche 29,7 s.
- Plateau (24,0 à 37,7 s) : **8,87 ± 0,08 bar**, pompe à **67–70 %**,
  1,07 g/s, soit **8,28 bar·s/g** à 7,5 g. Pompe à 2 530 tr/min,
  4,22 ml/s refoulés, 1,09 ml/s au Digmesa : fuite interne de 3,13 ml/s.
- **Après l'arrêt** : la pression reste à 8,98 bar jusqu'à 0,2 s, descend à
  8,49 bar à 0,4 s, 7,65 bar à 0,6 s, **6,48 bar à 0,9 s**, puis remonte
  avec la chauffe (8,05 bar à 7,8 s). Le tachymètre lit 0 à 0,71 s ; la
  vanne se ferme 200 ms après, vers 0,9 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 16/11 15 h 02 | 2,9 s | 6,9 s | 11,7 s | 19,1 s |
  | 16/11 11 h 29 | 5,1 s | 8,3 s | 12,7 s | 18,4 s |
  | 15/11 21 h 41 | 6,4 s | 11,0 s | 16,4 s | 24,0 s |

**Thermique.** NTC de 90,12 °C au départ, **+1,33 °C** pendant le
remplissage, −2,03 °C pendant la pré-infusion ; 89,71 °C au début de
l'infusion, maximum de 91,79 °C pompe en marche ; 87,97 °C à l'arrêt.
**Baisse pompe en marche −2,14 °C.** **Tasse : 89,79 °C, −0,21 °C** ;
90,70 °C pondérée par le volume.

**Attendus vérifiés** (entrée de 11 h 29, remplissage à 100 %).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Dose | pesée ; ratio = final / dose pesée | pesée non précisée ; ratio **2,75** à la dose du profil |
| Remplissage | ≈ 5 à 5,5 ml/s ; fin sur la pression possible, sinon échéance vers 50 ml | 5,47 ml/s : atteint ; **fin sur la pression, 0,91 bar à 5,58 s, 30,5 ml** |
| Première goutte | plus tôt qu'à 4,7 s dans l'infusion ; noter si elle arrive pendant la pré-infusion | 1,7 s : atteint ; pendant l'infusion |
| Hydraulique | 4,7 à 7,6 bar·s/g ; en 0.5.6, pic sous 9,4 bar, plateau stable vers 9,0 bar, commande à ± 5 % au plus, plus d'à-coups audibles | **8,28 bar·s/g, au-dessus** ; pic 9,05 bar, plateau 8,87 ± 0,08 bar, pompe 67–70 % : atteint ; à-coups non signalés |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final | 19,3 g ; 20,6 g : atteint |
| Chauffe | NTC au remplissage à noter | +1,33 °C ; **baisse pompe en marche −2,14 °C, au-delà de −1,7** |
| Tasse | 89,0 à 92,5 °C ; goût noté | 89,79 °C : atteint ; goût noté |
| Extraction | TDS au DiFluid R2 | **7,60 %, 20,9 %** |

**Lecture.**

- *Régulation 0.5.6, mesuré.* Pic à 9,05 bar et plateau à ± 0,08 bar,
  commande de 67 à 70 % : le plateau est aussi calme qu'en 0.5.4
  (± 0,05 bar le 15/11), sans le pic à 9,92 bar. La simulation donnait 8,96
  à 9,34 bar de pic pour une galette serrée. Le palier à 7,8 bar montre que
  Kd = 3 freine encore un peu tôt : 8 bar arrive 0,4 s plus tard qu'en
  ligne droite. Sans conséquence ici.
- *Remplissage à 100 %, mesuré.* Il finit sur la pression en 5,58 s, avec
  30,5 ml à 5,47 ml/s, soit 0,91 bar contre 0,46 bar à 3,6 ml/s le matin.
  L'estimation (0,55 à 0,7 bar) était trop basse : la perte de charge
  croît plus vite que le carré du débit, ou la galette mouillée résiste
  déjà davantage. La goutte arrive 1,7 s après le début de l'infusion.
- *Chauffe, mesuré.* Avec 5,6 s de remplissage au lieu de 10, la NTC ne
  monte que de 1,33 °C (+3,23 et +2,56 °C sur 10 s) : la durée de chauffe
  à 90 % pendant le remplissage explique au moins une part de la montée.
  La pré-infusion la reprend (−2,03 °C) et la baisse pompe en marche
  (−2,14 °C) dépasse la plage ; la tasse tombe à 89,79 °C, dans la plage.
- *Galette, mesuré.* 8,28 bar·s/g contre 6,72 le matin, à mouture égale :
  dans la dispersion du moulin à cran fixe (+62 %).
- *Eau sur la galette, hypothèse.* Le capteur de pression est en amont de
  la vanne : après sa fermeture, il lit la chaudière, pas le groupe. Avant
  la fermeture, il lit les deux. Ce soir, la pression descend de 8,98 à
  6,48 bar entre 0,2 et 0,9 s après la consigne à 0 : la pompe ralentit,
  la galette laisse passer l'eau, et la vanne ne se ferme qu'une fois le
  tachymètre à l'arrêt depuis 200 ms (règle de 0.5.1, pour les purges à
  100 % sans charge). Avec la vibratoire, la même chute finissait en
  0,4 s (10/11 : 9,06 → 6,81 bar ; 11/11 : 8,83 → 6,50 bar) ; avec la
  MPB003, en 0,5 à 0,9 s (15/11 et 16/11). La décharge du groupe part donc
  peut-être d'une pression plus basse. Non établi : la chute à ≈ 6,5 bar
  existe aussi avec la vibratoire, où elle est la fermeture elle-même, et
  le capteur ne voit pas le groupe après la fermeture. Premier signalement :
  rien sur les deux infusions précédentes de la MPB003.
- *OPV, signalé par David et mesuré.* Un peu d'eau dans la tasse de
  retour de l'OPV. Pendant l'infusion, la pression ne dépasse pas
  9,05 bar (ouverture vers 9,45 bar), et le Digmesa (1,09 ml/s) suit la
  tasse (1,07 g/s) au plateau : rien n'est passé par l'OPV pendant la
  mesure. Après l'arrêt, la chaudière fermée remonte avec la chauffe, à
  0,26 bar/s en fin de capture (8,64 bar à 47,9 s) : l'OPV s'ouvre
  probablement ≈ 3 s plus tard. **Le matin, en revanche**, 15 mesures
  dépassent 9,3 bar pendant l'oscillation, et le Digmesa compte 2,06 ml/s
  pour 1,29 g/s en tasse : la « fuite interne » de 2,62 ml/s de 11 h 29
  inclut le retour de l'OPV.
- *Concentration, mesuré.* **TDS de 7,60 %** (un seul test, indice
  1,34649, échantillon à 27,0 °C), **20,9 %** d'extraction avec
  20,6 g / 7,5 g.
- *Goût, David.* **Très bon, un peu moins acide que le matin.** Tasse plus
  froide de 3,1 °C (89,79 contre 92,87 °C), extraction un peu plus basse
  (20,9 contre 21,5 %).

**Décision** (David). **Sensors 0.5.7 : en fin d'infusion, sous au moins
5 bar et à 3 500 tr/min au plus, la vanne se ferme avec la consigne à 0** ;
la règle du tachymètre reste pour les purges, qui doivent toujours faire
baisser la pression. **Consigne à 92 °C envisagée** par David pour
retrouver l'acidité du matin (tasse attendue vers 91,8 °C) ; pré-infusion à
60 % envisagée aussi, à essayer après la consigne pour ne changer qu'une
chose à la fois.

| Point | Attendu (prochaine infusion, 0.5.7, si la consigne passe à 92 °C) |
| --- | --- |
| Dose | pesée ; ratio = final / dose pesée |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar, plateau 9,0 ± 0,1 bar |
| Arrêt | pression lue à la fermeture plus haute que 6,5 bar ; noter l'eau sur la galette et la décharge ; retour OPV après l'arrêt probable |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final |
| Chauffe | NTC +1 à +2 °C au remplissage |
| Tasse | 90,5 à 92,5 °C ; goût noté au regard de l'acidité |
| Extraction | TDS au DiFluid R2 |

### 17 novembre, 8 h 08 — `261117-080814`

**Contexte.** **Première infusion en 0.5.7**, écran et sensors : en fin
d'infusion, sous au moins 5 bar et à 3 500 tr/min au plus, la vanne se
ferme avec la consigne à 0. **Consigne à 92 °C** (90 °C la veille).
Remplissage à 100 %. Cozy Chocolate, mouture non précisée. Single espresso,
porte-filtre sans fond, **7,4 g selon David** (dose du profil 7,5 g), cible 20 g,
anticipation de 1,0 g. Boîtier de l'écran à 34,3 °C et 40,2 %.

**Observé par David.** **Goût : très satisfait.** Pas de mesure TDS. À
l'écran, la pression se tient plutôt vers 8,6–8,7 bar que vers 9. À
l'arrêt, **l'aspiration par la purge est très forte** : galette très
dégradée, café remonté contre la douchette. La fermeture lui semble « un
poil trop tôt » ; garder un peu d'eau au-dessus de la galette serait
probablement plus propre.

**Routine** : guide ouvert à 88,52 °C ; rinçage de 5,1 s, 27,7 ml, 23,6 g,
pression maximale 0,17 bar. **Retour à la consigne en 191,9 s**, minimum
82,75 °C, chauffe allumée 70,3 s pendant l'attente ; porte-filtre en place
931,3 s après la consigne ; préparation de 76,6 s. Tasse de 125 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,21 → 0,32 bar |
| Remplissage | 8,00 s | **8,94 s, sur la pression** | **50,6 ml (5,66 ml/s)** | 0,32 → 0,87 bar |
| Pré-infusion | 16,94 s | 3,27 s, goutte | 6,4 ml (1,96 ml/s) | 0,87 → 1,27 bar |
| Infusion | 20,21 s | 14,84 s | 33,3 ml | **8,90 bar max** |

- **Première goutte (0,3 g) à 20,97 s, à 1,38 bar**, 58,2 ml, **0,75 s**
  après le début de l'infusion ; la pré-infusion s'arrête sur le premier
  poids.
- 8 bar à 25,83 s (5,6 s après le début de l'infusion), 5,5 g en tasse.
  La commande descend de 100 à 76 % entre 24,4 et 25,2 s (terme dérivé),
  la pression marque un palier à 8,1 bar (25,9 à 26,3 s), puis le PI la
  fait monter lentement : 8,5 bar à 27,2 s, 8,7 bar à 29,6 s, **pic à
  8,90 bar à 34,58 s**, juste avant l'arrêt.
- Depuis 8 bar : 9,2 s, **1,49 g/s** en tasse, 1,66 ml/s en amont.
  **19,2 g à l'arrêt de la pompe**, **20,7 g final**, 1,5 g de gouttes.
  Pompe en marche 26,9 s.
- **Plateau (27,8 à 34,9 s) : 8,73 ± 0,09 bar**, pompe à **71–73 %**,
  1,50 g/s, soit **5,84 bar·s/g**, 5,92 ramenés à 7,5 g. Pompe à 2 805 tr/min,
  4,68 ml/s refoulés, 1,60 ml/s au Digmesa : fuite interne de 3,07 ml/s.
- **Après l'arrêt** : la vanne se ferme avec la consigne à 0, à 35,05 s,
  sur une dernière mesure à 8,89 bar et 2 835 tr/min. Le capteur lit
  ensuite la chaudière fermée : **7,48 bar à 0,33 s**, puis remontée avec
  la chauffe (8,03 bar à 2,3 s, 9,09 bar à 9,9 s, fin de capture). Le
  tachymètre lit 816 tr/min à 0,33 s, 0 à 0,65 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 17/11 8 h 08 | 1,8 s | 5,4 s | 8,6 s | 14,1 s |
  | 16/11 15 h 02 | 2,9 s | 6,9 s | 11,7 s | 19,1 s |
  | 16/11 11 h 29 | 5,1 s | 8,3 s | 12,7 s | 18,4 s |

**Thermique.** NTC de 91,71 °C au départ, +0,28 °C pendant la précharge,
**+2,62 °C pendant le remplissage**, **+0,34 °C pendant la
pré-infusion** ; 94,98 °C au début de l'infusion, **maximum de 97,11 °C** à
28,7 s, chauffe éteinte pendant toute l'infusion ; 95,80 °C à l'arrêt.
**Aucune baisse pompe en marche** (minimum de 92,04 °C, au début du
remplissage). **Tasse : 96,57 °C, +4,57 °C au-dessus de la consigne** ;
94,77 °C pondérée par le volume.

**Attendus vérifiés** (entrée de la veille, 15 h 02).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Dose | pesée ; ratio = final / dose pesée | 7,4 g selon David ; ratio **2,80** |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s | 0,87 bar, 5,66 ml/s : atteint ; **mais 8,94 s et 50,6 ml** (30,5 ml la veille) |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar, plateau 9,0 ± 0,1 bar | 5,84 bar·s/g, pic 8,90 bar : atteint ; **plateau 8,73 ± 0,09 bar, sous la plage** |
| Arrêt | pression lue à la fermeture plus haute que 6,5 bar ; noter l'eau sur la galette et la décharge | **8,89 bar** : atteint ; **décharge très forte, galette dégradée, café sur la douchette** |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final | 19,2 g ; 20,7 g : atteint |
| Chauffe | NTC +1 à +2 °C au remplissage | **+2,62 °C, au-dessus** |
| Tasse | 90,5 à 92,5 °C ; goût noté au regard de l'acidité | **96,57 °C, au-dessus de 4,1 °C** ; très satisfait |
| Extraction | TDS au DiFluid R2 | non mesurée |

**Lecture.**

- *Pression au plateau, signalé par David et mesuré.* 8,73 ± 0,09 bar en
  moyenne sur le plateau, 0,27 bar sous la consigne (8,87 bar la veille,
  sur 13,6 s de plateau). Après le palier du terme dérivé à 8,1 bar,
  l'écart se referme au rythme de l'intégrale : Ki = 3 %/(bar·s), soit
  ≈ 1 %/s pour 0,3 bar d'écart, pendant que le terme proportionnel
  décroît. La commande reste entre 71 et 73 % et la pression gagne
  0,4 bar en 7 s. La galette rapide (1,5 g/s) arrête l'infusion avant que
  la pression atteigne 9 bar.
- *Arrêt 0.5.7, mesuré.* La condition est remplie (8,89 bar,
  2 835 tr/min) et la vanne se ferme avec la pompe : le groupe se vide
  par la purge depuis ≈ 8,9 bar au lieu de ≈ 6,5 bar la veille. De l'eau
  sur la galette sans grande décharge, la veille ; décharge très forte et
  galette dégradée ce matin.
- *Délai de 50 ms, mesuré sur l'infusion de la veille.* Après la consigne
  à 0, la pression du groupe reste à 8,98 bar à 57 ms, puis passe à
  8,49 bar à 284 ms, 7,65 bar à 415 ms, 7,33 bar à 584 ms et 6,48 bar à
  770 ms. Fermer la vanne 50 ms plus tard la fermerait donc encore vers
  8,9 bar. Les captures, à 100 ms, ne distinguent pas 50 ms.
- *Chaudière fermée, mesuré.* Elle perd 1,4 bar dans les 0,33 s qui
  suivent la fermeture, au lieu de monter de moins de 1 bar comme
  l'estimait 0.5.7. Hypothèses : retour par le clapet avant qu'il se
  ferme, ou passage par la vanne pendant sa commutation. Non établi.
- *Chauffe, mesuré.* La tasse dépasse la consigne de 4,57 °C (−0,21 °C la
  veille). La NTC monte de 2,62 °C pendant un remplissage de 8,94 s,
  chauffe à 90 % (5,58 s la veille), puis continue de monter pendant la
  pré-infusion et pendant l'infusion, chauffe éteinte, jusqu'à 97,11 °C.
  La veille, la pré-infusion faisait −2,03 °C. Le remplissage plus long et
  l'inertie de la résistance expliquent peut-être une part de l'écart.
  Non établi.
- *Galette, mesuré.* 5,84 bar·s/g contre 8,28 la veille. Le remplissage
  admet 50,6 ml avant 0,8 bar (30,5 ml la veille) et la goutte arrive
  0,75 s après le début de l'infusion : galette plus perméable. David
  l'attribue à la dose, 7,4 g au lieu de 7,5 g. Ramenée à 7,5 g
  proportionnellement, la résistance ne passe qu'à 5,92 bar·s/g ; une
  galette moins haute laisse aussi plus d'espace au-dessus d'elle, ce que
  la règle proportionnelle ne compte pas.
- *Goût, David.* **Très satisfait.** Tasse à 96,57 °C selon la NTC,
  extraction non mesurée.

**Décision** (David). **Sensors 0.5.8 : en fin d'infusion, la vanne se
ferme quand le groupe passe sous 7,5 bar**, au plus tard 1 s après la
consigne à 0 ; conditions d'entrée inchangées (au moins 5 bar, pompe à
3 500 tr/min au plus). Relue toutes les 100 ms, la fermeture tombe vers 7,0
à 7,5 bar, ≈ 0,4 s après la consigne à 0.

| Point | Attendu (prochaine infusion, 0.5.8) |
| --- | --- |
| Dose | pesée ; ratio = final / dose pesée |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar ; plateau à noter au regard des 8,73 bar de ce matin |
| Arrêt | dernière pression lue avant la fermeture entre 7,0 et 7,5 bar, ≈ 0,4 s après la consigne à 0 ; décharge moins forte, galette moins dégradée, peu ou pas d'eau dessus |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final |
| Chauffe | NTC au remplissage et en tasse à noter au regard des +4,57 °C de ce matin |
| Tasse | goût noté |

### 17 novembre, 14 h 30 — `261117-143024`

**Contexte.** **Première infusion en 0.5.8**, écran et sensors : en fin
d'infusion, la vanne se ferme quand le groupe passe sous 7,5 bar, au plus
tard 1 s après la consigne à 0. Réglages inchangés depuis 8 h 08 : consigne
à 92 °C, remplissage à 100 %, Cozy Chocolate, single espresso, porte-filtre
sans fond, **7,6 g pesés** (dose du profil 7,5 g), cible 20 g, anticipation
de 1,0 g. **Infusion directe, hors guide** : David a oublié de lancer
l'infusion guidée, donc pas de rinçage guidé ni de tare automatique.
Salon (Netatmo, relevé
après l'infusion) : 54 %, point de rosée **13,0 °C** ; extérieur : 100 %,
point de rosée 12,2 °C. Boîtier de l'écran à 38,2 °C et 30,9 %.

**Observé par David.** **La MPB003 est validée au goût.** Rien d'autre de
signalé, ni sur la décharge ni sur la galette.

**Balance.** Sans la tare automatique du guide, elle lit **0,3 g dès le
début de la capture** et jusqu'à 19,76 s ; David aurait dû tarer à la
main. Le script prend ces 0,3 g pour la première goutte (« 0,15 s,
0,26 bar ») ; c'est l'oubli de la tare, pas le script, qui est en cause.
Les poids ci-dessous sont lus tels quels, avec la valeur nette (−0,3 g)
entre parenthèses quand elle compte. Le firmware compare le poids à celui
du début de la pré-infusion, il n'est pas trompé ; l'arrêt de la pompe,
lui, se fait sur le poids lu, donc 0,3 g plus tôt en tasse.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,15 s | 7,91 s | — | 0,26 → 0,35 bar |
| Remplissage | 8,06 s | **8,41 s, sur la pression** | **47,4 ml (5,63 ml/s)** | 0,35 → 0,90 bar |
| Pré-infusion | 16,47 s | 3,78 s, goutte | 8,0 ml (2,12 ml/s) | 0,90 → 1,29 bar |
| Infusion | 20,25 s | 14,01 s | 31,7 ml | **8,89 bar max** |

- **Première goutte (0,3 → 0,4 g) à 19,82 s, à 1,25 bar**, 54,6 ml, lue
  à la main ; le firmware termine la pré-infusion à 20,25 s, à 0,5 g lu.
- 8 bar à 25,69 s (5,44 s après le début de l'infusion), 5,5 g lus en
  tasse (5,2 g nets). **Pic à 8,89 bar à 33,82 s**, juste avant l'arrêt.
- Depuis 8 bar : 8,57 s, **1,61 g/s** en tasse, 1,64 ml/s en amont.
  **19,3 g lus à l'arrêt de la pompe (19,0 g nets)**, **21,6 g lus au final
  (21,3 g nets)**, **2,3 g de gouttes**. Pompe en marche 26,09 s.
- **Plateau (27,77 à 34,09 s) : 8,78 ± 0,06 bar**, pompe à 71–73 %,
  1,60 g/s, soit **5,50 bar·s/g**, 5,42 ramenés à 7,5 g. Pompe à
  2 785 tr/min, 4,64 ml/s refoulés, 1,59 ml/s au Digmesa : fuite interne
  de 3,05 ml/s.
- **Après l'arrêt** (consigne à 0 à 34,26 s, 8,87 bar) : 8,46 bar à
  0,35 s, **8,00 bar à 0,48 s**, puis **6,82 bar à 0,61 s**, chaudière
  fermée. La lecture sous 7,5 bar qui a fermé la vanne tombe entre deux
  échantillons de la capture. La chaudière fermée lit **6,74 bar à
  0,72 s**, puis remonte : 7,45 bar à 3,2 s, 8,82 bar en fin de capture
  (10,1 s). Le tachymètre lit 537 tr/min à 0,48 s, 0 à 0,72 s.
- Arrivée en tasse, depuis le début de l'infusion (poids nets pour
  14 h 30) :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 17/11 14 h 30 | 1,8 s | 5,0 s | 8,3 s | 13,6 s |
  | 17/11 8 h 08 | 1,8 s | 5,4 s | 8,6 s | 14,1 s |
  | 16/11 15 h 02 | 2,9 s | 6,9 s | 11,7 s | 19,1 s |

**Thermique.** NTC de 91,98 °C au départ, +0,52 °C pendant la précharge.
Pendant le remplissage, elle monte jusqu'à 93,58 °C puis redescend :
**+0,27 °C sur la phase** (+2,62 °C à 8 h 08). **−0,62 °C pendant la
pré-infusion** ; 92,15 °C au début de l'infusion, **maximum de 94,54 °C**
à 28,7 s, chauffe éteinte jusqu'à 32,47 s ; 93,45 °C à l'arrêt.
**Aucune baisse pompe en marche.** **Tasse : 94,03 °C, +2,03 °C
au-dessus de la consigne** (+4,57 °C à 8 h 08).

**Attendus vérifiés** (entrée de 8 h 08).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Dose | pesée ; ratio = final / dose pesée | 7,6 g ; ratio **2,84** lu, 2,80 net |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s | 0,90 bar, 5,63 ml/s : atteint ; 8,41 s, 47,4 ml |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar ; plateau à noter au regard des 8,73 bar | 5,50 bar·s/g, pic 8,89 bar : atteint ; plateau **8,78 ± 0,06 bar** |
| Arrêt | dernière pression lue avant la fermeture entre 7,0 et 7,5 bar, ≈ 0,4 s après la consigne à 0 ; décharge moins forte, galette moins dégradée | **non visible à 100 ms** : fermeture entre 0,48 et 0,61 s, après une lecture à 8,00 bar ; rien de signalé sur la décharge ni la galette |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,0 à 21,2 g final | 19,3 g lus : atteint ; **21,6 g lus, au-dessus**, 21,3 g nets |
| Chauffe | NTC au remplissage et en tasse à noter au regard des +4,57 °C | +0,27 °C au remplissage ; **+2,03 °C en tasse** |
| Tasse | goût noté | **MPB003 validée au goût** |

**Lecture.**

- *Arrêt 0.5.8, mesuré en partie.* La vanne se ferme entre 0,48 et 0,61 s
  après la consigne à 0, un peu plus tard que les ≈ 0,4 s estimés : la
  pression descend moins vite qu'à la fermeture de la veille (8,00 bar à
  0,48 s ici). La chaudière fermée lit 6,74 bar (7,48 bar à 8 h 08,
  fermée vers 8,9 bar) ; la perte après la fermeture se réduit donc à
  quelques dixièmes de bar si la vanne s'est fermée vers 7,4 bar
  (estimé, la valeur de fermeture n'est pas capturée).
- *Gouttes, mesuré.* 2,3 g après l'arrêt (1,5 g à 8 h 08). Pendant le
  ≈ 0,5 s où la vanne reste ouverte, le groupe sous 8 bar pousse encore à
  travers la galette ; ça explique peut-être le surplus. Hypothèse non
  testée. Le final dépasse la plage de 0,4 g lu, il y reste net.
- *Galette, mesuré.* 5,50 bar·s/g (5,84 à 8 h 08) pour 7,6 g au lieu de
  7,4 g : la dose plus forte ne ralentit pas la galette. Le remplissage
  admet 47,4 ml (50,6 ml à 8 h 08) et la goutte arrive 0,43 s avant le
  début de l'infusion.
- *Plateau, mesuré.* 8,78 bar, 0,05 bar au-dessus de 8 h 08 et toujours
  sous la consigne de 9 bar ; même commande (71–73 %), même lecture que
  le matin : l'intégrale n'a pas le temps de refermer l'écart.
- *Chauffe, mesuré.* À consigne, précharge et remplissage égaux, la NTC
  gagne +0,27 °C au remplissage au lieu de +2,62 °C, et la tasse
  2,54 °C de moins qu'à 8 h 08. Différence connue entre les deux : routine
  guidée le matin, infusion directe ici (sans rinçage guidé). Rien ne
  sépare les causes.

**Décision** (David). **MPB003 validée au goût ; réglages inchangés.**

| Point | Attendu (prochaine infusion, 0.5.8) |
| --- | --- |
| Balance | infusion guidée (tare automatique), ou tare à la main : 0,0 g au début de la capture |
| Dose | pesée ; ratio = final / dose pesée |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar ; plateau vers 8,7 à 8,8 bar |
| Arrêt | fermeture entre 0,4 et 0,7 s après la consigne à 0 ; chaudière fermée vers 6,7 bar |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,5 à 21,6 g final (gouttes vers 2 g) |
| Chauffe | tasse entre +2 et +4,6 °C sur la consigne |
| Tasse | goût noté |

### 18 novembre, 8 h 16 — `261118-081647`

**Contexte.** Écran et sensors **0.5.8**, réglages inchangés depuis la
veille : consigne à 92 °C, remplissage à 100 %, Cozy Chocolate, single
espresso, porte-filtre sans fond, **7,5 g pesés** (dose du profil),
cible 20 g, anticipation de
1,0 g. **Infusion guidée.** Salon (Netatmo) : 54 %, point de rosée
**12,9 °C** ; extérieur : 100 %, point de rosée 11,2 °C. Boîtier de l'écran
à 33,5 °C et 42,6 %. **Dernière infusion sur le moulin actuel** : la
suivante se fera au Mazzer Philos.

**Observé par David.** **Goût : bien.**

**Routine** : guide ouvert à 91,00 °C ; rinçage de 5,0 s, 27,7 ml, 38,9 g,
**pression maximale 9,04 bar** (0,17 bar à 8 h 08 la veille ; 8,31 bar le
6 novembre, sans cause établie). Minimum de 83,63 °C pendant l'attente,
**retour à la consigne 112,1 s** après l'ouverture du guide, chauffe
allumée 48,5 s ; porte-filtre en place 756,8 s après la consigne ;
préparation de 112,6 s. Tasse de 117,7 g. **La balance lit 0,0 g au début
de la capture** : la tare automatique a fonctionné.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,26 → 0,35 bar |
| Remplissage | 8,00 s | **6,68 s, sur la pression** | **36,5 ml (5,47 ml/s)** | 0,35 → 0,89 bar |
| Pré-infusion | 14,68 s | 2,16 s, goutte | 4,8 ml (2,23 ml/s) | 0,89 → 1,13 bar |
| Infusion | 16,84 s | 14,76 s | 33,3 ml | **8,95 bar max** |

- **Première goutte (0,3 g) à 17,17 s, à 1,17 bar**, 42,2 ml, **0,33 s**
  après le début de l'infusion.
- 8 bar à 22,77 s (5,93 s après le début de l'infusion), 6,6 g en tasse.
  **Pic à 8,95 bar à 30,10 s.**
- Depuis 8 bar : 8,83 s, **1,43 g/s** en tasse, 1,46 ml/s en amont.
  **19,2 g à l'arrêt de la pompe**, **21,3 g final**, **2,1 g de gouttes**.
  Pompe en marche 23,48 s.
- **Plateau (24,78 à 31,48 s) : 8,83 ± 0,08 bar**, pompe à 70–72 %,
  1,40 g/s, soit **6,29 bar·s/g**. Pompe à 2 721 tr/min, 4,53 ml/s
  refoulés, 1,44 ml/s au Digmesa : fuite interne de 3,10 ml/s.
- **Après l'arrêt** (consigne à 0 à 31,59 s, 8,91 bar) : 8,81 bar à
  0,30 s, 8,30 bar à 0,41 s, **7,68 bar à 0,60 s**, puis **6,34 bar à
  0,73 s**, chaudière fermée. La lecture sous 7,5 bar qui a fermé la vanne
  tombe entre deux échantillons de la capture. La chaudière fermée remonte
  ensuite : 7,11 bar à 1,9 s, 8,69 bar en fin de capture (10,1 s). Le
  tachymètre lit 277 tr/min à 0,60 et 0,73 s, 0 à 0,80 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 18/11 8 h 16 | 1,2 s | 4,7 s | 8,2 s | 14,1 s |
  | 17/11 14 h 30 | 1,8 s | 5,0 s | 8,3 s | 13,6 s |
  | 17/11 8 h 08 | 1,8 s | 5,4 s | 8,6 s | 14,1 s |

**Thermique.** NTC à 92,00 °C au départ. **+0,93 °C pendant le
remplissage**, −0,38 °C pendant la pré-infusion ; 93,10 °C au début de
l'infusion, **maximum de 93,90 °C** à 24,57 s, chauffe éteinte dès 31,20 s ;
92,46 °C à l'arrêt. **Aucune baisse pompe en marche.** **Tasse : 93,30 °C,
+1,30 °C au-dessus de la consigne.**

**Attendus vérifiés** (entrée du 17 novembre, 14 h 30).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Balance | 0,0 g au début de la capture | 0,0 g, infusion guidée : atteint |
| Dose | pesée ; ratio = final / dose pesée | 7,5 g ; ratio **2,84** |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s | 0,89 bar, 5,47 ml/s : atteint ; 6,68 s, 36,5 ml |
| Hydraulique | 4,7 à 7,6 bar·s/g ; pic sous 9,4 bar ; plateau vers 8,7 à 8,8 bar | 6,29 bar·s/g, pic 8,95 bar : atteint ; plateau **8,83 ± 0,08 bar**, juste au-dessus |
| Arrêt | fermeture entre 0,4 et 0,7 s après la consigne à 0 ; chaudière fermée vers 6,7 bar | fermeture entre 0,60 et 0,73 s, après une lecture à 7,68 bar : en limite haute ; **chaudière fermée à 6,34 bar**, sous l'attendu |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,5 à 21,6 g final (gouttes vers 2 g) | 19,2 g, 21,3 g, 2,1 g de gouttes : atteint |
| Chauffe | tasse entre +2 et +4,6 °C sur la consigne | **+1,30 °C, sous la plage** |
| Tasse | goût noté | **bien** |

**Lecture.**

- *Galette, mesuré.* 6,29 bar·s/g contre 5,50 la veille à 14 h 30 :
  +14 %, dans la variabilité de ce moulin à cran fixe (4,7 à 7,6 bar·s/g).
  Le remplissage admet 36,5 ml (47,4 ml la veille) et la goutte arrive
  0,33 s après le début de l'infusion. La dose, plus légère que la veille
  (7,5 g contre 7,6 g), n'explique pas une galette plus résistante.
- *Arrêt, mesuré.* Fermeture entre 0,60 et 0,73 s, comme la veille entre
  0,48 et 0,61 s. La chaudière fermée lit 6,34 bar (6,74 bar la veille) :
  la vanne s'est fermée sous 7,68 bar, à une valeur non capturée. 2,1 g de
  gouttes, comme la veille (2,3 g).
- *Plateau, mesuré.* 8,83 bar, toujours sous la consigne de 9 bar, à la
  même commande (70–72 %) ; l'écart à 9 bar se réduit d'une infusion à
  l'autre (8,73, 8,78, 8,83), sans réglage changé.
- *Chauffe, mesuré.* +1,30 °C en tasse avec la routine guidée : la routine
  guidée seule n'explique donc pas les +4,57 °C du 17 à 8 h 08 (hypothèse
  laissée ouverte la veille). Le remplissage gagne +0,93 °C (+0,27 °C la
  veille, +2,62 °C à 8 h 08).
- *Rinçage à 9,04 bar, mesuré.* Le rinçage guidé monte à la pression
  d'infusion, comme le 6 novembre (8,31 bar), et 38,9 g arrivent en tasse
  pour 27,7 ml au Digmesa. Cause non établie ; David ne signale rien.

**Référence MPB003 pour le Mazzer Philos.** Les trois dernières infusions,
même firmware de vanne (0.5.7 puis 0.5.8), consigne à 92 °C, remplissage à
100 %, Cozy Chocolate, toutes bonnes au goût, fixent ce que le nouveau
moulin doit atteindre :

| Mesure | 17/11 8 h 08 | 17/11 14 h 30 | 18/11 8 h 16 | Référence |
| --- | ---: | ---: | ---: | --- |
| Dose | 7,4 g | 7,6 g | 7,5 g | 7,4 à 7,6 g pesés |
| Résistance au plateau | 5,84 bar·s/g | 5,50 bar·s/g | 6,29 bar·s/g | **5,5 à 6,3 bar·s/g** |
| Débit en tasse depuis 8 bar | 1,49 g/s | 1,61 g/s | 1,43 g/s | 1,4 à 1,6 g/s |
| 8 bar après le début de l'infusion | 5,6 s | 5,44 s | 5,93 s | 5,4 à 5,9 s |
| 18 g après le début de l'infusion | 14,1 s | 13,6 s | 14,1 s | 13,6 à 14,1 s |
| Volume au remplissage | 50,6 ml | 47,4 ml | 36,5 ml | à noter, non retenu |
| Final | 20,7 g | 21,3 g nets | 21,3 g | 20,7 à 21,3 g |
| Goût | très satisfait | validée | bien | — |

**Décision** (David). **Réglages inchangés ; la prochaine infusion se fait
au Mazzer Philos** (moulin single dose). Les infusions MPB003 ci-dessus
servent de référence au réglage du nouveau moulin.

| Point | Attendu (prochaine infusion, 0.5.8, Mazzer Philos) |
| --- | --- |
| Moulin | Mazzer Philos, cran noté ; dose sortie du moulin pesée avant tout complément |
| Balance | infusion guidée, 0,0 g au début de la capture |
| Dose | pesée et communiquée ; ratio = final / dose pesée |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s |
| Hydraulique | **5,5 à 6,3 bar·s/g** (référence MPB003) ; hors de 4,7 à 7,6 bar·s/g, le cran est à revoir ; pic sous 9,4 bar ; plateau vers 8,7 à 8,85 bar |
| Arrêt | fermeture entre 0,4 et 0,75 s après la consigne à 0 ; chaudière fermée entre 6,3 et 6,8 bar |
| Rendement | arrêt de la pompe vers 19,0 à 19,3 g, 20,5 à 21,6 g final (gouttes vers 2 g) |
| Chauffe | tasse entre +1,3 et +4,6 °C sur la consigne |
| Rinçage | pression maximale au rinçage guidé notée (0,17 à 9,04 bar observés) |
| Tasse | goût comparé à la référence MPB003 |

### 18 novembre, 14 h 42 — `261118-144249`

**Contexte.** **Première infusion au Mazzer Philos**, bague au **chiffre
30** ; à l'œil, la mouture ressemble à celle de l'ancien moulin. Écran et
sensors 0.5.8, réglages inchangés : consigne à 92 °C, remplissage à 100 %,
Cozy Chocolate, single espresso, porte-filtre sans fond, **7,5 g de grains
pour 7,4 g sortis du moulin** (rétention ≈ 0,1 g), cible 20 g, anticipation de 1,0 g. Infusion guidée. Pas de TDS, humidité du
salon non relevée. Boîtier de l'écran à 33,9 °C et 39,4 %.

**Observé par David.** **Goût plus clair, aucune amertume, « très
intéressant ».** **Aucun channelling, filet parfaitement centré** sous le
porte-filtre sans fond.

**Routine** : guide ouvert à 72,81 °C (machine froide) ; rinçage de 5,0 s,
27,3 ml, 36,2 g, pression maximale **0,31 bar** (9,04 bar à 8 h 16).
Minimum de 82,00 °C pendant l'attente, retour à la consigne 943,7 s après
l'ouverture du guide, chauffe allumée 82,8 s ; porte-filtre en place
535,9 s après la consigne ; préparation de 95,0 s. Tasse de 114,8 g. La
balance a été perdue **4,07 s au total pendant le guide**, avant
l'infusion ; elle lit 0,0 g au début de la capture et rien ne manque dans
les poids de l'infusion.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,09 s | — | 0,25 → 0,32 bar |
| Remplissage | 8,09 s | **9,09 s, sur la pression** | **51,8 ml (5,70 ml/s)** | 0,32 → 0,92 bar |
| Pré-infusion | 17,18 s | **4,03 s, échéance** | 7,6 ml (1,89 ml/s) | 0,92 → 1,47 bar |
| Infusion | 21,21 s | 17,32 s | 31,7 ml | **8,96 bar max** |

- **Première goutte (0,3 g) à 24,38 s, à 4,27 bar**, 68,7 ml, **3,17 s
  après le début de l'infusion** : la pré-infusion s'arrête sur son
  échéance de 4 s, sans goutte (0,33 s après le début de l'infusion à
  8 h 16, avant à 14 h 30 la veille).
- 8 bar à 25,57 s (4,37 s après le début de l'infusion), **1,4 g en
  tasse**. Pic à 8,96 bar à 37,60 s.
- Depuis 8 bar : 12,95 s, **1,36 g/s** en tasse, 1,43 ml/s en amont.
  **19,0 g à l'arrêt de la pompe**, **21,1 g final**, 2,1 g de gouttes.
  Pompe en marche 30,43 s ; **14,15 s de la première goutte à l'arrêt**
  (14,42 s à 8 h 16).
- **Plateau (27,61 à 38,41 s) : 8,85 ± 0,05 bar**, pompe à 69–73 %,
  1,38 g/s, soit **6,42 bar·s/g**, 6,51 ramenés à 7,5 g. Pompe à 2 729 tr/min, 4,55 ml/s
  refoulés, 1,41 ml/s au Digmesa : fuite interne de 3,14 ml/s.
- **Après l'arrêt** (consigne à 0 à 38,52 s, 8,91 bar) : 7,91 bar à
  0,42 s, **7,52 bar à 0,61 s**, puis **6,61 bar à 0,74 s**, chaudière
  fermée, qui remonte à 9,22 bar en fin de capture (10,1 s). Le tachymètre
  lit 264 tr/min à 0,61 et 0,74 s, 0 à 0,80 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 18/11 14 h 42, Philos 30 | 4,1 s | 7,6 s | 11,4 s | 16,9 s |
  | 18/11 8 h 16 | 1,2 s | 4,7 s | 8,2 s | 14,1 s |
  | 17/11 14 h 30 | 1,8 s | 5,0 s | 8,3 s | 13,6 s |

**Thermique.** NTC à 92,24 °C au départ, **+1,21 °C pendant le
remplissage**, +0,51 °C pendant la pré-infusion ; 94,49 °C au début de
l'infusion, maximum de 96,10 °C ; 94,54 °C à l'arrêt. Aucune baisse pompe
en marche. **Tasse : 95,43 °C, +3,43 °C au-dessus de la consigne.**

**Attendus vérifiés** (entrée de 8 h 16).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Moulin | Mazzer Philos, cran noté ; dose sortie du moulin pesée | chiffre 30 ; 7,5 g de grains, **7,4 g sortis** |
| Balance | infusion guidée, 0,0 g au début de la capture | 0,0 g : atteint ; balance perdue 4,07 s pendant le guide |
| Dose | pesée et communiquée | 7,4 g ; ratio **2,85** |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 ml/s | 0,92 bar, 5,70 ml/s : atteint ; 9,09 s, 51,8 ml |
| Hydraulique | 5,5 à 6,3 bar·s/g ; pic sous 9,4 bar ; plateau vers 8,7 à 8,85 bar | **6,42 bar·s/g, juste au-dessus** (+2 %) ; pic 8,96 bar, plateau 8,85 ± 0,05 bar : atteint |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,3 et 6,8 bar | entre 0,61 et 0,74 s, 6,61 bar : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final | 19,0 g, 21,1 g : atteint |
| Chauffe | tasse entre +1,3 et +4,6 °C | +3,43 °C : atteint |
| Rinçage | pression maximale notée | 0,31 bar |
| Tasse | goût comparé à la référence MPB003 | **plus clair, aucune amertume** |

**Comparaison à la référence MPB003.**

| Mesure | Référence | Philos 30 |
| --- | --- | ---: |
| Résistance au plateau | 5,5 à 6,3 bar·s/g | **6,42 bar·s/g** |
| Débit en tasse depuis 8 bar | 1,4 à 1,6 g/s | 1,36 g/s |
| 8 bar après le début de l'infusion | 5,4 à 5,9 s | **4,37 s** |
| Première goutte après le début de l'infusion | −0,43 à +0,75 s | **+3,17 s** |
| 18 g après le début de l'infusion | 13,6 à 14,1 s | **16,9 s** |
| Première goutte → arrêt de la pompe | 14,42 s (8 h 16) | 14,15 s |
| Final | 20,7 à 21,3 g | 21,1 g |

**Lecture.**

- *Galette en régime, mesuré.* Une fois le café en route, la galette est
  celle de la référence : 6,42 bar·s/g (6,51 ramenés à 7,5 g), 2 à 3 %
  au-dessus de la plage, et
  14,15 s de la première goutte à l'arrêt contre 14,42 s le matin.
- *Mouillage, mesuré.* L'écart est au début : la goutte arrive 3,17 s
  après le début de l'infusion, à 4,27 bar, après 68,7 ml admis (42,2 à
  58,2 ml sur la référence). La pré-infusion finit sur son échéance, la
  pompe monte à 8 bar avec 1,4 g en tasse. Les 18 g arrivent ≈ 3 s plus
  tard, d'où une infusion plus longue (30,4 s de pompe contre 23,5 à 26,9 s).
  La galette du Philos absorbe plus d'eau ou la laisse passer plus
  tard à basse pression. **Hypothèse de David : une mouture plus
  homogène.** Le filet centré et l'absence de channelling vont dans ce
  sens : sans chemin préférentiel, l'eau doit mouiller toute la galette
  avant de sortir, la goutte arrive plus tard et à plus haute pression,
  alors que la résistance en régime ne change pas. Non testé ; le TDS de
  la prochaine infusion dira si l'extraction suit.
- *Chauffe, mesuré.* +3,43 °C en tasse, au milieu de la plage ; la
  machine partait froide (guide ouvert à 72,81 °C).
- *Goût, observé.* Plus clair et sans amertume, alors que les mesures en
  régime sont celles de la référence ; la différence porte sur le
  mouillage et le moulin, pas sur la résistance.

**Décision** (David). **Chiffre 30 et réglages inchangés.** La résistance
est à 2 ou 3 % de la référence, le goût est bon, et une seule infusion ne
dit pas encore la dispersion du Philos. La prochaine, au même chiffre, la
mesure.

**Piste gardée en tête : allonger la pré-infusion.** À 50 %, il manquait
≈ 9 ml (≈ 5 s) pour que la goutte arrive pendant la pré-infusion : elle
finit sur l'échéance de 4 s au lieu de la goutte. Une échéance portée à 9
ou 10 s ferait de nouveau finir la phase sur la goutte, vers 1,5 bar.
Monter la puissance (70 % pendant 4 s) mouillerait la galette sous plus de
pression, plus près de ce que fait déjà la montée. Sans channelling ni
défaut au goût, rien ne presse : à essayer seul, après que la dispersion
du Philos à chiffre fixe est connue, et si la goutte tardive se confirme.

| Point | Attendu (prochaine infusion, 0.5.8, Philos 30) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés (rétention ≈ 0,1 g le 18/11) |
| Balance | infusion guidée, 0,0 g au début de la capture |
| Dose | pesée et communiquée ; ratio = final / dose pesée |
| Mesures | TDS et humidité du salon relevés |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Hydraulique | 5,5 à 6,6 bar·s/g ; l'écart à 6,42 (6,51 ramenés à 7,5 g) donne la dispersion du Philos à chiffre fixe ; pic sous 9,4 bar ; plateau vers 8,7 à 8,85 bar |
| Mouillage | première goutte à noter au regard des +3,17 s et 68,7 ml ; channelling et centrage du filet notés |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,3 et 6,8 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | goût comparé à celui de 14 h 42 |

### 19 novembre, 9 h 42 — `261119-094236`

**Contexte.** **Deuxième infusion au Mazzer Philos, chiffre 30**, réglages
inchangés : écran et sensors 0.5.8, consigne à 92 °C, remplissage à
100 %, Cozy Chocolate, single espresso, porte-filtre sans fond, **7,55 g
de grains pour 7,5 g sortis du moulin** (rétention ≈ 0,05 g), cible 20 g, anticipation de 1,0 g. Infusion guidée. **Salon à
50 %, point de rosée 11,6 °C** ; extérieur à 100 %, rosée 7,6 °C. Boîtier
de l'écran à 32,7 °C et 40,7 %.

**Observé par David.** **Galette plus résistante** ; il attribue la
variabilité au **tassage**. Goût et filet non commentés.

**Routine** : guide ouvert à 88,20 °C ; rinçage de 5,1 s, 28,5 ml, 32,9 g,
pression maximale **0,17 bar**. Minimum de 81,8 °C pendant l'attente,
retour à la consigne 159,6 s après l'ouverture du guide ; porte-filtre en
place 535,4 s après la consigne ; préparation de 283,9 s. Tasse de
124,9 g. La balance lit 0,0 g au début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,25 → 0,35 bar |
| Remplissage | 8,01 s | **6,58 s, sur la pression** | **36,5 ml (5,56 ml/s)** | 0,35 → 0,87 bar |
| Pré-infusion | 14,59 s | **4,12 s, échéance** | 8,0 ml (1,95 ml/s) | 0,87 → 1,45 bar |
| Infusion | 18,71 s | 23,27 s | 30,5 ml | **9,21 bar max** |

- **Première goutte (0,3 g) à 22,40 s, à 8,08 bar**, 55,0 ml, **3,69 s
  après le début de l'infusion**, sur le même échantillon que le seuil de
  8 bar : la pré-infusion finit de nouveau sur son échéance (+3,17 s,
  4,27 bar et 68,7 ml hier à 14 h 42).
- 8 bar à 22,40 s (3,69 s après le début de l'infusion), **0,3 g en
  tasse**. Pic à 9,21 bar à 24,04 s.
- Depuis 8 bar : 19,58 s, **0,97 g/s** en tasse, 1,03 ml/s en amont.
  **19,2 g à l'arrêt de la pompe**, **20,9 g final**, 1,7 g de gouttes.
  Pompe en marche 33,91 s ; **19,58 s de la première goutte à l'arrêt**
  (14,15 s hier).
- **Plateau (24,55 à 41,83 s) : 8,93 ± 0,05 bar**, pompe à 62–69 %,
  0,97 g/s, soit **9,19 bar·s/g** à 7,5 g. Pompe à 2 468 tr/min,
  4,11 ml/s refoulés, 1,02 ml/s au Digmesa : fuite interne de 3,09 ml/s.
- **Après l'arrêt** (consigne à 0 à 41,98 s, 9,00 bar) : 8,09 bar à
  0,40 s, 7,75 bar à 0,52 s, **7,44 bar à 0,60 s**, puis **6,15 bar à
  0,71 s** et 6,71 bar à 0,88 s, chaudière fermée, qui remonte à 8,57 bar
  en fin de capture (10,0 s). Le tachymètre lit 628 tr/min à 0,52 et
  0,60 s, 0 à 0,71 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 19/11 9 h 42, Philos 30 | 4,3 s | 9,7 s | 14,8 s | 22,4 s |
  | 18/11 14 h 42, Philos 30 | 4,1 s | 7,6 s | 11,4 s | 16,9 s |
  | 18/11 8 h 16 | 1,2 s | 4,7 s | 8,2 s | 14,1 s |

**Thermique.** NTC à 92,00 °C au départ, **+0,72 °C pendant le
remplissage**, **−1,30 °C pendant la pré-infusion** (+0,51 °C hier) ;
91,86 °C au début de l'infusion, 91,82 à 95,18 °C pompe en marche, baisse
de 0,18 °C ; 92,51 °C à l'arrêt. **Tasse : 94,03 °C, +2,03 °C au-dessus
de la consigne.**

**Concentration.** DiFluid R2 : **TDS de 7,85 %** (indice 1,34695, prisme
25,2 °C, échantillon 26,8 °C). Extraction = 7,85 % × 20,9 g / 7,5 g =
**21,9 %**, ratio 2,79.

**Attendus vérifiés** (entrée du 18 novembre, 14 h 42).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés | chiffre 30 ; 7,55 g de grains, 7,5 g sortis : atteint |
| Balance | infusion guidée, 0,0 g au début de la capture | 0,0 g : atteint |
| Dose | pesée et communiquée ; ratio = final / dose pesée | 7,5 g ; ratio 2,79 |
| Mesures | TDS et humidité du salon relevés | 7,85 %, 21,9 % ; salon 50 %, rosée 11,6 °C : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,87 bar, 5,56 ml/s : atteint ; 6,58 s, 36,5 ml |
| Hydraulique | 5,5 à 6,6 bar·s/g ; pic sous 9,4 bar ; plateau vers 8,7 à 8,85 bar | **9,19 bar·s/g, hors plage (+43 % sur hier)** ; pic 9,21 bar : atteint ; **plateau 8,93 ± 0,05 bar**, au-dessus |
| Mouillage | première goutte au regard des +3,17 s et 68,7 ml ; channelling et centrage notés | +3,69 s, 8,08 bar, 55,0 ml ; filet non commenté |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,3 et 6,8 bar | entre 0,52 et 0,60 s : atteint ; **creux à 6,15 bar**, puis 6,71 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final | 19,2 g, 20,9 g : atteint |
| Chauffe | tasse entre +1,3 et +4,6 °C | +2,03 °C : atteint |
| Tasse | goût comparé à celui de 14 h 42 | non commenté |

**Dispersion du Philos à chiffre 30.**

| Mesure | 18/11 14 h 42 | 19/11 9 h 42 |
| --- | ---: | ---: |
| Résistance au plateau | 6,42 bar·s/g | **9,19 bar·s/g** |
| Débit en tasse depuis 8 bar | 1,36 g/s | **0,97 g/s** |
| Première goutte après le début de l'infusion | +3,17 s, 4,27 bar | +3,69 s, 8,08 bar |
| 18 g après le début de l'infusion | 16,9 s | **22,4 s** |
| Première goutte → arrêt de la pompe | 14,15 s | **19,58 s** |
| Pompe en marche | 30,43 s | 33,91 s |
| Final | 21,1 g | 20,9 g |
| Extraction | non mesurée | 21,9 % |

**Lecture.**

- *Résistance, mesuré.* Au même chiffre, la galette passe de 6,42 à
  9,19 bar·s/g, à 1 % près le 9,05 du 15/11 à l'ancien moulin serré de
  deux crans. L'écart entre deux infusions vaut donc à lui seul toute la
  plage de la référence et la dépasse : la dispersion du Philos à chiffre
  fixe, ou de la préparation, n'est pas petite.
- *Cause, hypothèse de David : le tassage.* Non mesuré : la capture ne
  voit pas la préparation. La dose est écartée : 7,5 g sortis du moulin,
  comme hier à 0,1 g près. **Autre piste de David : le rodage** d'un
  moulin neuf, qui peut dériver un peu les premiers jours. Le remplissage finit avec 15 ml de moins qu'hier (36,5 contre 51,8 ml),
  mais le 18/11 à 8 h 16, à l'ancien moulin et 6,29 bar·s/g, il finissait
  aussi à 36,5 ml : ce volume ne départage rien.
- *Mouillage, mesuré.* La goutte reste tardive après l'échéance de la
  pré-infusion ; cette fois elle n'arrive qu'à 8 bar. La piste
  d'allonger la pré-infusion attend toujours une dispersion connue.
- *Extraction, mesuré.* 21,9 %, le plus haut des quatre relevés au R2
  (20,9 à 21,5 % du 15 au 16/11, pour 6,7 à 9,05 bar·s/g). Un seul point
  au Philos ; il ne dit pas encore ce que la résistance fait à
  l'extraction.
- *Chauffe, mesuré.* +2,03 °C en tasse, dans la plage. La pré-infusion
  perd 1,30 °C sur une machine chaude (guide ouvert à 88,2 °C).
- *Arrêt, mesuré.* Fermeture dans la plage ; la chaudière fermée creuse à
  6,15 bar sur un échantillon avant de se stabiliser vers 6,7 bar, comme
  les jours précédents.

**Décision** (David). **Chiffre 30 gardé, tassage soigné** à la
prochaine infusion, réglages inchangés. **Si la résistance reste élevée,
passage au chiffre 31.** Le moulin est neuf : un rodage peut le faire
dériver un peu.

| Point | Attendu (prochaine infusion, 0.5.8, Philos 30, tassage soigné) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés |
| Balance | infusion guidée, 0,0 g au début de la capture |
| Dose | pesée et communiquée ; ratio = final / dose pesée |
| Mesures | TDS et humidité du salon relevés |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Hydraulique | entre 6,42 et 9,19 bar·s/g, les deux premières au Philos ; vers 6,4, le tassage soigné ramène la galette du 18/11 ; si elle reste élevée (au-dessus de la référence de 5,5 à 6,6 bar·s/g), chiffre 31 à l'infusion suivante ; pic sous 9,4 bar |
| Mouillage | première goutte au regard des +3,17 et +3,69 s ; channelling et centrage du filet notés |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | goût comparé aux deux premières au Philos |

### 19 novembre, 14 h 54 — `261119-145421`

**Contexte.** **Troisième infusion au Mazzer Philos, chiffre 30, tassage
soigné**, réglages inchangés : écran et sensors 0.5.8, consigne à 92 °C,
remplissage à 100 %, Cozy Chocolate, single espresso, porte-filtre sans
fond, **7,5 g pesés**, cible 20 g, anticipation de 1,0 g. **Pas de session
guidée dans la capture** : l'attente après le rinçage a dépassé
30 minutes sans appui. Le guide s'abandonne alors pour inactivité, au
moment même où l'économiseur d'écran s'affiche (30 minutes lui aussi). Ni
rinçage ni temps sur le groupe relevés. Pas
de TDS. Humidité du salon non relevée ; pour David, elle est la même que
le matin (50 %, rosée 11,6 °C). Boîtier de l'écran à 36,4 °C et 34,0 %.
La balance lit 0,0 g au début de la capture.

**Observé par David.** **Débit encore un peu bas.** **Goût un peu trop
« corsé », l'amertume ressort un peu.** Filet et channelling non
commentés.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,15 s | 7,90 s | — | 0,25 → 0,34 bar |
| Remplissage | 8,05 s | **7,49 s, sur la pression** | **42,2 ml (5,63 ml/s)** | 0,34 → 0,89 bar |
| Pré-infusion | 15,54 s | **4,02 s, échéance** | 7,6 ml (1,90 ml/s) | 0,89 → 1,39 bar |
| Infusion | 19,55 s | 21,52 s | 30,9 ml | **8,99 bar max** |

- **Première goutte (0,3 g) à 22,93 s, à 6,15 bar**, 59,4 ml, **3,37 s
  après le début de l'infusion** : la pré-infusion finit sur son échéance
  pour la troisième fois au Philos (+3,17 s et +3,69 s avant).
- 8 bar à 23,58 s (4,02 s après le début de l'infusion), **0,7 g en
  tasse**. Pic à 8,99 bar à 40,85 s.
- Depuis 8 bar : 17,50 s, **1,05 g/s** en tasse, 1,10 ml/s en amont.
  **19,0 g à l'arrêt de la pompe**, **20,5 g final**, 1,5 g de gouttes.
  Pompe en marche 32,90 s ; **18,15 s de la première goutte à l'arrêt**
  (19,58 s le matin, 14,15 s le 18/11).
- **Plateau (25,59 à 40,93 s) : 8,86 ± 0,07 bar**, pompe à 64–70 %,
  1,06 g/s, soit **8,34 bar·s/g** à 7,5 g. Pompe à 2 543 tr/min,
  4,24 ml/s refoulés, 1,13 ml/s au Digmesa : fuite interne de 3,11 ml/s.
- **Après l'arrêt** (consigne à 0 à 41,07 s, 8,94 bar) : 8,12 bar à
  0,36 s, **7,73 bar à 0,48 et 0,55 s**, 7,25 bar à 0,66 s, puis
  **6,57 bar à 0,85 s**, chaudière fermée, qui remonte à 6,93 bar en fin
  de capture (10,0 s). Le tachymètre lit 484 tr/min à 0,48 et 0,55 s, 0 à
  0,66 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 19/11 14 h 54, Philos 30, tassage soigné | 4,4 s | 9,4 s | 14,3 s | 20,8 s |
  | 19/11 9 h 42, Philos 30 | 4,3 s | 9,7 s | 14,8 s | 22,4 s |
  | 18/11 14 h 42, Philos 30 | 4,1 s | 7,6 s | 11,4 s | 16,9 s |

**Thermique.** NTC à 92,03 °C au départ, **+1,03 °C pendant le
remplissage**, +0,14 °C pendant la pré-infusion (−1,30 °C le matin) ;
93,64 °C au début de l'infusion, 92,50 à 96,81 °C pompe en marche, aucune
baisse ; 94,57 °C à l'arrêt. **Tasse : 95,75 °C, +3,75 °C au-dessus de la
consigne.**

**Attendus vérifiés** (entrée de 9 h 42).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés | chiffre 30 ; **une seule pesée communiquée, 7,5 g** |
| Balance | infusion guidée, 0,0 g au début de la capture | 0,0 g : atteint ; **guide abandonné après 30 min sans appui**, pas de session dans la capture |
| Dose | pesée et communiquée ; ratio = final / dose pesée | 7,5 g ; ratio 2,73 |
| Mesures | TDS et humidité du salon relevés | **non relevés** ; humidité tenue pour celle du matin |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,89 bar, 5,63 ml/s : atteint ; 7,49 s, 42,2 ml |
| Hydraulique | entre 6,42 et 9,19 bar·s/g ; vers 6,4 si le tassage soigné ramène la galette du 18/11 ; au-dessus de 6,6, chiffre 31 ensuite ; pic sous 9,4 bar | **8,34 bar·s/g : le tassage soigné ne ramène pas la galette du 18/11**, 26 % au-dessus de la référence ; pic 8,99 bar : atteint |
| Mouillage | première goutte au regard des +3,17 et +3,69 s ; channelling et centrage notés | +3,37 s, 6,15 bar, 59,4 ml ; filet non commenté |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar | entre 0,55 et 0,66 s, 6,57 bar : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final | 19,0 g, 20,5 g : atteint, aux bornes basses |
| Chauffe | tasse entre +1,3 et +4,6 °C | +3,75 °C : atteint |
| Tasse | goût comparé aux deux premières au Philos | **un peu trop corsé, amertume** (clair et sans amertume le 18/11) |

**Le Philos à chiffre 30, trois infusions.**

| Mesure | 18/11 14 h 42 | 19/11 9 h 42 | 19/11 14 h 54, tassage soigné |
| --- | ---: | ---: | ---: |
| Résistance au plateau | 6,42 bar·s/g | 9,19 bar·s/g | **8,34 bar·s/g** |
| Débit en tasse depuis 8 bar | 1,36 g/s | 0,97 g/s | 1,05 g/s |
| Première goutte après le début de l'infusion | +3,17 s, 4,27 bar | +3,69 s, 8,08 bar | +3,37 s, 6,15 bar |
| 18 g après le début de l'infusion | 16,9 s | 22,4 s | 20,8 s |
| Première goutte → arrêt de la pompe | 14,15 s | 19,58 s | 18,15 s |
| Pompe en marche | 30,43 s | 33,91 s | 32,90 s |
| Final | 21,1 g | 20,9 g | 20,5 g |
| Tasse | +3,43 °C | +2,03 °C | +3,75 °C |
| Extraction | non mesurée | 21,9 % | non mesurée |
| Goût | clair, sans amertume | non commenté | corsé, un peu amer |

**Lecture.**

- *Résistance, mesuré.* 8,34 bar·s/g, 9 % sous le matin et 30 % au-dessus
  du 18/11. Deux infusions sur trois au chiffre 30 sont entre 8,3 et
  9,2 bar·s/g ; le tassage soigné ne ramène pas la galette rapide du 18/11.
  C'est elle qui fait exception, ou le moulin a dérivé depuis (rodage) :
  trois points ne départagent pas ces deux lectures. Dans les deux cas, le
  chiffre 30 donne aujourd'hui une galette au-dessus de la référence.
- *Goût, observé et rapproché.* L'amertume va avec la résistance, comme
  au journal : 7,6 et 7,7 bar·s/g amers les 5 et 6/11 à l'ancien moulin,
  6,42 clair et sans amertume le 18/11. La chauffe ne l'explique pas :
  +3,75 °C ici, +3,43 °C le 18/11 sans amertume. Sans TDS, l'extraction
  n'est pas mesurée.
- *Mouillage, mesuré.* Troisième échéance de pré-infusion sur trois au
  Philos, goutte entre +3,2 et +3,7 s. La piste d'une pré-infusion plus
  longue reste valable, mais le réglage de la mouture passe avant.
- *Arrêt, mesuré.* Fermeture dans la plage, chaudière fermée à 6,57 bar.

**Décision** (David). **Chiffre 32 à la prochaine infusion**, réglages
inchangés. Seul réglage changé : deux chiffres d'un coup, le 31 est
sauté. Avec 8,3 à 9,2 bar·s/g au 30, revenir dans la référence de 5,5 à
6,6 bar·s/g demande 20 à 40 % de résistance en moins. L'effet d'un
chiffre du Philos n'est pas encore mesuré. Il vaudra la moitié de l'écart
entre le 32 et la moyenne de 8,8 bar·s/g des deux infusions du 19/11.

| Point | Attendu (prochaine infusion, 0.5.8, Philos 32) |
| --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | pesée et communiquée ; ratio = final / dose pesée |
| Mesures | TDS et humidité du salon relevés ; le TDS dit ce que la mouture plus grosse fait à l'extraction (21,9 % à 9,19 bar·s/g) |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Hydraulique | sous 8,34 bar·s/g ; dans la référence de 5,5 à 6,6 bar·s/g si deux chiffres valent 20 à 40 % ; sous 5,5, le 31 est le point intermédiaire ; au-dessus de 6,6, un chiffre de plus ; débit depuis 8 bar vers 1,3 à 1,6 g/s, 18 g vers 14 à 17 s ; pic sous 9,4 bar |
| Mouillage | première goutte plus tôt que +3,2 s ; noter si la pré-infusion finit sur la goutte ; channelling et centrage du filet notés |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | amertume comparée à celle de 14 h 54 ; clarté comparée au 18/11 |

### 20 novembre, 7 h 47 — `261120-074705`

**Contexte.** **Quatrième infusion au Mazzer Philos, la première au
chiffre 32**. Le 31 est sauté et rien d'autre ne change. Écran 0.5.9 (abandon du guide
après 60 minutes sans appui), sensors 0.5.8, consigne à 92 °C,
remplissage à 100 %, Cozy Chocolate, single espresso, porte-filtre sans
fond, **7,5 g sortis du moulin** (poids des grains non communiqué), cible 20 g,
anticipation de 1,0 g. Infusion guidée. **Salon à 48 %, point de rosée
11,2 °C** ; extérieur à 97 %, rosée 7,4 °C. Boîtier de l'écran à 35,0 °C
et 36,1 %.

**Observé par David.** **« Le débit semble mieux. »** **Goût
excellent : la noisette ressort, l'amertume est pratiquement
inexistante, sans que l'acidité soit trop présente** ; « très
intéressant ». Filet et channelling non commentés.

**Routine** : guide ouvert à 86,60 °C ; rinçage de 5,0 s, 28,1 ml,
28,7 g, pression maximale **0,15 bar**. Minimum de 81,58 °C pendant
l'attente, retour à la consigne 124,7 s après le rinçage, chauffe allumée
68,2 s ; porte-filtre en place 1 112,6 s après la consigne ; préparation
de 127,2 s. Tasse de 114,5 g. La balance a été perdue **18,0 s au total
pendant le guide**, avant **démarrer** ; elle lit 0,0 g au début de la
capture et rien ne manque dans les poids de l'infusion.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,26 → 0,35 bar |
| Remplissage | 8,02 s | **5,95 s, sur la pression** | **32,9 ml (5,54 ml/s)** | 0,35 → 0,93 bar |
| Pré-infusion | 13,97 s | **3,92 s, échéance** | 7,2 ml (1,84 ml/s) | 0,93 → 1,32 bar |
| Infusion | 17,89 s | 16,81 s | 31,3 ml | **8,96 bar max** |

- **Première goutte (0,3 g) à 20,79 s, à 3,63 bar**, 48,2 ml, **2,90 s
  après le début de l'infusion** : la plus précoce au Philos (+3,17 à
  +3,69 s avant), mais la pré-infusion finit encore sur son échéance.
- 8 bar à 22,42 s (4,53 s après le début de l'infusion), **2,0 g en
  tasse**. Pic à 8,96 bar à 34,12 s.
- Depuis 8 bar : 12,28 s, **1,38 g/s** en tasse, 1,44 ml/s en amont.
  **19,0 g à l'arrêt de la pompe**, **21,2 g final**, **2,2 g de
  gouttes** (1,5 g la veille à 14 h 54). Pompe en marche 26,61 s ;
  **13,91 s de la première goutte à l'arrêt** (18,15 s la veille).
- **Plateau (24,43 à 34,49 s) : 8,81 ± 0,08 bar**, pompe à 69–73 %,
  1,42 g/s, soit **6,20 bar·s/g** à 7,5 g. Pompe à 2 725 tr/min,
  4,54 ml/s refoulés, 1,44 ml/s au Digmesa : fuite interne de 3,11 ml/s,
  la même que la veille.
- **Après l'arrêt** (consigne à 0 à 34,70 s, 8,84 bar) : 8,10 bar à
  0,40 s, 7,67 bar à 0,52 s, **7,29 bar à 0,59 s**, puis **6,50 bar à
  0,70 s**, chaudière fermée, qui remonte à 8,36 bar en fin de capture
  (10,1 s). Le tachymètre lit 374 tr/min à 0,52 et 0,59 s, 0 à 0,70 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |
  | 19/11 14 h 54, Philos 30, tassage soigné | 4,4 s | 9,4 s | 14,3 s | 20,8 s |
  | 19/11 9 h 42, Philos 30 | 4,3 s | 9,7 s | 14,8 s | 22,4 s |
  | 18/11 14 h 42, Philos 30 | 4,1 s | 7,6 s | 11,4 s | 16,9 s |

**Thermique.** NTC à 92,09 °C au départ, **+1,09 °C pendant le
remplissage**, −0,95 °C pendant la pré-infusion ; 92,60 °C au début de
l'infusion, 92,47 à 94,58 °C pompe en marche, aucune baisse ; 93,04 °C à
l'arrêt. **Tasse : 93,95 °C, +1,95 °C au-dessus de la consigne.**

**Concentration.** DiFluid R2 : **TDS de 7,47 %** (indice 1,34626, prisme
26,0 °C, échantillon 28,7 °C). Extraction = 7,47 % × 21,2 g / 7,5 g =
**21,1 %**, ratio 2,83.

**Attendus vérifiés** (entrée du 19 novembre, 14 h 54).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés | chiffre 32 ; 7,5 g sortis du moulin ; **grains non communiqués** |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter | 0,0 g : atteint ; session guidée |
| Dose | pesée et communiquée ; ratio = final / dose pesée | 7,5 g sortis du moulin ; ratio 2,83 |
| Mesures | TDS et humidité du salon relevés | 7,47 %, 21,1 % ; salon 48 %, rosée 11,2 °C : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,93 bar, 5,54 ml/s : atteint ; 5,95 s, 32,9 ml |
| Hydraulique | sous 8,34 bar·s/g ; dans la référence de 5,5 à 6,6 bar·s/g si deux chiffres valent 20 à 40 % ; débit depuis 8 bar vers 1,3 à 1,6 g/s, 18 g vers 14 à 17 s ; pic sous 9,4 bar | **6,20 bar·s/g : dans la référence**, 29 % sous la moyenne de 8,77 du 19/11 ; 1,38 g/s, 18 g à 16,2 s, pic 8,96 bar : atteint |
| Mouillage | première goutte plus tôt que +3,2 s ; noter si la pré-infusion finit sur la goutte ; channelling et centrage notés | +2,90 s, 3,63 bar, 48,2 ml : atteint ; **pré-infusion finie sur l'échéance**, goutte 2,9 s plus tard ; filet non commenté |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar | entre 0,59 et 0,70 s, 6,50 bar : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final | 19,0 g, 21,2 g : atteint |
| Chauffe | tasse entre +1,3 et +4,6 °C | +1,95 °C : atteint |
| Tasse | amertume comparée à celle de 14 h 54 ; clarté comparée au 18/11 | **amertume pratiquement inexistante** (un peu amer à 14 h 54) ; noisette, acidité contenue ; « excellent » |

**Le Philos aux chiffres 30 et 32.**

| Mesure | 18/11 14 h 42, 30 | 19/11 9 h 42, 30 | 19/11 14 h 54, 30 | 20/11 7 h 47, **32** |
| --- | ---: | ---: | ---: | ---: |
| Résistance au plateau | 6,42 bar·s/g | 9,19 bar·s/g | 8,34 bar·s/g | **6,20 bar·s/g** |
| Débit en tasse depuis 8 bar | 1,36 g/s | 0,97 g/s | 1,05 g/s | 1,38 g/s |
| Première goutte après le début de l'infusion | +3,17 s, 4,27 bar | +3,69 s, 8,08 bar | +3,37 s, 6,15 bar | +2,90 s, 3,63 bar |
| 18 g après le début de l'infusion | 16,9 s | 22,4 s | 20,8 s | 16,2 s |
| Première goutte → arrêt de la pompe | 14,15 s | 19,58 s | 18,15 s | 13,91 s |
| Pompe en marche | 30,43 s | 33,91 s | 32,90 s | 26,61 s |
| Final | 21,1 g | 20,9 g | 20,5 g | 21,2 g |
| Tasse | +3,43 °C | +2,03 °C | +3,75 °C | +1,95 °C |
| Extraction | non mesurée | 21,9 % | non mesurée | **21,1 %** |
| Goût | clair, sans amertume | non commenté | corsé, un peu amer | **excellent, noisette, sans amertume** |

**Lecture.**

- *Résistance, mesuré.* 6,20 bar·s/g au chiffre 32, 29 % sous la moyenne
  de 8,77 bar·s/g des deux infusions du 19/11. La galette revient dans la
  référence, au niveau du 18/11 (6,42 au chiffre 30). Si l'on attribue
  l'écart aux deux chiffres, un chiffre vaut ≈ 1,3 bar·s/g, soit environ
  16 %. Ce n'est qu'un point au 32, face à un écart de 6,42 à 9,19 bar·s/g
  au 30 : l'effet d'un chiffre n'est pas encore séparé de la dispersion.
- *Goût, observé et rapproché.* Sans amertume à 6,20 bar·s/g, comme le
  18/11 à 6,42 ; un peu amer à 8,34. Le lien entre amertume et résistance
  tient sur les quatre infusions au Philos. La chauffe la plus basse des
  quatre (+1,95 °C) va dans le même sens, sans être séparable de la
  mouture.
- *Extraction, mesuré.* 21,1 % contre 21,9 % au chiffre 30 et
  9,19 bar·s/g : la mouture plus grosse extrait 0,8 point de moins. Les
  deux valeurs restent dans les 20,9 à 21,9 % des relevés au R2 depuis le
  15/11 ; l'amertume du 19/11 ne vient donc pas d'une extraction très au-delà
  des autres.
- *Mouillage, mesuré.* Goutte la plus précoce au Philos, à 3,63 bar. La
  pré-infusion finit pourtant sur son échéance pour la quatrième fois.
- *Rendement, mesuré.* 2,2 g de gouttes après l'arrêt avec le débit plus
  rapide (1,5 g la veille) : final à 21,2 g pour une cible de 20 g,
  toujours dans la plage de 20,5 à 21,6 g.
- *Arrêt, mesuré.* Fermeture dans la plage, chaudière fermée à 6,50 bar,
  qui remonte à 8,36 bar comme avant le 19/11 après-midi (6,93 bar
  ce jour-là).

**Décision** (David). **Chiffre 32 gardé** à la prochaine infusion,
réglages inchangés. La deuxième infusion au 32 donne la dispersion à ce
chiffre. Au 30, deux infusions préparées de la même façon ont donné 6,42
et 9,19 bar·s/g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.10, cible débit « aucune », Philos 32) |
| --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | pesée à la sortie du moulin et communiquée ; ratio = final / dose |
| Mesures | TDS et humidité du salon relevés ; extraction au regard des 21,1 % du 32 et des 21,9 % du 30 |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Hydraulique | dans la référence de 5,5 à 6,6 bar·s/g si la galette se répète ; l'écart avec 6,20 bar·s/g est la dispersion au chiffre 32, à comparer aux 6,42 à 9,19 du 30 ; débit depuis 8 bar vers 1,3 à 1,5 g/s, 18 g vers 15 à 17 s ; pic sous 9,4 bar |
| Mouillage | première goutte au regard des +2,90 s ; noter si la pré-infusion finit sur la goutte ; channelling et centrage du filet notés |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final ; gouttes au regard des 2,2 g |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | goût comparé à celui du 20/11 7 h 47 (noisette, sans amertume) |

### 20 novembre, 14 h 02 — `261120-140212`

**Contexte.** **Deuxième infusion au Mazzer Philos chiffre 32, la première
en écran et sensors 0.5.10**, cible débit « aucune » : la pression seule
règle l'infusion, consigne à 9,0 bar. Consigne à 92 °C, remplissage à
100 %, Cozy Chocolate, single espresso, porte-filtre sans fond, **7,4 g
pesés** (0,1 g de moins que le matin ; grains non communiqués), cible
20 g, anticipation de 1,0 g. Infusion guidée. Humidité du salon non
communiquée. Boîtier de l'écran à 36,2 °C et 35,1 %.

**Observé par David.** **La pression de consigne n'a pas été atteinte.**
Débit plus élevé, que la dose de 7,4 g pourrait expliquer. **Goût
bon.** Filet et channelling non communiqués.

**Routine** : guide ouvert à 90,33 °C ; rinçage de 5,0 s, 28,1 ml,
31,1 g, pression maximale **0,24 bar**. Minimum de 84,22 °C pendant
l'attente, retour à la consigne 76,9 s après le rinçage, chauffe allumée
40,9 s ; porte-filtre en place 653,8 s après la consigne ; préparation
de 132,8 s. Tasse de 125,3 g. La balance a été perdue **10,5 s au total
pendant le guide**, avant **démarrer** ; elle lit 0,0 g au début de la
capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,11 s | — | 0,25 → 0,34 bar |
| Remplissage | 8,11 s | **7,05 s, sur la pression** | **39,8 ml (5,64 ml/s)** | 0,34 → 0,90 bar |
| Pré-infusion | 15,16 s | **4,03 s, échéance** | 7,6 ml (1,89 ml/s) | 0,90 → 1,24 bar |
| Infusion | 19,19 s | 12,05 s | 32,9 ml | **8,75 bar max** |

- **Première goutte (0,3 g) à 21,22 s, à 2,06 bar**, 52,6 ml, **2,03 s
  après le début de l'infusion** : la plus précoce au Philos (+2,90 s le
  matin). La pré-infusion finit sur son échéance pour la cinquième fois.
- 8 bar à 25,83 s (6,64 s après le début de l'infusion), **7,9 g en
  tasse**. Maximum à 8,75 bar, atteint à l'arrêt de la pompe.
- Depuis 8 bar : 5,41 s, **2,11 g/s** en tasse, 2,23 ml/s en amont.
  **19,3 g à l'arrêt de la pompe**, **21,7 g final**, **2,4 g de
  gouttes**. Pompe en marche 23,13 s ; **10,02 s de la première goutte à
  l'arrêt** (13,91 s le matin).
- **Pas de plateau** : de 27,85 à 31,10 s, 8,60 ± 0,09 bar, la pression
  monte encore de 8,44 à 8,71 bar. Pompe à 78–79 %, 2,12 g/s, soit
  **4,05 bar·s/g** (≈ 4,10 ramené à 7,5 g). Pompe à 3 177 tr/min,
  5,30 ml/s refoulés, 2,10 ml/s au Digmesa : fuite interne de 3,19 ml/s
  (3,11 le matin).
- **Consigne non atteinte, pompe non saturée.** La rampe touche 100 % à
  21,60 s ; le PI prend la main à 6 bar (23,72 s) et le terme dérivé
  ramène la commande à 83–84 % à 7,3 bar. De 8,0 bar (25,83 s) à l'arrêt,
  la commande reste à 78–81 % sous un écart de 1,0 à 0,25 bar : avec
  Kp = 15 %/bar et Ki = 3 %/(bar·s), l'intégrale rattrape l'écart en
  ≈ 5 s (Kp / Ki), et la hausse de I compense la baisse de P. La pompe
  avait encore 21 points de marge. Les plateaux précédents restaient
  eux aussi sous la consigne (8,81 à 8,93 bar depuis le 18/11) ; une
  infusion de 12 s laisse l'écart à 0,25 bar à l'arrêt.
- **Après l'arrêt** (consigne à 0 à 31,24 s, 8,75 bar) : 8,72 bar à
  0,23 s, 7,40 bar à 0,41 s, **6,50 bar à 0,53 s**, chaudière fermée,
  qui remonte à **9,46 bar** en fin de capture (10,1 s ; 8,36 bar le
  matin). Le tachymètre lit 1 047 tr/min à 0,41 et 0,53 s, 0 à 0,60 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 20/11 14 h 02, Philos 32, 7,4 g | 3,2 s | 5,3 s | 7,7 s | 11,6 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |
  | 19/11 14 h 54, Philos 30, tassage soigné | 4,4 s | 9,4 s | 14,3 s | 20,8 s |
  | 18/11 14 h 42, Philos 30 | 4,1 s | 7,6 s | 11,4 s | 16,9 s |

**Thermique.** NTC à 91,96 °C au départ, **+1,31 °C pendant le
remplissage**, −0,08 °C pendant la pré-infusion ; 93,72 °C au début de
l'infusion, 92,49 à 95,28 °C pompe en marche, aucune baisse ; 94,25 °C à
l'arrêt. **Tasse : 94,83 °C, +2,83 °C au-dessus de la consigne.**

**Concentration.** Non mesurée. Ratio 21,7 g / 7,4 g = 2,93.

**Attendus vérifiés** (entrée du 20 novembre, 7 h 47).

| Point | Attendu | Mesure |
| --- | --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés | chiffre 32 ; 7,4 g ; **grains non communiqués** |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter | 0,0 g : atteint ; session guidée |
| Dose | pesée à la sortie du moulin et communiquée ; ratio = final / dose | 7,4 g ; ratio 2,93 |
| Mesures | TDS et humidité du salon relevés | **pas de TDS** ; humidité non communiquée |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,90 bar, 5,64 ml/s : atteint ; 7,05 s, 39,8 ml |
| Hydraulique | dans la référence de 5,5 à 6,6 bar·s/g si la galette se répète ; débit depuis 8 bar vers 1,3 à 1,5 g/s, 18 g vers 15 à 17 s ; pic sous 9,4 bar | **4,05 bar·s/g : sous la référence**, 35 % sous les 6,20 du matin ; **2,11 g/s, 18 g à 11,6 s : non atteint** ; pic 8,75 bar |
| Mouillage | première goutte au regard des +2,90 s ; pré-infusion finie sur la goutte ou non | +2,03 s, 2,06 bar, 52,6 ml ; **pré-infusion finie sur l'échéance** |
| Arrêt | fermeture entre 0,4 et 0,75 s ; chaudière fermée entre 6,1 et 6,8 bar | entre 0,41 et 0,53 s, 6,50 bar : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final ; gouttes au regard des 2,2 g | 19,3 g : atteint ; **21,7 g, 0,1 g au-dessus** ; 2,4 g de gouttes |
| Chauffe | tasse entre +1,3 et +4,6 °C | +2,83 °C : atteint |
| Tasse | goût comparé à celui du 20/11 7 h 47 | bon |

**Lecture.**

- *Dose, calculé.* 7,4 g au lieu de 7,5 g, c'est 1,3 % de café en moins ;
  la résistance baisse de 35 %. Même en comptant l'espace de tête un peu
  plus grand, la dose n'explique qu'une petite part de l'écart. Au
  chiffre 30, deux infusions à 7,5 g préparées de la même façon ont donné
  6,42 et 9,19 bar·s/g (43 %) : l'écart du jour tient dans cette
  dispersion. Le chiffre 32 donne donc 4,05 et 6,20 bar·s/g sur deux
  points.
- *Pression, mesuré.* La consigne n'est pas atteinte faute d'intégrale,
  pas faute de pompe. Le défaut existe à chaque infusion (8,81 à
  8,93 bar au plateau) ; il se voit ici parce que l'infusion est courte et
  que la galette ouverte laisse la pression à 8,0 bar 6,6 s après le
  début de l'infusion (4,5 s le matin).
- *Arrêt et chaudière, mesuré.* Fermeture plus précoce que le matin,
  dans la plage. La remontée à 9,46 bar chaudière fermée suit une NTC
  plus chaude à l'arrêt (94,25 contre 93,04 °C).

### 20 novembre, 14 h 27 — `261120-142711`

**Contexte.** **Troisième infusion au Philos 32, la première avec une
cible débit** : **1,25 g/s** après la première goutte, en cascade sur le
PI de pression, plafond à 9,0 bar. Rien d'autre ne change depuis 14 h 02 :
écran et sensors 0.5.10, consigne à 92 °C, remplissage à 100 %, Cozy
Chocolate, single espresso, porte-filtre sans fond, **7,5 g de grains à
l'entrée du moulin**, dose sortie non pesée, cible 20 g, anticipation de
1,0 g. **Pas de session guidée dans la capture.** Humidité du salon non
communiquée. Boîtier de l'écran à 38,1 °C et 33,5 %.

**Observé par David.** **Un peu plus acide** que l'infusion de 14 h 02.
Filet et channelling non communiqués.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,14 s | 7,90 s | — | 0,17 → 0,33 bar |
| Remplissage | 8,05 s | **6,80 s, sur la pression** | **37,8 ml (5,55 ml/s)** | 0,33 → 0,84 bar |
| Pré-infusion | 14,85 s | **4,01 s, échéance** | 8,0 ml (2,00 ml/s) | 0,84 → 1,29 bar |
| Infusion | 18,86 s | 13,80 s | 28,5 ml | **7,71 bar max** |

- **Première goutte (0,3 g) à 21,38 s, à 2,76 bar**, 52,2 ml, **2,52 s
  après le début de l'infusion**, pendant la rampe. La régulation du
  débit part de là ; la pré-infusion finit sur son échéance pour la
  sixième fois.
- **8 bar jamais atteints.** La consigne de pression descend dès la
  goutte (9,0 → 7,5 bar en 0,6 s), remonte à 8,3 bar pendant la montée,
  puis baisse sans arrêt jusqu'à 3,0 bar à l'arrêt. Maximum de 7,71 bar
  à 24,50 s.
- **Débit en tasse de 1,68 g/s de 25,9 s à l'arrêt**, 1,4 à 2,0 g/s
  seconde par seconde : **la cible de 1,25 g/s n'est jamais atteinte**.
  1,2 à 1,6 ml/s au Digmesa.
- **La galette s'ouvre pendant l'infusion** : pression / débit en tasse
  de ≈ 3,6 bar·s/g à 25 s, ≈ 3,1 à 27 s, ≈ 2,2 de 29 à 32 s. Pas de
  plateau, donc pas de résistance au sens des entrées précédentes.
- **19,3 g à l'arrêt de la pompe**, **21,2 g final** (21,3 g au R2),
  **2,0 g de gouttes**. Pompe en marche 24,49 s ; **11,28 s de la
  première goutte à l'arrêt**.
- **Suivi de la consigne par le PI de pression** : de 25 s à l'arrêt, la
  pression reste **0,1 à 0,25 bar au-dessus** d'une consigne qui
  descend à ≈ 0,4 bar/s, pompe de 71 à 62 %.
- **Retard de la boucle de débit.** La consigne suit la pression voulue
  (pression mesurée × 1,25 / débit mesuré) avec une constante de temps
  de 2 s, et le débit se lit sur une fenêtre de 2 s. En fin d'infusion,
  la consigne baisse de 0,4 bar/s : elle reste donc ≈ 0,8 bar au-dessus de
  la pression voulue (≈ 2,6 bar pour 3,4 bar de consigne à 31 s). Ce
  retard est quatre fois plus grand que celui du PI de pression.
- **Après l'arrêt** (consigne à 0 à 32,66 s, 3,27 bar) : 2,88 bar à
  0,38 s, **2,44 bar à 0,76 s**, chaudière fermée, qui remonte à 2,87 bar
  en fin de capture. Tachymètre à 0 à 0,69 s. La plage de 6,1 à 6,8 bar
  vaut pour un arrêt à 8,8 bar et ne s'applique pas ici.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 20/11 14 h 27, Philos 32, cible 1,25 g/s | 3,3 s | 5,6 s | 8,4 s | 13,1 s |
  | 20/11 14 h 02, Philos 32, 7,4 g | 3,2 s | 5,3 s | 7,7 s | 11,6 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,97 °C au départ, **+0,87 °C pendant le
remplissage**, −0,74 °C pendant la pré-infusion ; 92,49 °C au début de
l'infusion, 92,39 à 94,44 °C pompe en marche, aucune baisse ; 93,61 °C à
l'arrêt. **Tasse : 93,98 °C, +1,98 °C au-dessus de la consigne.**

**Concentration.** DiFluid R2 : **TDS de 7,55 %** (indice 1,34640, prisme
27,3 °C, échantillon 27,5 °C). Extraction = 7,55 % × 21,3 g / 7,5 g =
**21,4 %**, calculée sur les grains à l'entrée du moulin (dose sortie
non pesée), ratio 2,84.

**Lecture.**

- *Débit, mesuré.* La cascade fait baisser la pression de 7,7 à 3,3 bar
  sans ramener le débit à 1,25 g/s : la galette s'ouvre plus vite que la
  consigne ne la suit. Ralentir de 1,68 à 1,25 g/s aurait demandé une
  consigne d'environ 3 bar dès 29 s (≈ 2,3 bar·s/g × 1,25 g/s).
- *PI de pression, mesuré.* L'écart à la consigne ne dépasse pas
  0,25 bar en suivi. Dans la cascade, la boucle extérieure le compense
  puisqu'elle mesure le débit. Le retard qui compte est celui de la
  boucle de débit (τ = 2 s et fenêtre de 2 s), ≈ 0,8 bar.
- *Extraction et goût, mesuré et observé.* 21,4 % contre 21,1 % à 7 h 47
  au même chiffre. Un peu plus acide à pression basse (3 à 6 bar sur la
  moitié de l'infusion) que l'infusion de 14 h 02 (8,0 à 8,75 bar), pour
  un débit plus lent (1,68 contre 2,11 g/s) ; une seule infusion ne
  permet pas de séparer la pression de la galette.

**North star** (David). **L'infusion du 20/11 à 7 h 47 est la meilleure au
goût** : Philos 32, 7,5 g, pression seule à 9 bar, plateau à 8,81 bar,
6,20 bar·s/g, 1,38 g/s depuis 8 bar, 18 g à 16,2 s, 21,2 g final, tasse à
+1,95 °C, extraction 21,1 % ; noisette, sans amertume, acidité contenue.
Les infusions suivantes se comparent à elle.

**Lecture de David.** La régulation à la pression est l'idéal quand le
tassage et le moulin sont réguliers ; la régulation au débit sert à masquer
la dispersion de la galette. Les trois infusions au 32 vont dans ce sens :
6,20 puis 4,05 bar·s/g à préparation égale, et la cascade qui ramène une
galette ouverte vers le débit de 7 h 47 en baissant la pression.

**Décision** (David). **Écran 0.5.11** : boucle de débit plus réactive,
fenêtre de débit en tasse de 1,5 s au lieu de 2 s, et anticipation de la
pente de la pression voulue (filtre du second ordre, τ 2 s, τ_pente 6 s).
Le Ki du PI de pression ne change pas. Sensors 0.5.11 : version seule.
En simulation, à 1,25 g/s, le débit de 14 h 27 passe de 1,81 à 1,47 g/s
(1,68 g/s mesuré en 0.5.10) ; en contrepartie, sur un échelon à la goutte,
la consigne descend jusqu'à 0,5 bar sous la pression voulue avant de la
rejoindre.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, cible débit 1,25 g/s, Philos 32) |
| --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | pesée à la sortie du moulin et communiquée ; ratio = final / dose |
| Mesures | TDS et humidité du salon relevés ; extraction au regard des 21,1 % de 7 h 47 et des 21,4 % de 14 h 27 |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Débit | de la goutte + 4 s à l'arrêt, **1,1 à 1,45 g/s** en tasse ; plus près de 1,25 g/s que les 1,68 g/s de 14 h 27 sur une galette aussi ouverte |
| Consigne | descend dès la goutte ; si elle passe sous la pression finale puis remonte, creux de 0,5 bar au plus ; jamais au-dessus de 9,0 bar |
| Pression | pas d'oscillation entretenue ; pompe sans battement au-delà de ± 5 points sur 1 s ; pic sous 9,4 bar |
| Mouillage | première goutte au regard des +2,0 à +2,9 s ; pré-infusion finie sur la goutte ou non |
| Arrêt | fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,6 g final |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | goût comparé à la north star (20/11 7 h 47) et à l'acidité de 14 h 27 |

### 21 novembre, 10 h 28 — `261121-102803`

**Contexte.** **Première infusion en écran et sensors 0.5.11**, cible
débit **1,25 g/s** en cascade sur le PI de pression, plafond à 9,0 bar.
Philos 32, consigne à 92 °C, remplissage à 100 %, Cozy Chocolate, single
espresso, porte-filtre sans fond, **7,5 g de grains à l'entrée et 7,5 g
sortis du moulin**, cible 20 g, anticipation de 1,0 g. Tassage correct.
Infusion guidée. Humidité du salon non relevée. Boîtier de l'écran à
35,1 °C et 36,6 %.

**Observé par David.** **Fin d'infusion à basse pression, et une
résistance affichée très faible** pour un tassage correct. **Goût un peu
acide, mais bon.** Filet et channelling non communiqués.

**Routine** : guide ouvert à 89,65 °C ; rinçage de 5,0 s, 28,5 ml,
28,9 g, pression maximale **0,14 bar**. Minimum de 81,02 °C pendant
l'attente, retour à la consigne 149,6 s après le rinçage, chauffe allumée
74,4 s ; porte-filtre retiré 1 166,9 s après la consigne ; préparation
de 125,1 s. Tasse de 132,7 g. Balance jamais perdue ; elle lit 0,1 g au
début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,08 s | — | 0,25 → 0,33 bar |
| Remplissage | 8,08 s | **7,00 s, sur la pression** | **39,8 ml (5,68 ml/s)** | 0,33 → 0,87 bar |
| Pré-infusion | 15,09 s | **4,08 s, échéance** | 8,4 ml (2,07 ml/s) | 0,87 → 1,20 bar |
| Infusion | 19,17 s | 16,26 s | 26,9 ml | **8,63 bar max** |

- **Première goutte (0,3 g) à 21,87 s, à 3,67 bar**, 55,8 ml, **2,70 s
  après le début de l'infusion**, pendant la rampe. La pré-infusion finit
  sur son échéance pour la septième fois.
- 8 bar à 23,18 s (4,01 s après le début de l'infusion), 2,1 g en tasse ;
  maximum à 8,63 bar à 23,47 s.
- **Consigne** : 9,0 bar jusqu'à 23,47 s, 1,6 s après la goutte, puis
  6,89 bar à 25,18 s, **rebond à 7,38 bar à 26,19 s** (0,5 bar), et
  baisse continue jusqu'à **2,66 bar à l'arrêt**, à ≈ 0,4 bar/s.
- **Débit en tasse de 1,39 g/s de 8 bar à l'arrêt** (12,25 s), 1,25 ml/s
  en amont : plus près de la cible que les 1,68 g/s de 14 h 27.
- **Suivi de la consigne** : pendant le rebond, la pompe passe de 66 à
  72 % puis redescend à 62 %, sans oscillation entretenue. De 26,7 s à
  l'arrêt, la pression reste **0,1 à 0,45 bar au-dessus** de la consigne
  qui descend, pompe de 64 à 56 %.
- **Plateau de l'écran** (de 25,18 à 35,24 s) : 5,15 ± 1,24 bar, 1,40 g/s,
  soit **3,67 bar·s/g**, une moyenne prise pendant que la pression baisse
  de 6,9 à 3,0 bar. Pompe à 2 569 tr/min, 4,28 ml/s refoulés, 1,24 ml/s
  au Digmesa : fuite interne de 3,04 ml/s.
- **Pression / débit en tasse au fil de l'infusion** (débit sur ± 0,75 s),
  depuis le début de l'infusion :

  | Infusion | 5 s | 8 s | 11 s | 14 s | 15,5 s |
  | --- | ---: | ---: | ---: | ---: | ---: |
  | 21/11 10 h 28, cible 1,25 g/s | 8,2 bar, **5,5** | 6,6 bar, 4,5 | 5,6 bar, 4,0 | 4,1 bar, 2,5 | 3,3 bar, 2,4 |
  | 20/11 14 h 27, cible 1,25 g/s | 7,4 bar, 3,9 | 5,7 bar, 3,1 | 4,0 bar, 2,7 | — | — |
  | 20/11 14 h 02, pression seule | 7,1 bar, 3,6 | 8,4 bar, 4,1 | 8,7 bar, 3,8 | — | — |
  | 20/11 7 h 47, pression seule | 8,4 bar, 6,7 | 8,7 bar, 6,4 | 8,8 bar, 5,9 | 8,8 bar, 6,0 | 8,9 bar, 6,0 |

- **Débit en tasse et Digmesa** : quand la pression baisse, le débit en
  tasse dépasse le Digmesa de 0,1 à 0,4 g/s (1,26 à 1,64 g/s contre 1,20
  à 1,33 ml/s de 9,5 à 15,5 s). À 7 h 47, à pression constante, les deux
  concordent (1,48 g/s contre 1,51 ml/s à 15,5 s).
- **19,1 g à l'arrêt de la pompe**, **20,7 g final**, **1,6 g de
  gouttes**, ratio 2,76. Pompe en marche 27,34 s ; **13,56 s de la
  première goutte à l'arrêt**.
- **Après l'arrêt** (consigne à 0 à 35,43 s, 3,00 bar) : 2,41 bar à
  0,47 s, **2,26 bar à 0,67 s**, chaudière fermée, qui remonte à 2,64 bar
  en fin de capture. Tachymètre à 0 à 0,60 s.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | 21/11 10 h 28, Philos 32, cible 1,25 g/s | 3,5 s | 6,4 s | 10,0 s | 15,5 s |
  | 20/11 14 h 27, Philos 32, cible 1,25 g/s | 3,3 s | 5,6 s | 8,4 s | 13,1 s |
  | 20/11 14 h 02, Philos 32, 7,4 g | 3,2 s | 5,3 s | 7,7 s | 11,6 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,11 °C au départ, **+1,07 °C pendant le
remplissage**, −0,24 °C pendant la pré-infusion ; 93,43 °C au début de
l'infusion, 92,59 à 95,01 °C pompe en marche, aucune baisse ; 93,81 °C à
l'arrêt. **Tasse : 94,51 °C, +2,51 °C au-dessus de la consigne.**

**Concentration.** Pas de TDS.

**Lecture.**

- *Galette au départ, mesuré.* À 8,2 bar, 5 s après le début de
  l'infusion, pression / débit vaut 5,5 bar·s/g : entre 7 h 47 (6,7) et
  les deux infusions ouvertes d'hier (3,6 et 3,9). La galette n'était pas
  très faible.
- *Résistance du plateau, déduit.* La cascade divise la pression par 2,5
  (8,2 → 3,3 bar) pour un débit en tasse presque constant (1,3 à
  1,5 g/s) ; pression / débit tombe de 5,5 à 2,4. À pression constante,
  la galette de 7 h 47 ne perdait que 10 % sur la même durée (6,7 → 6,0).
  Le chiffre de 3,67 suit donc la pression imposée par la régulation, et
  ne se compare pas aux résistances prises en pression seule.
- *Pourquoi la consigne descend si bas, hypothèses.* (1) Le débit dépend
  peu de la pression dans cette plage ; la règle pression × 1,25 / débit
  le suppose proportionnel, corrige trop peu à chaque pas et continue de
  descendre. (2) Une pression qui baisse libère du volume stocké dans le
  circuit ; il arrive en tasse sans passer au Digmesa, et la boucle, qui
  lit le débit en tasse, le prend pour un débit trop élevé. Une seule
  infusion ne permet pas de les départager.
- *0.5.11 par rapport à l'attendu, mesuré.* Débit de 1,39 g/s, dans la
  fourchette de 1,1 à 1,45 ; rebond de la consigne de 0,5 bar, à la
  limite ; consigne jamais au-dessus de 9,0 bar ; pic à 8,63 bar ; arrêt
  en 0,6 s ; 19,1 et 20,7 g ; tasse à +2,51 °C. La consigne ne descend
  qu'1,6 s après la goutte, et non dès la goutte.
- *Goût, observé.* Un peu acide, mais bon, comme à 14 h 27 où la
  pression avait aussi fini vers 3 bar.

**Décision** (David). **La prochaine infusion se fait en pression seule**
(cible débit « aucune », 9,0 bar), à préparation égale, pour voir si la
faible résistance vient de la régulation au débit. Rien ne change dans le
firmware.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, pression seule à 9,0 bar, Philos 32) |
| --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | 7,5 g ; ratio = final / dose |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Mouillage | première goutte au regard des +2,0 à +2,9 s |
| Pression | plateau de 8,6 à 8,9 bar, sous la consigne comme depuis le 18/11 ; pic sous 9,4 bar |
| Résistance | **pression / débit de 5 à 6,5 bar·s/g de 8 bar à l'arrêt, baisse de 15 % au plus** : la faible valeur du matin venait alors de la régulation. Sous 4,5 bar·s/g, c'est la galette |
| Débit | 1,35 à 1,8 g/s depuis 8 bar ; débit en tasse et Digmesa à 0,1 g/s près |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 11,6 et 16,2 s |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Tasse | acidité comparée à ce matin et à 14 h 27, goût à la north star (20/11 7 h 47) |

### 22 novembre, 9 h 26 — `261122-093118`

**Contexte.** **Première infusion en pression seule en 0.5.11** (cible
débit « aucune », remise à 0 par `config restore` pendant que le guide
était ouvert), 9,0 bar. Consigne à 92 °C, remplissage à 100 %, Cozy
Chocolate, single espresso, porte-filtre sans fond, **7,5 g de grains à
l'entrée et 7,4 g sortis du moulin**, cible 20 g, anticipation de 1,0 g.
Philos au chiffre 32. **Tassage pas idéal** selon David.
Infusion guidée. Salon à 51 %, point de rosée 11,9 °C ; extérieur à
100 %, point de rosée 6,3 °C. Boîtier de l'écran à 32,5 °C et 41,9 %.

**Observé par David.** **Channelling.** **Goût pas mauvais, légère
amertume, assez faible.**

**Routine** : guide ouvert à 90,09 °C ; rinçage de 5,0 s, 27,7 ml,
33,6 g, pression maximale **0,17 bar**. Minimum de 83,57 °C pendant
l'attente. Tasse de 132,7 g. Balance à 0,0 g au début de la capture. La
session note la balance perdue à 18,69 s, au début de l'infusion, mais le
poids reste valide sur toute la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,25 → 0,35 bar |
| Remplissage | 8,00 s | **6,68 s, sur la pression** | **37,3 ml (5,59 ml/s)** | 0,35 → 0,91 bar |
| Pré-infusion | 14,68 s | **4,02 s, échéance** | 7,6 ml (1,90 ml/s) | 0,91 → 1,36 bar |
| Infusion | 18,70 s | 12,41 s | 31,3 ml | **8,80 bar max** |

- **Première goutte (0,3 g) à 20,46 s, à 1,96 bar**, 49,0 ml, **1,77 s
  après le début de l'infusion** : la plus précoce depuis le Philos
  (2,03 s le 20/11 à 14 h 02, 2,90 s à 7 h 47).
- 8 bar à 24,40 s (5,70 s après le début de l'infusion), **5,9 g déjà en
  tasse** ; maximum à 8,78 bar à 30,91 s, juste avant l'arrêt.
- **Débit en tasse de 2,07 g/s de 8 bar à l'arrêt** (6,70 s), 2,04 ml/s
  en amont.
- **Plateau** (de 26,47 à 30,91 s) : 8,66 ± 0,09 bar, 1,89 g/s, 1,99 ml/s
  au Digmesa, soit **4,58 bar·s/g** (≈ 4,64 ramené à 7,5 g). Pompe à 76 à
  77 %, 3 059 tr/min, 5,10 ml/s refoulés : fuite interne de 3,11 ml/s.
- **19,8 g à l'arrêt de la pompe**, **21,9 g final**, **2,1 g de
  gouttes**, ratio 2,96. Pompe en marche 23,02 s ; **10,64 s de la
  première goutte à l'arrêt**.
- **Après l'arrêt** (8,80 bar à 31,10 s) : 7,06 bar à 0,47 s, tachymètre
  à 0 au même instant, **6,60 bar à 0,53 s**, puis la pression remonte :
  6,98 bar à 1,6 s et 8,57 bar en fin de capture, chaudière fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **22/11 9 h 26, Philos 32, pression seule, 7,4 g, channelling** | 2,8 s | 5,1 s | 7,7 s | **11,6 s** |
  | 21/11 10 h 28, Philos 32, cible 1,25 g/s | 3,5 s | 6,4 s | 10,0 s | 15,5 s |
  | 20/11 14 h 02, Philos 32, 7,4 g | 3,2 s | 5,3 s | 7,7 s | 11,6 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,00 °C au départ, +0,61 °C pendant le
remplissage, **−2,40 °C pendant la pré-infusion** (−0,24 °C le 21/11) ;
90,57 °C au début de l'infusion, 90,22 à 93,13 °C pompe en marche ;
91,80 °C à l'arrêt. **Tasse : 91,86 °C, −0,14 °C sous la consigne**, la
plus froide depuis le 20/11 (+1,95 à +2,83 °C).

**Concentration.** Pas de TDS.

**Lecture.**

- *Galette, observé et mesuré.* Channelling vu par David ; première
  goutte à 1,77 s et 1,96 bar, 5,9 g en tasse avant 8 bar, 18 g à 11,6 s
  comme à 14 h 02 le 20/11 : l'eau a trouvé un passage tôt.
- *Régulation au débit ou galette, déduit.* En pression seule, la
  résistance au plateau tombe à 4,58 bar·s/g, juste au-dessus du seuil de
  4,5 qui désignait la galette, et sous la fourchette de 5 à 6,5 qui
  aurait innocenté la galette. Avec le channelling, cette infusion ne
  départage pas : elle ne montre ni que la faible résistance du 21/11
  venait de la régulation, ni l'inverse. Elle ressemble à celle du 20/11
  à 14 h 02 (4,05 bar·s/g, 7,4 g aussi), en pression seule elle aussi.
- *Tasse froide, mesuré.* La NTC perd 2,4 °C pendant la pré-infusion,
  dix fois plus que le 21/11, et la tasse finit 2 à 3 °C plus froide que
  les trois infusions précédentes. Une seule infusion ne dit pas si cela
  vient du débit plus élevé ou de la chauffe.
- *Goût, observé.* Légère amertume, assez faible ; pas l'acidité des deux
  infusions à cible débit.

**Décision** (David). **La prochaine infusion refait la pression seule
avec un tassage soigné**, Philos toujours au chiffre 32, pour départager
la régulation au débit et la galette. Rien ne change dans le firmware.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, pression seule à 9,0 bar, Philos 32, tassage soigné) |
| --- | --- |
| Moulin | chiffre 32 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | 7,5 g ; ratio = final / dose |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Mouillage | première goutte à +2,0 à +2,9 s ; avant +1,8 s, la galette a encore cédé |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | **5 à 6,5 bar·s/g au plateau** : la faible valeur du 21/11 venait de la régulation au débit. Sous 4,5 bar·s/g avec un tassage soigné, c'est la mouture |
| Débit | 1,35 à 1,8 g/s depuis 8 bar ; débit en tasse et Digmesa à 0,1 g/s près |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 11,6 et 16,2 s |
| Chauffe | tasse entre +1,3 et +4,6 °C ; NTC qui perd plus de 1 °C en pré-infusion, à noter comme ce matin |
| Tasse | amertume comparée à ce matin, goût à la north star (20/11 7 h 47) |

Bilan de cette infusion par rapport à l'attendu du 21/11 :


| Point | Attendu (infusion du 21/11 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 32 ; grains et dose pesés | 32 ; 7,5 g et 7,4 g |
| Balance | 0,0 g au début ; session guidée ou non | 0,0 g ; guidée ; perte notée à 18,69 s, poids valide |
| Dose | 7,5 g ; ratio = final / dose | 7,4 g ; **ratio 2,96** |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,91 bar, 5,59 ml/s : atteint |
| Mouillage | première goutte à +2,0 à +2,9 s | **+1,77 s : trop tôt** |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,66 bar ; pic 8,80 bar : atteint |
| Résistance | 5 à 6,5 bar·s/g, baisse de 15 % au plus ; sous 4,5, c'est la galette | **4,58 bar·s/g : entre les deux**, faussé par le channelling |
| Débit | 1,35 à 1,8 g/s depuis 8 bar ; tasse et Digmesa à 0,1 g/s près | **2,07 g/s : au-dessus** ; 1,89 g/s contre 1,99 ml/s au plateau : atteint |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | 6,60 bar à 0,53 s, tachymètre à 0 à 0,47 s : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | **19,8 g et 21,9 g : au-dessus** |
| Arrivée | 18 g entre 11,6 et 16,2 s | 11,6 s : à la limite basse |
| Chauffe | tasse entre +1,3 et +4,6 °C | **−0,14 °C : sous la fourchette** |
| Tasse | acidité comparée au 21/11, goût à la north star | légère amertume, faible ; pas d'acidité notée |

### 22 novembre, 13 h 33 — `261122-133658`

**Contexte.** **Deuxième infusion en pression seule en 0.5.11**, 9,0 bar,
**avec un tassage soigné**, comme décidé ce matin. Consigne à 92 °C,
remplissage à 100 %, Cozy Chocolate, single espresso, porte-filtre sans
fond, dose du profil à 7,5 g, cible 20 g, anticipation de 1,0 g. Philos
au chiffre 32. Infusion guidée. Boîtier de l'écran à 34,8 °C et 38,2 %.

**Observé par David.** **Trop rapide, pas assez de résistance.** Pas de
channelling signalé.

**Routine** : guide ouvert à 89,42 °C ; rinçage de 5,05 s, 28,5 ml,
30,2 g, pression maximale **0,19 bar**. Minimum de 81,95 °C pendant
l'attente, retour à la consigne 110,7 s après le rinçage ; porte-filtre
retiré 850,8 s après la consigne ; préparation de 169,2 s. Tasse de
115,0 g. Balance à 0,0 g au début de la capture. La session note la
balance perdue à 13,18 s, en pré-infusion, mais le poids reste valide sur
toute la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,27 → 0,35 bar |
| Remplissage | 8,03 s | **6,62 s, sur la pression** | **37,3 ml (5,65 ml/s)** | 0,35 → 0,93 bar |
| Pré-infusion | 14,64 s | **4,13 s, échéance** | 7,2 ml (1,75 ml/s) | 0,93 → 1,44 bar |
| Infusion | 18,77 s | 10,86 s | 30,5 ml | **8,68 bar max** |

- **Première goutte (0,3 g) à 19,34 s, à 1,54 bar**, 45,4 ml, **0,57 s
  après le début de l'infusion** : la plus précoce depuis le Philos
  (1,77 s ce matin, 2,90 s le 20/11 à 7 h 47).
- 8 bar à 25,12 s (6,35 s après le début de l'infusion), **8,8 g déjà en
  tasse** (5,9 g ce matin) ; maximum à 8,65 bar à 29,44 s, juste avant
  l'arrêt.
- **Débit en tasse de 2,29 g/s de 8 bar à l'arrêt** (4,51 s), 2,50 ml/s
  en amont.
- **Plateau** (de 27,24 à 29,44 s) : 8,52 ± 0,08 bar, 2,14 g/s, 2,37 ml/s
  au Digmesa, soit **3,99 bar·s/g**. Pompe à 81 à 82 %, 3 301 tr/min,
  5,50 ml/s refoulés : fuite interne de 3,13 ml/s.
- **19,1 g à l'arrêt de la pompe**, **21,5 g final**, **2,4 g de
  gouttes**, ratio 2,87. Pompe en marche 21,55 s ; **10,29 s de la
  première goutte à l'arrêt**.
- **Après l'arrêt** (8,68 bar à 29,63 s) : 6,99 bar à 0,50 s, **minimum
  de 6,75 bar à 0,57 s**, tachymètre à 0 à 0,69 s, puis la pression
  remonte : 7,58 bar à 2,8 s et **9,24 bar en fin de capture**, chaudière
  fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **22/11 13 h 33, Philos 32, pression seule, tassage soigné** | 2,3 s | 4,6 s | 7,1 s | **10,5 s** |
  | 22/11 9 h 26, Philos 32, pression seule, channelling | 2,8 s | 5,1 s | 7,7 s | 11,6 s |
  | 21/11 10 h 28, Philos 32, cible 1,25 g/s | 3,5 s | 6,4 s | 10,0 s | 15,5 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,01 °C au départ, +0,63 °C pendant le
remplissage, **−0,37 °C pendant la pré-infusion** (−2,40 °C ce matin) ;
92,79 °C au début de l'infusion, 92,53 à 94,02 °C pompe en marche ;
93,24 °C à l'arrêt. **Tasse : 93,57 °C, +1,57 °C au-dessus de la
consigne**, revenue dans la fourchette.

**Concentration.** DiFluid R2 : **TDS de 7,29 %** (indice 1,34594, prisme
24,0 °C, échantillon 23,9 °C). Extraction = 7,29 % × 21,5 g / 7,5 g =
**20,9 %**, ratio 2,87 ; la plus basse au Philos (21,1 et 21,4 % au
chiffre 32 le 20/11, 21,9 % au chiffre 30 le 19/11).

**Lecture.**

- *Galette, mesuré.* Avec un tassage soigné et sans channelling, la
  résistance au plateau tombe à **3,99 bar·s/g**, sous le seuil de 4,5 que
  l'attendu de ce matin attribuait à la mouture. La première goutte arrive
  0,57 s après le début de l'infusion, 8,8 g sont en tasse avant 8 bar et
  18 g à 10,5 s : l'infusion la plus rapide depuis le Philos.
- *Régulation au débit, déduit.* En pression seule et sans défaut de
  tassage, la résistance reste aussi basse que le 21/11 (3,67 bar·s/g en
  cible débit) : la faible résistance du 21/11 ne venait pas de la
  régulation.
- *Mouture, déduit.* Au chiffre 32, quatre infusions donnent 6,20, 4,05,
  4,58 et 3,99 bar·s/g ; au chiffre 30, 6,42 à 9,19. La référence de 5,5
  à 6,6 est entre les deux.
- *Tasse revenue, mesuré.* La NTC ne perd que 0,37 °C en pré-infusion et
  la tasse finit à +1,57 °C : la tasse froide de ce matin ne se répète
  pas, malgré un débit encore plus élevé.
- *Extraction, mesuré.* 20,9 %, 0,2 point sous le 20/11 à 7 h 47 au même
  chiffre, 1,0 point sous le 30 : la galette rapide extrait moins, dans le
  sens du goût signalé.

**Décision** (David). **Retour au chiffre 30 à la prochaine infusion**,
en pression seule, tassage soigné, rien d'autre ne change. Le chiffre 30
donnait 6,42 à 9,19 bar·s/g du 18 au 19/11, en écran 0.5.8 ; la
prochaine infusion dit s'il redonne la même galette en 0.5.11, en
pression seule, après quatre jours de rodage au chiffre 32.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, pression seule à 9,0 bar, Philos 30, tassage soigné) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | 7,5 g ; ratio = final / dose |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Mouillage | première goutte à +3,2 à +3,7 s, comme au chiffre 30 ; pré-infusion sur l'échéance |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | **6,4 à 9,2 bar·s/g au plateau**, la plage du chiffre 30. Au-dessus de 6,6, la référence est entre 30 et 32 : le 31 ensuite. Sous 5,5, le moulin a dérivé depuis le 19/11 |
| Débit | 1,0 à 1,4 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 16,9 et 22,4 s |
| Chauffe | tasse entre +1,3 et +4,6 °C |
| Mesures | TDS relevé ; extraction au regard des 20,9 % de cette infusion et des 21,9 % du 30 le 19/11 |
| Tasse | amertume notée (corsé et un peu amer à 8,34 bar·s/g le 19/11), goût à la north star (20/11 7 h 47) |

Bilan de cette infusion par rapport à l'attendu de ce matin :

| Point | Attendu (infusion de 9 h 26 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 32 ; grains et dose pesés | 32 |
| Balance | 0,0 g au début ; session guidée ou non | 0,0 g ; guidée ; perte notée à 13,18 s, poids valide |
| Dose | 7,5 g ; ratio = final / dose | ratio 2,87 à 7,5 g |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,93 bar, 5,65 ml/s : atteint |
| Mouillage | première goutte à +2,0 à +2,9 s ; avant +1,8 s, la galette a cédé | **+0,57 s : trop tôt** |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | **8,52 bar : juste sous la plage** ; pic 8,65 bar : atteint |
| Résistance | 5 à 6,5 bar·s/g ; sous 4,5 avec un tassage soigné, c'est la mouture | **3,99 bar·s/g : la mouture** |
| Débit | 1,35 à 1,8 g/s depuis 8 bar ; tasse et Digmesa à 0,1 g/s près | **2,29 g/s : au-dessus** ; 2,14 g/s contre 2,37 ml/s au plateau : 0,23 d'écart, hors tolérance |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | 6,99 bar à 0,50 s, minimum 6,75 bar à 0,57 s ; tachymètre à 0 à 0,69 s : atteint à 0,57 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,1 g et 21,5 g : atteint |
| Arrivée | 18 g entre 11,6 et 16,2 s | **10,5 s : sous la plage** |
| Chauffe | tasse entre +1,3 et +4,6 °C ; NTC qui perd plus de 1 °C en pré-infusion | +1,57 °C : atteint ; −0,37 °C en pré-infusion |
| Tasse | amertume comparée à ce matin, goût à la north star | trop rapide, pas assez de résistance |

### 22 novembre, 13 h 47 — `261122-134938`

**Contexte.** **Retour au Philos chiffre 30**, en pression seule à
9,0 bar, tassage soigné ; rien d'autre ne change depuis 13 h 33. Écran et
sensors 0.5.11, consigne à 92 °C, remplissage à 100 %, Cozy Chocolate,
single espresso, porte-filtre sans fond, **7,5 g de grains à l'entrée et
7,4 g sortis du moulin**, cible 20 g,
anticipation de 1,0 g. Infusion guidée. Boîtier de l'écran à 36,4 °C et
36,9 %.

**Observé par David.** **Pas de channelling.** **Goût un peu plus acide
que celle de 13 h 33, qui était assez plate.**

**Routine** : guide ouvert à 90,97 °C ; rinçage de 5,0 s, 28,5 ml,
28,9 g, pression maximale **0,22 bar**. Minimum de 84,94 °C pendant
l'attente, consigne déjà atteinte à la fin du rinçage, chauffe allumée
25,3 s ; porte-filtre retiré 371,9 s après la consigne ; préparation de
160,4 s. Tasse de 115,4 g. Balance jamais perdue ; elle lit 0,2 g au
début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,10 s | — | 0,19 → 0,37 bar |
| Remplissage | 8,10 s | **6,32 s, sur la pression** | **35,3 ml (5,59 ml/s)** | 0,37 → 0,94 bar |
| Pré-infusion | 14,41 s | **4,13 s, échéance** | 7,6 ml (1,85 ml/s) | 0,94 → 1,53 bar |
| Infusion | 18,54 s | 15,81 s | 28,9 ml | **8,99 bar max** |

- **Première goutte (0,3 g) à 20,67 s, à 2,74 bar**, 47,0 ml, **2,13 s
  après le début de l'infusion** (0,57 s à 13 h 33 ; +3,2 à +3,7 s au
  chiffre 30 les 18 et 19/11).
- 8 bar à 22,73 s (4,19 s après le début de l'infusion), **2,2 g en
  tasse** (8,8 g à 13 h 33) ; maximum à 8,99 bar à 34,16 s, juste avant
  l'arrêt.
- **Débit en tasse de 1,47 g/s de 8 bar à l'arrêt** (11,61 s), 1,52 ml/s
  en amont.
- **Plateau** (de 24,75 à 34,16 s) : 8,83 ± 0,07 bar, 1,48 g/s, 1,54 ml/s
  au Digmesa, soit **5,98 bar·s/g** (≈ 6,06 ramené à 7,5 g). Pompe à 69 à 73 %, 2 788 tr/min,
  4,65 ml/s refoulés : fuite interne de 3,11 ml/s.
- **19,3 g à l'arrêt de la pompe**, **21,0 g final**, **1,7 g de
  gouttes**, ratio 2,84. Pompe en marche 26,25 s ; **13,68 s de la
  première goutte à l'arrêt**.
- **Après l'arrêt** (8,92 bar à 34,35 s) : 7,12 bar à 0,49 s, **minimum
  de 6,58 bar à 0,62 s**, tachymètre à 0 à 0,69 s, puis la pression
  remonte : 7,08 bar à 3,0 s et 8,14 bar en fin de capture, chaudière
  fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **22/11 13 h 47, Philos 30, pression seule, tassage soigné** | 3,0 s | 6,2 s | 9,9 s | **14,8 s** |
  | 22/11 13 h 33, Philos 32, pression seule, tassage soigné | 2,3 s | 4,6 s | 7,1 s | 10,5 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,99 °C au départ, +1,16 °C pendant le
remplissage, **−2,30 °C pendant la pré-infusion** (−0,37 °C à 13 h 33,
−2,40 °C à 9 h 26) ; 91,21 °C au début de l'infusion, 91,12 à 93,57 °C
pompe en marche ; 92,16 °C à l'arrêt. **Tasse : 92,76 °C, +0,76 °C
au-dessus de la consigne.**

**Concentration.** DiFluid R2 : **TDS de 7,89 %** (indice 1,34701, prisme
26,0 °C, échantillon 26,8 °C). Extraction = 7,89 % × 21,0 g / 7,4 g =
**22,4 %**, ratio 2,84 ; la plus haute au Philos (20,9 % à 13 h 33,
21,1 % à la north star, 21,9 % au chiffre 30 le 19/11).

**Lecture.**

- *Galette, mesuré.* Au chiffre 30, la résistance remonte à
  **5,98 bar·s/g**, dans la référence de 5,5 à 6,6, à côté des
  6,20 bar·s/g de la north star (20/11 7 h 47). Elle est sous la plage du
  chiffre 30 des 18 et 19/11 (6,42 à 9,19) : en quatre jours, le même
  chiffre donne une galette moins résistante, rodage du moulin ou café
  qui vieillit, une infusion ne départage pas.
- *Mouillage, mesuré.* Première goutte à +2,13 s, entre les deux
  chiffres ; 18 g à 14,8 s, plus vite qu'à 7 h 47 le 20/11 (16,2 s).
- *Tasse, observé et mesuré.* Moins plate et un peu plus acide qu'à
  13 h 33. La tasse est 0,8 °C moins chaude qu'à 13 h 33 et la NTC
  retrouve la perte de 2,3 °C en pré-infusion de ce matin ; la chauffe
  n'explique pas seule l'écart de goût, la galette change davantage.
- *Extraction, mesuré.* 22,4 %, 1,5 point de plus qu'à 13 h 33 pour deux
  chiffres plus fins, et 0,5 point au-dessus du chiffre 30 le 19/11 à
  9,19 bar·s/g : à résistance plus basse, ce 30 extrait autant. La tasse
  plate de 13 h 33 allait avec 20,9 %.

**Décision** (David). **Le Philos reste au chiffre 30** à la prochaine
infusion, en pression seule, tassage soigné ; rien ne change. **Le
chiffre 31 sera essayé plus tard.** David vise 7,5 g sortis du moulin,
et attend une résistance plus haute et plus d'acidité qu'à 13 h 47.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, pression seule à 9,0 bar, Philos 30, tassage soigné) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | **7,5 g sortis du moulin** visés (7,4 g à 13 h 47) ; ratio = final / dose sortie du moulin |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s |
| Mouillage | première goutte à +2,0 à +3,7 s ; pré-infusion sur l'échéance |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | **au-dessus des 5,98 bar·s/g de 13 h 47** (6,06 ramené à 7,5 g), selon David ; une valeur plus basse au même chiffre et à dose plus haute dit la dispersion du chiffre 30 |
| Débit | 1,3 à 1,6 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 14 et 17 s |
| Chauffe | tasse entre +0,7 et +4,6 °C ; perte de la NTC en pré-infusion notée |
| Mesures | TDS relevé ; extraction au regard des 22,4 % de 13 h 47 |
| Tasse | **plus d'acidité qu'à 13 h 47**, selon David ; goût à la north star (20/11 7 h 47) |

Bilan de cette infusion par rapport à l'attendu de 13 h 33 :

| Point | Attendu (infusion de 13 h 33 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose pesés | 30 ; 7,5 g et 7,4 g |
| Balance | 0,0 g au début ; session guidée ou non | **0,2 g** ; guidée ; jamais perdue |
| Dose | 7,5 g ; ratio = final / dose | 7,5 g de grains, 7,4 g sortis ; ratio 2,84 |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,94 bar, 5,59 ml/s : atteint |
| Mouillage | première goutte à +3,2 à +3,7 s ; pré-infusion sur l'échéance | **+2,13 s : plus tôt** ; échéance : atteint |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,83 bar ; pic 8,99 bar : atteint |
| Résistance | 6,4 à 9,2 bar·s/g ; au-dessus de 6,6, le 31 ensuite ; sous 5,5, le moulin a dérivé | **5,98 bar·s/g : sous la plage du 30**, dans la référence de 5,5 à 6,6 |
| Débit | 1,0 à 1,4 g/s depuis 8 bar | **1,47 g/s : juste au-dessus** |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **7,12 bar à 0,49 s**, minimum 6,58 bar à 0,62 s ; tachymètre à 0 à 0,69 s : atteint à 0,62 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,3 g et 21,0 g : atteint |
| Arrivée | 18 g entre 16,9 et 22,4 s | **14,8 s : sous la plage** |
| Chauffe | tasse entre +1,3 et +4,6 °C | **+0,76 °C : sous la plage** |
| Mesures | TDS relevé ; extraction au regard des 20,9 % de 13 h 33 et des 21,9 % du 19/11 | 7,89 %, 22,4 % : atteint |
| Tasse | amertume notée, goût à la north star | un peu plus acide qu'à 13 h 33, moins plate ; pas d'amertume signalée |

### 23 novembre, 9 h 08 — `261123-091227`

**Contexte.** Philos au **chiffre 30**, en pression seule à 9,0 bar,
tassage soigné ; rien ne change depuis le 22/11 à 13 h 47. Écran et
sensors 0.5.11, consigne à 92 °C, remplissage à 100 %, Cozy Chocolate,
single espresso, porte-filtre sans fond, **7,45 g de grains à l'entrée et
7,2 g sortis du moulin** (0,25 g restés dans le moulin ou la coupelle),
cible 20 g, anticipation de 1,0 g. Infusion guidée. Pas de TDS. Boîtier
de l'écran à 35,7 °C et 36,1 %.

**Observé par David.** **Channelling.** **Goût agréable, un peu
d'amertume, aucune acidité.** David n'est pas content du moulin : la
dose sortie est 0,25 g sous les grains.

**Routine** : guide ouvert à 92,02 °C, machine déjà à température ;
rinçage de 5,0 s, 28,5 ml, **34,0 g, pression maximale 8,53 bar**,
porte-filtre en place et vide. Minimum de 86,2 °C pendant l'attente,
consigne déjà atteinte à la fin du rinçage, chauffe allumée 31,8 s ;
porte-filtre en place 552,7 s après la consigne ; préparation de
136,6 s. Tasse de 115,7 g. Balance jamais perdue ; elle lit −0,1 g au
début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,26 → 0,42 bar |
| Remplissage | 8,00 s | **5,21 s, sur la pression** | **28,1 ml (5,40 ml/s)** | 0,42 → 0,88 bar |
| Pré-infusion | 13,21 s | **4,12 s, échéance** | 8,0 ml (1,95 ml/s) | 0,88 → 1,38 bar |
| Infusion | 17,34 s | 11,33 s | 30,5 ml | **8,71 bar max** |

- **Première goutte (0,3 g) à 18,21 s, à 1,58 bar**, 37,8 ml, **0,88 s
  après le début de l'infusion** (2,13 s à 13 h 47 le 22/11, 0,57 s au
  chiffre 32 à 13 h 33).
- 8 bar à 23,27 s (5,93 s après le début de l'infusion), **7,3 g en
  tasse** (2,2 g à 13 h 47) ; maximum à 8,71 bar à 28,48 s, juste avant
  l'arrêt.
- **Débit en tasse de 2,22 g/s de 8 bar à l'arrêt** (5,40 s), 2,31 ml/s
  en amont.
- **Plateau** (de 25,28 à 28,48 s) : 8,56 ± 0,10 bar, 2,09 g/s, 2,38 ml/s
  au Digmesa, soit **4,09 bar·s/g** (≈ 4,26 ramené à 7,5 g). Pompe à 79 à
  80 %, 3 211 tr/min, 5,35 ml/s refoulés : fuite interne de 2,97 ml/s.
- **19,3 g à l'arrêt de la pompe**, **21,7 g final**, **2,4 g de
  gouttes**, ratio 3,01 sur 7,2 g. Pompe en marche 20,55 s ; **10,45 s de
  la première goutte à l'arrêt**.
- **Après l'arrêt** (8,71 bar à 28,66 s) : tachymètre à 0 à 0,41 s
  (6,50 bar), **minimum de 6,29 bar à 0,48 s**, puis la pression remonte :
  6,62 bar à 1,3 s et **9,04 bar en fin de capture**, chaudière fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **23/11 9 h 08, Philos 30, 7,2 g, channelling** | 2,2 s | 4,8 s | 7,0 s | **10,8 s** |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 22/11 13 h 33, Philos 32, 7,5 g | 2,3 s | 4,6 s | 7,1 s | 10,5 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,03 °C au départ, +1,61 °C pendant le
remplissage, **−0,38 °C pendant la pré-infusion** (−2,30 °C à 13 h 47) ;
93,43 °C au début de l'infusion, 92,23 à 93,82 °C pompe en marche ;
92,19 °C à l'arrêt. **Tasse : 93,27 °C, +1,27 °C au-dessus de la
consigne.**

**Lecture.**

- *Galette, mesuré et observé.* **4,09 bar·s/g**, la plus basse au
  chiffre 30 et sous la référence de 5,5 à 6,6 ; le channelling vu par
  David et la première goutte à +0,88 s disent une galette qui cède. La
  dose n'explique qu'une petite part : ramenée à 7,5 g, 4,26 bar·s/g,
  contre 5,98 la veille au même chiffre. Le chiffre 30 donne désormais
  4,1 à 9,2 bar·s/g selon les jours ; la préparation de la galette
  (répartition depuis la coupelle) varie autant que la mouture.
- *Dose, mesuré.* 0,25 g perdus ce matin, 0,1 g la veille. Les tests
  publiés du Philos trouvent 0,1 à 0,5 g de rétention, au plus bas avec le
  chute knocker et le Dose Finisher ; Kaffeemacher rapporte des doses qui
  sortent parfois 0,5 g sous les grains et rendent l'écart à la suivante,
  et une coupelle qui retient la mouture par électricité statique. La
  prochaine dose peut donc sortir plus lourde que les grains.
- *Rinçage à 8,53 bar, mesuré.* Troisième rinçage à la pression
  d'infusion (8,31 bar le 6/11, 9,04 bar le 18/11), cette fois au premier
  rinçage du matin, guide ouvert à température. 34,0 g en tasse pour
  28,5 ml au Digmesa : 5,5 g de plus que le volume pompé, comme le 18/11
  (38,9 g pour 27,7 ml). Hypothèse : le circuit fermé monte en pression
  en chauffant (il remonte à 9,04 bar en fin de capture après l'arrêt)
  et le rinçage relâche cette pression et cette eau, que le Digmesa ne
  compte pas ; le maximum est pris dès le premier échantillon du rinçage.
  Non établi : le 22/11 à 13 h 47, guide ouvert à chaud, le rinçage
  restait à 0,22 bar. Sans effet sur l'infusion, dont la précharge part
  de 0,26 bar.
- *Tasse, observé.* Agréable malgré le channelling, avec de l'amertume
  et sans acidité, à l'inverse de l'acidité visée par David ; tasse
  0,5 °C plus chaude qu'à 13 h 47.

**Décision** (David). **Le Philos reste au chiffre 30.** Un support pour
moudre directement dans le porte-filtre, à imprimer, est à l'étude.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, pression seule à 9,0 bar, Philos 30, tassage soigné) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés ; Dose Finisher passé ou non, à noter |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | 7,5 g sortis du moulin visés ; une dose plus lourde que les grains dit la mouture restée ce matin ; ratio = final / dose sortie du moulin |
| Rinçage | pression maximale et poids contre volume notés ; au-dessus de 1 bar, guide ouvert à chaud ou à froid noté |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | 5,5 à 6,6 bar·s/g ; sous 4,5, la galette a cédé, channelling à vérifier |
| Débit | 1,3 à 1,6 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 14 et 17 s |
| Chauffe | tasse entre +0,7 et +4,6 °C ; perte de la NTC en pré-infusion notée |
| Mesures | TDS relevé si possible |
| Tasse | acidité et amertume au regard de 9 h 08 ; goût à la north star (20/11 7 h 47) |

Bilan de cette infusion par rapport à l'attendu de 13 h 47 :

| Point | Attendu (infusion de 13 h 47 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose pesés | 30 ; 7,45 g et 7,2 g |
| Balance | 0,0 g au début ; session guidée ou non | −0,1 g ; guidée ; jamais perdue |
| Dose | **7,5 g sortis du moulin** ; ratio = final / dose sortie | **7,2 g : sous la cible** ; ratio 3,01 |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,5 à 5,7 ml/s | 0,88 bar, **5,40 ml/s : juste sous la plage** |
| Mouillage | première goutte à +2,0 à +3,7 s ; pré-infusion sur l'échéance | **+0,88 s : trop tôt** ; échéance : atteint |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | **8,56 bar : juste sous la plage** ; pic 8,71 bar : atteint |
| Résistance | au-dessus des 5,98 bar·s/g de 13 h 47 | **4,09 bar·s/g (4,26 à 7,5 g) : en dessous** |
| Débit | 1,3 à 1,6 g/s depuis 8 bar | **2,22 g/s : au-dessus** |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | 6,29 bar à 0,48 s (minimum) ; tachymètre à 0 à 0,41 s : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,3 g et 21,7 g : atteint |
| Arrivée | 18 g entre 14 et 17 s | **10,8 s : sous la plage** |
| Chauffe | tasse entre +0,7 et +4,6 °C ; perte de la NTC en pré-infusion notée | +1,27 °C : atteint ; −0,38 °C en pré-infusion |
| Mesures | TDS relevé ; extraction au regard des 22,4 % de 13 h 47 | **pas de TDS** |
| Tasse | plus d'acidité qu'à 13 h 47 ; goût à la north star | **aucune acidité**, un peu d'amertume, agréable |

### 23 novembre, 12 h 59 — `261123-130430`

**Contexte.** Philos au **chiffre 30**, pression seule à 9,0 bar (consigne
à 9 bar sur toute l'infusion), tassage soigné ; rien ne change depuis
9 h 08. Écran et sensors 0.5.11, consigne à 92 °C, remplissage à 100 %,
Cozy Chocolate, single espresso, porte-filtre sans fond, **7,55 g de
grains à l'entrée et 7,6 g sortis du moulin**, cible 20 g, anticipation
de 1,0 g. Infusion guidée. Salon à 49 % (point de rosée 11,5 °C),
extérieur à 100 % (point de rosée 7,9 °C). Boîtier de l'écran à 32,5 °C
et 38,6 %.

**Observé par David.** **Channelling.** **Café clairement amer.** Le
channelling est plus fréquent au Philos qu'avec l'ancien moulin, et
David le voit augmenter depuis l'arrivée de la consigne en débit (0.5.10,
20/11).

**Routine** : guide ouvert à 87,00 °C ; rinçage de 5,0 s, 28,5 ml,
29,7 g, pression maximale **0,18 bar**. Minimum de 79,2 °C pendant
l'attente, retour à la consigne 565,9 s après le rinçage, chauffe allumée
80,8 s ; porte-filtre en place 522,6 s après la consigne ; préparation de
117,2 s. Tasse de 111,0 g. Balance perdue 3,08 s au total pendant le
guide ; elle lit −0,2 g au début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,10 s | — | 0,25 → 0,36 bar |
| Remplissage | 8,10 s | **6,09 s, sur la pression** | **34,1 ml (5,60 ml/s)** | 0,36 → 0,92 bar |
| Pré-infusion | 14,19 s | **3,73 s, sur la goutte** | 7,2 ml (1,94 ml/s) | 0,92 → 1,33 bar |
| Infusion | 17,93 s | 13,97 s | 30,9 ml | **9,00 bar max** |

- **Première goutte (0,3 g) à 19,25 s, à 1,76 bar**, 43,8 ml, **1,32 s
  après le début de l'infusion** (0,88 s à 9 h 08).
- 8 bar à 22,70 s (4,77 s après le début de l'infusion), **3,9 g en
  tasse** (7,3 g à 9 h 08) ; maximum à 9,00 bar à 31,78 s, juste avant
  l'arrêt.
- **Débit en tasse de 1,65 g/s de 8 bar à l'arrêt** (9,20 s), 1,70 ml/s
  en amont.
- **Plateau** (de 24,77 à 31,78 s) : 8,86 ± 0,07 bar, 1,63 g/s, 1,66 ml/s
  au Digmesa, soit **5,45 bar·s/g** (≈ 5,38 ramené à 7,5 g). Pompe à 72 à
  74 %, 2 857 tr/min, 4,76 ml/s refoulés : fuite interne de 3,10 ml/s.
- **19,1 g à l'arrêt de la pompe**, **21,3 g final**, **2,2 g de
  gouttes**, ratio 2,80 sur 7,6 g. Pompe en marche 23,80 s ; **12,65 s de
  la première goutte à l'arrêt**.
- **Après l'arrêt** (8,91 bar à 31,90 s) : la pompe tourne encore à
  2 844 tr/min à 0,16 s ; **7,80 bar à 0,48 s**, 7,39 bar à 0,65 s,
  tachymètre à 0 et **minimum de 6,67 bar à 0,78 s**, puis la pression
  remonte : 6,82 bar à 1,3 s et **9,31 bar en fin de capture**, chaudière
  fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **23/11 12 h 59, Philos 30, 7,6 g, channelling** | 2,9 s | 5,7 s | 8,5 s | **13,3 s** |
  | 23/11 9 h 08, Philos 30, 7,2 g, channelling | 2,2 s | 4,8 s | 7,0 s | 10,8 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,01 °C au départ, +0,81 °C pendant le
remplissage, **−1,84 °C pendant la pré-infusion** ; 91,41 °C au début de
l'infusion, 90,80 à 93,38 °C pompe en marche ; 91,85 °C à l'arrêt.
**Tasse : 92,13 °C, +0,13 °C au-dessus de la consigne.**

**Concentration.** DiFluid R2, mesuré juste après le téléchargement :
**TDS de 7,62 %** (indice 1,34653, prisme 24,5 °C, échantillon 24,2 °C).
Extraction = 7,62 % × 21,3 g / 7,6 g = **21,4 %**, ratio 2,80 (22,4 % à
13 h 47 le 22/11).

**Lecture.**

- *Galette, mesuré et observé.* **5,45 bar·s/g**, juste sous la
  référence de 5,5 à 6,6 et entre les 4,09 de ce matin et les 5,98 du
  22/11 à 13 h 47 ; malgré le channelling vu par David, la résistance
  globale reste proche de la référence. Première goutte à +1,32 s et
  3,9 g avant 8 bar : l'eau passe tôt, moins qu'à 9 h 08.
- *Dose, mesuré.* 7,6 g sortis pour 7,55 g de grains : 0,05 g de plus que
  les grains, une partie des 0,25 g restés ce matin est ressortie.
- *Channelling et consigne en débit, déduit.* Les trois infusions avec
  channelling au Philos (22/11 9 h 26, 23/11 9 h 08 et 12 h 59) sont
  toutes en pression seule, consigne fixe à 9 bar. À 0, la cible débit
  laisse le PI de pression tel qu'avant 0.5.10 : la régulation au débit
  ne joue pas dans ces infusions. Ce qui a changé à la même période : le
  Philos (18/11), la coupelle et le transvasement, le café qui vieillit
  (Cozy Chocolate depuis le 15/11).
- *Arrêt, mesuré.* 7,80 bar à 0,48 s, au-dessus de la plage de 6,1 à
  6,8, et tachymètre à 0 à 0,78 s, au-delà de 0,75 s : la pompe ralentit
  plus tard après la commande d'arrêt (2 844 tr/min à 0,16 s).
- *Rinçage, mesuré.* 0,18 bar, guide ouvert à 87,00 °C ; à 9 h 08,
  ouvert à 92,02 °C machine à température, 8,53 bar. Cela va dans le sens
  d'une pression accumulée par la chauffe en circuit fermé.
- *Tasse, observé et mesuré.* Clairement amère, à 21,4 % ; la tasse est
  la moins chaude des trois dernières (+0,13 °C) et la NTC perd 1,84 °C en
  pré-infusion.

**Décision** (David). **La consigne en débit est réactivée à 1,40 g/s**
après la première goutte, le débit de la north star (1,38 g/s depuis 8 bar,
1,42 g/s au plateau le 20/11 à 7 h 47), sous un plafond de 9,0 bar. Philos
au chiffre 30, WDT et tassage inchangés.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.11, cible débit 1,40 g/s, plafond 9,0 bar, Philos 30, WDT et tassage soignés) |
| --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Dose | 7,5 g sortis du moulin visés ; ratio = final / dose sortie du moulin |
| Rinçage | pression maximale et NTC à l'ouverture du guide notées |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé |
| Consigne | sous 9,0 bar dès que la galette laisse passer plus de 1,40 g/s ; consigne par échantillon lue dans la capture |
| Débit | 1,3 à 1,5 g/s en tasse après la goutte |
| Résistance | lue au regard de la consigne, pas comparée directement aux infusions en pression seule |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s ; une pompe qui tourne encore à 0,16 s comme à 12 h 59 notée |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 14 et 17 s |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée |
| Mesures | TDS relevé ; extraction au regard des 21,4 % de 12 h 59 |
| Tasse | channelling noté ; amertume au regard de 12 h 59, goût à la north star |

Bilan de cette infusion par rapport à l'attendu de 9 h 08 :

| Point | Attendu (infusion de 9 h 08 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose pesés ; Dose Finisher noté | 30 ; 7,55 g et 7,6 g ; Dose Finisher non noté |
| Balance | 0,0 g au début ; session guidée ou non | −0,2 g ; guidée ; perdue 3,08 s pendant le guide |
| Dose | 7,5 g sortis ; une dose plus lourde que les grains dit la mouture restée | **7,6 g pour 7,55 g de grains : +0,05 g** ; ratio 2,80 |
| Rinçage | pression maximale et poids contre volume notés | 0,18 bar ; 29,7 g pour 28,5 ml ; guide ouvert à 87,00 °C |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,92 bar, 5,60 ml/s : atteint |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé | **+1,32 s : la galette a cédé** |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,86 bar ; pic 9,00 bar : atteint |
| Résistance | 5,5 à 6,6 bar·s/g ; sous 4,5, la galette a cédé | **5,45 bar·s/g : juste sous la plage** |
| Débit | 1,3 à 1,6 g/s depuis 8 bar | **1,65 g/s : juste au-dessus** |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **7,80 bar à 0,48 s ; tachymètre à 0 à 0,78 s : plus lent** |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,1 g et 21,3 g : atteint |
| Arrivée | 18 g entre 14 et 17 s | **13,3 s : juste sous la plage** |
| Chauffe | tasse entre +0,7 et +4,6 °C ; perte de la NTC en pré-infusion notée | **+0,13 °C : sous la plage** ; −1,84 °C en pré-infusion |
| Mesures | TDS relevé si possible | 7,62 %, 21,4 % |
| Tasse | acidité et amertume au regard de 9 h 08 ; goût à la north star | **clairement amère** ; channelling |

### 24 novembre, 14 h 18 — `261124-141804`

**Contexte.** Première infusion avec la consigne en débit réactivée :
**cible 1,40 g/s** après la première goutte, plafond de 9,0 bar, plancher
de 1 bar. Écran et sensors 0.5.13, consigne à 92 °C, remplissage à 100 %,
Philos au chiffre 30, Cozy Chocolate, single espresso, porte-filtre sans
fond, **7,5 g sortis du moulin**, cible 20 g, anticipation de 1,0 g.
Infusion guidée. Boîtier de l'écran à 31,2 °C et 39,7 %.

**Observé par David.** Tassage et distribution bons. **Un peu
d'amertume** ; David préfère plus d'acidité et moins d'amertume.

**Routine** : guide ouvert à 86,71 °C ; rinçage de 5,0 s, 27,7 ml,
33,3 g, pression maximale **0,27 bar**. Minimum de 79,7 °C pendant
l'attente, retour à la consigne 682,3 s après le rinçage, chauffe allumée
77,1 s ; porte-filtre en place 136,5 s après la consigne ; préparation de
128,5 s. Tasse de 125,2 g. Balance jamais perdue ; elle lit −0,1 g au
début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,22 → 0,32 bar |
| Remplissage | 8,00 s | **8,83 s, sur la pression** | **49,0 ml (5,55 ml/s)** | 0,32 → 0,95 bar |
| Pré-infusion | 16,83 s | 3,95 s, à l'échéance | 7,2 ml (1,83 ml/s) | 0,95 → 1,40 bar |
| Infusion | 20,78 s | 14,97 s | 27,7 ml | **7,09 bar max** |

- **Première goutte (0,3 g) à 21,90 s, à 1,71 bar**, 58,2 ml, **1,12 s
  après le début de l'infusion** (1,32 s à 12 h 59 le 23/11).
- **8 bar jamais atteints** : maximum de **7,09 bar à 26,46 s**. La
  régulation au débit déplace la consigne dès la goutte : 6,56 bar à
  24,0 s, alors que la pression n'est qu'à 4,24 bar et la pompe à 100 %.
- **Débit tenu, pression qui baisse.** Le Digmesa lit 1,35 à 1,40 ml/s
  de 30 à 35 s ; la consigne descend de 7,22 bar (26 s) à 6,06 bar
  (28 s), 5,45 bar (30 s), 4,80 bar (32 s) et 4,40 bar (35 s), la
  pression la suit jusqu'à **4,42 bar à l'arrêt**. En tasse, 8 g entre
  10 et 18 g en 5,57 s (arrivées ci-dessous), ≈ 1,44 g/s.
- **Plateau** : pas de plateau mesurable, la pression n'atteint jamais le
  seuil de 8 bar.
- **19,2 g à l'arrêt de la pompe**, **20,7 g final**, **1,5 g de
  gouttes**, ratio 2,76 sur 7,5 g. Pompe en marche 27,63 s ; **13,85 s de
  la première goutte à l'arrêt**.
- **Après l'arrêt** (4,42 bar à 35,75 s) : la pompe tourne encore à
  2 685 tr/min à 0,12 s, 1 260 tr/min à 0,37 s (3,88 bar), tachymètre à
  0 à 0,50 s, **minimum de 3,41 bar à 0,63 s**, puis 3,69 bar à 1,7 s et
  4,18 bar en fin de capture.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **24/11 14 h 18, Philos 30, 7,5 g, débit 1,40 g/s** | 2,6 s | 5,7 s | 8,9 s | **14,5 s** |
  | 23/11 12 h 59, Philos 30, 7,6 g, channelling | 2,9 s | 5,7 s | 8,5 s | 13,3 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,99 °C au départ, +0,59 °C pendant le
remplissage, **−0,65 °C pendant la pré-infusion** ; 92,44 °C au début de
l'infusion, 92,25 à 94,63 °C pompe en marche ; 93,62 °C à l'arrêt.
**Tasse : 93,90 °C, +1,90 °C au-dessus de la consigne** (+0,13 °C à
12 h 59, +1,95 °C pour la north star).

**Concentration.** DiFluid R2 par `coffeetool tds --capture`, mesuré
juste après le téléchargement : **TDS de 7,65 %** (indice 1,34658, prisme
24,9 °C, échantillon 24,6 °C). Extraction = 7,65 % × 20,7 g / 7,5 g =
**21,1 %**, ratio 2,76 (21,4 % à 12 h 59 le 23/11, 21,1 % pour la north
star).

**Lecture.**

- *Extraction et chauffe, mesuré.* 21,1 % et +1,90 °C en tasse : les
  valeurs de la north star (21,1 %, +1,95 °C). L'amertume ne vient pas
  d'une extraction globale plus poussée ; elle est moindre qu'à 12 h 59
  (21,4 %, clairement amère).
- *Galette, mesuré.* Première goutte à +1,12 s, la plus précoce de la
  série ; la galette laisse passer tôt malgré une préparation jugée bonne.
- *Régulation au débit, mesuré.* Elle fait ce qui est demandé (débit vers
  1,40 g/s), mais en baissant la pression de 7,09 à 4,42 bar : à débit
  constant, la résistance de la galette baisse pendant toute l'infusion.
  La consigne a quitté 9 bar avant que la pression dépasse 4,3 bar : la
  galette n'est jamais passée par la pression du plateau.
- *Compaction, déduit (hypothèse de David).* La galette tassée se comprime
  sous la pression : à pression constante vers 8,8 bar (north star,
  22/11 13 h 47, 23/11 12 h 59), la résistance reste stable jusqu'à
  l'arrêt, et à 9 h 08 le 23/11 elle monte avec la pression. Ici elle
  baisse avec la pression. À débit imposé, une galette qui faiblit fait
  baisser la consigne, qui la décompacte, et ainsi de suite ; à pression
  imposée, cette boucle n'existe pas. Le profil D-Flow de Decent part de
  la même structure (plafond de pression, débit limité) mais attribue la
  baisse à l'érosion naturelle de la galette, et accepte une infusion à
  basse pression quand le plafond n'est pas atteint.
- *Arrêt, mesuré.* Arrêt à 4,42 bar, hors de la plage de 6,1 à 6,8 bar à
  0,5 s, qui suppose un arrêt près de 9 bar ; tachymètre à 0 à 0,50 s.

**Décision** (David). **Écran et sensors 0.5.14** : la régulation au
débit attend la première goutte **et** 90 % du plafond (8,1 bar pour
9 bar), puis la garde jusqu'à l'arrêt ; sa consigne ne descend plus sous
**2/3 du plafond (6 bar)**, contre 1 bar avant. Une galette qui n'atteint
pas 8,1 bar reste en pression seule à 9 bar. La capture porte en plus, à
chaque échantillon, `regulation` (`ramp`, `pressure`, `flow`,
`flow_floor`) et `cup_flow_g_s`, le débit en tasse estimé par la
régulation ; le rapport affiche les durées par régulation et l'instant du
démarrage au débit. Consigne 92 °C inchangée.

**Prochaine infusion** (David) : **régulation au débit désactivée**
(cible débit « aucune », pression seule à 9,0 bar) et **Philos au
chiffre 28**, deux crans plus fin. Le reste ne change pas. Le but est de
chercher la zone de débit de ViCafé et des meilleurs cafés, estimée à
**1,1 à 1,2 g/s** :

- *ViCafé.* 1,9 à 2,1 g/s sur un panier de 58 mm donnent **1,07 à
  1,18 g/s** sur le LM1 de 41 mm, à mouture égale (voir « Repère :
  recette du torréfacteur pour le mélange ViCafé »).
- *Meilleurs cafés de l'ancienne installation (Profitec GO).* Ils
  tombaient entre 1,1 et 1,4 g/s, et le meilleur de tous était à
  1,06 g/s. Au-dessus de 1,7 g/s, les tasses étaient plates ou acides ;
  sous 1,1 g/s à galette propre, l'amertume revenait.
- *North star.* Elle reste la référence de goût, à 1,38 g/s depuis 8 bar.
  On descend sous ce débit pour comprendre ce qu'un débit plus bas change
  au goût, pas parce que la north star serait dépassée.

On tire en pression seule pour que le changement de mouture se lise dans
le débit. Avec une cible à 1,40 g/s, la régulation garderait ce débit en
baissant la pression.

*Estimation du cran (déduit).* 1,1 à 1,2 g/s sur un plateau vers 8,8 bar
demandent 7,5 à 8 bar·s/g. En pression seule, la résistance au plateau
médiane est d'environ 5,7 bar·s/g au chiffre 30 (6 infusions, de 4,09 à
9,19) et 4,3 au chiffre 32 (4 infusions, de 3,99 à 6,20), soit 15 à 20 %
de résistance par cran. Les trois derniers points au 30 (22 et 23/11) font
en moyenne 5,2 bar·s/g, contre 6,4 à 9,2 les 18 et 19/11 : le 30 s'est
ouvert, par rodage du moulin ou vieillissement du café, ce que ces points
ne départagent pas. Partant de 5,2 bar·s/g, le chiffre 28 donne **7 à
7,5 bar·s/g, environ 1,2 g/s**. Le 29 (6 à 6,3 bar·s/g) resterait dans la
dispersion du 30. La dispersion à un même cran (4,1 à 6,0 bar·s/g sur les
quatre derniers points au 30) dépasse l'écart entre 30 et 32 : le 28 se
juge sur **deux ou trois infusions**, pas une.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.14, cible débit « aucune », pression seule à 9,0 bar, Philos 28) |
| --- | --- |
| Firmware | 0.5.14 lu dans la capture ; `regulation` à `pressure` après la montée, jamais `flow` ni `flow_floor` |
| Moulin | chiffre 28 ; grains et dose sortie du moulin pesés |
| Dose | 7,5 g sortis du moulin ; ratio = final / dose |
| Balance | 0,0 g au début de la capture ; session guidée ou non, à noter |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Mouillage | première goutte à +2,0 à +3,7 s, plutôt dans le haut de la plage ; avant +1,8 s, la galette a cédé |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | **7 à 7,5 bar·s/g** attendus, 6 à 9 possibles ; sous 5,5, la galette a cédé ou le cran ouvre moins que prévu |
| Débit | **1,1 à 1,2 g/s depuis 8 bar** ; sous 1,0 g/s, le 28 est trop fin (0,97 g/s le 19/11 au 30) ; au-dessus de 1,4 g/s, il ne se distingue pas du 30 |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 18,5 et 21 s après le début de l'infusion (16,2 s pour la north star, 20,8 s le 19/11 à 14 h 54) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée |
| Mesures | TDS ; extraction au regard des 21,1 % de cette infusion et de la north star, et des 21,9 % du 19/11 à 9 h 42 (0,97 g/s) |
| Tasse | amertume et acidité au regard de la north star (1,38 g/s) et du 19/11 à 14 h 54 (1,05 g/s, corsé, un peu amer) ; channelling noté |

Bilan de cette infusion par rapport à l'attendu de 12 h 59 le 23/11 :

| Point | Attendu (infusion de 12 h 59 pour celle-ci) | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 30 ; grains et dose sortie du moulin pesés | 30 ; 7,5 g sortis |
| Balance | 0,0 g au début ; session guidée ou non | −0,1 g ; guidée ; jamais perdue |
| Dose | 7,5 g sortis visés ; ratio = final / dose | 7,5 g ; ratio 2,76 |
| Rinçage | pression maximale et NTC à l'ouverture notées | 0,27 bar ; 86,71 °C |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,95 bar, 5,55 ml/s : atteint |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé | **+1,12 s : la galette a cédé** |
| Consigne | sous 9,0 bar dès que la galette laisse passer plus de 1,40 g/s | **6,56 bar dès 24,0 s, pression à 4,24 bar** ; 4,40 bar à 35 s |
| Débit | 1,3 à 1,5 g/s en tasse après la goutte | ≈ 1,44 g/s de 10 à 18 g ; Digmesa 1,35 à 1,40 ml/s : atteint |
| Résistance | lue au regard de la consigne | pas de plateau mesurable ; pression de 7,09 à 4,42 bar à débit tenu |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **arrêt à 4,42 bar**, 3,4 à 3,9 bar ensuite ; tachymètre à 0 à 0,50 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,2 g et 20,7 g : atteint |
| Arrivée | 18 g entre 14 et 17 s | 14,5 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée | +1,90 °C ; −0,65 °C en pré-infusion |
| Mesures | TDS relevé ; extraction au regard des 21,4 % de 12 h 59 | 7,65 %, **21,1 %** |
| Tasse | channelling noté ; amertume au regard de 12 h 59, goût à la north star | **un peu d'amertume**, moins qu'à 12 h 59 ; pas de channelling signalé |

### 25 novembre, 9 h 07 — `261125-091246`

**Contexte.** Écran et sensors **0.5.14**, cible débit « aucune »,
pression seule à 9,0 bar, **Philos au chiffre 28**, deux crans plus fin
que le 24/11. Consigne à 92 °C, remplissage à 100 %, Cozy Chocolate
torréfié le **21 octobre** (35 jours), paquet ouvert le 18 novembre avec
le Philos (7 jours), single espresso, porte-filtre sans fond, **7,55 g de
grains à l'entrée et 7,5 g sortis du moulin**, cible 20 g, anticipation
de 1,0 g. Infusion guidée. Pas de TDS. Boîtier de l'écran à 33,6 °C et
37,6 %.

**Préparation.** Depuis les infusions avec channelling, David transfère
la mouture avec un accessoire de sa conception qui centre le
porte-filtre, l'entonnoir et la coupelle du moulin : le porte-filtre se
pose à l'envers sur la coupelle et l'ensemble se retourne. Avant, la
coupelle était vidée dans le panier. WDT ensuite dans les deux cas.

**Observé par David.** Les premières secondes sont propres, puis le
filet se décale d'un coup, **un peu de vapeur sort** et un **gros
channelling** suit. **Goût un peu fade, un peu amer, aucune acidité.**

**Routine** : guide ouvert à 92,29 °C ; rinçage de 5,04 s, 27,7 ml,
31,8 g, pression maximale **0,23 bar**. Minimum de 87,0 °C pendant
l'attente, consigne déjà atteinte à la fin du rinçage ; porte-filtre en
place 338,1 s après la consigne ; préparation de 144,3 s. Tasse de
117,6 g. Balance perdue 15,1 s au total pendant le guide, jamais pendant
la capture ; elle lit 0,0 g au début de la capture.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,04 s | — | 0,13 → 0,31 bar |
| Remplissage | 8,04 s | 7,11 s, sur la pression | 38,6 ml (5,42 ml/s) | 0,31 → 0,90 bar |
| Pré-infusion | 15,15 s | **3,16 s, sur le poids** | 6,4 ml (2,03 ml/s) | 0,90 → 1,24 bar |
| Infusion | 18,31 s | 10,86 s | 31,7 ml | 8,53 bar max |

- **Le poids arrive pendant la pré-infusion** : 0,1 g au début de
  l'infusion, à 1,24 bar, qui arrête la pré-infusion avant ses 4 s.
- **Première goutte (0,3 g) à 18,92 s, à 1,35 bar**, 46,2 ml, **0,61 s
  après le début de l'infusion**, avec le 22/11 à 13 h 33 (+0,57 s) la
  plus précoce de la série.
- **Résistance faible dès la première seconde.** Pression divisée par le
  débit en tasse sur une seconde glissante : 2,0 à 2,8 bar·s/g pendant la
  montée (1,4 à 6,3 bar), 3,0 à 4,4 de +6 à +10 s. Sur la même lecture,
  la north star est à 5 à 8 bar·s/g dès +3 s, le 22/11 à 13 h 47 à 5 à 7,
  et le 23/11 à 12 h 59 à 4 à 6. Aucune phase de forte résistance ne
  précède une rupture.
- **Seuil de 8 bar à 25,68 s**, 7,37 s après le début de l'infusion, avec
  11,4 g en tasse ; maximum de 8,53 bar à 28,79 s. La rampe dure 4,5 s,
  la pression seule 5,4 s ; jamais `flow` ni `flow_floor`.
- **Plateau** (de 27,68 à 28,97 s) : 8,46 ± 0,05 bar, 2,33 g/s,
  2,18 ml/s, pompe à 82–83 %, 3 288 tr/min, glissement 3,29 ml/s :
  **3,63 bar·s/g**. Du seuil de 8 bar à l'arrêt : **2,35 g/s** en tasse,
  2,42 ml/s en amont.
- **19,6 g à l'arrêt de la pompe**, **21,6 g final**, **2,0 g de
  gouttes**, ratio 2,88 sur 7,5 g. Pompe en marche 21,08 s ; **10,25 s de
  la première goutte à l'arrêt**.
- **Après l'arrêt** (8,50 bar à 29,17 s) : 1 496 tr/min à 0,18 s,
  tachymètre à 0 à 0,48 s, **6,47 bar à 0,48 s**, puis 6,75 bar à 1,1 s
  et 9,31 bar en fin de capture, chaudière fermée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **25/11 9 h 07, Philos 28, 7,5 g, channelling** | 1,8 s | 4,6 s | 7,0 s | **10,4 s** |
  | 24/11 14 h 18, Philos 30, débit 1,40 g/s | 2,6 s | 5,7 s | 8,9 s | 14,5 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,77 °C au départ, +0,06 °C pendant le
remplissage, **−1,14 °C pendant la pré-infusion** ; 91,38 °C au début de
l'infusion, 91,06 à 93,12 °C pompe en marche ; 91,15 °C à l'arrêt.
**Tasse : 91,69 °C, −0,31 °C sous la consigne.** La vapeur vue par
David ne vient pas d'une surchauffe : un jet de channelling sous un
porte-filtre sans fond se pulvérise et fume.

**Lecture.**

- *Galette, mesuré.* Elle laisse passer dès le mouillage, à 1,2 bar, et
  ne monte jamais au-dessus de 4,4 bar·s/g. La rupture vue au milieu de
  l'infusion est l'élargissement d'un chemin ouvert dès le départ, pas une
  galette serrée qui lâche sous 9 bar : un cran trop fin retarderait la
  première goutte et ferait monter la pression vite, c'est l'inverse.
- *Même défaut à trois crans, mesuré.* 22/11 13 h 33 au 32 (+0,57 s,
  2,14 g/s), 23/11 9 h 08 au 30 (+0,88 s, 2,09 g/s, channelling), ce
  matin au 28 (+0,61 s, 2,33 g/s). Le cran ne le cause pas, et deux crans
  plus fin ne l'ont pas empêché.
- *Grains, déduit.* Torréfiés il y a 35 jours, paquet ouvert et refermé à
  chaque dose depuis 7 jours. La première goutte avance d'infusion en
  infusion depuis le 20/11 (+2,90, +2,03, +2,52, +2,70, +1,77, +2,13,
  +1,32, +1,12 s, hors ratés), et la résistance au 30 est passée de 6,4 à
  9,2 bar·s/g les 18 et 19/11 à 5,2 les 22 et 23/11. Un café qui dégaze
  moins gonfle moins au mouillage. Mais au même cran, des galettes saines
  (22/11 13 h 47, +2,13 s, 1,48 g/s) alternent avec des ratés, ce qu'une
  dérive de l'âge seul n'explique pas. Seul un paquet neuf au même cran
  départage.
- *Préparation, déduit.* Le transfert à l'envers est le seul changement
  de préparation qui coïncide avec les ratés. Le WDT doit en effacer
  l'effet, mais rien ne le vérifie encore ; alterner les deux méthodes à
  grains égaux le départagerait.
- *Rodage du moulin, observé par David.* Au premier réglage au 32 puis au
  30, un léger frottement, comme des meules à la limite du contact ; au
  28, aucun. Les meules se rodent et le zéro se déplace : un même chiffre
  moud plus gros qu'au début, ce qui va dans le sens de la baisse de
  résistance au 30. Le cran final pourrait finir vers 22 à 24.
- *Goût.* Fade, un peu amer, sans acidité : 2,33 g/s, nettement au-dessus
  des 1,7 g/s où les tasses de la Profitec GO devenaient plates. Pas de
  TDS pour dire si l'extraction a baissé.

Bilan de cette infusion par rapport à l'attendu du 24/11 à 14 h 18 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Firmware | 0.5.14 ; `regulation` à `pressure` après la montée, jamais `flow` ni `flow_floor` | 0.5.14 ; rampe 4,5 s puis pression 5,4 s : atteint |
| Moulin | chiffre 28 ; grains et dose sortie du moulin pesés | 28 ; 7,55 g de grains, 7,5 g sortis |
| Dose | 7,5 g sortis ; ratio = final / dose | 7,5 g ; ratio 2,88 |
| Balance | 0,0 g au début ; session guidée ou non | 0,0 g ; guidée ; perdue 15,1 s pendant le guide |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,90 bar, 5,42 ml/s : atteint |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé | **+0,61 s : la galette a cédé** |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | **8,46 bar**, pic à 8,53 bar |
| Résistance | 7 à 7,5 bar·s/g, 6 à 9 possibles ; sous 5,5, la galette a cédé | **3,63 bar·s/g : la galette a cédé** |
| Débit | 1,1 à 1,2 g/s depuis 8 bar | **2,35 g/s** |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | 6,47 bar à 0,48 s ; tachymètre à 0 à 0,48 s : atteint |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | **19,6 g** à l'arrêt, 21,6 g final |
| Arrivée | 18 g entre 18,5 et 21 s | **10,4 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée | **−0,31 °C** ; −1,14 °C en pré-infusion |
| Mesures | TDS ; extraction au regard des 21,1 % du 24/11 et de la north star | pas de TDS |
| Tasse | amertume et acidité au regard de la north star et du 19/11 à 14 h 54 ; channelling noté | **gros channelling** ; fade, un peu amer, aucune acidité |

**Décision** (David). On départage d'abord les grains : **ViCafé neuf**
à la prochaine infusion, au **chiffre 28**, avec le même transfert à
l'envers et le même WDT. Firmware 0.5.14, pression seule à 9,0 bar,
consigne 92 °C, dose de 7,5 g et cible de 20 g ne changent pas.

- *Galette saine* (première goutte à +1,8 s ou plus tard, résistance au
  plateau de 5,5 bar·s/g ou plus) : les vieux grains expliquaient les
  ratés. Le débit se lit alors au regard de 1,1 à 1,2 g/s ; le 28 se juge
  sur deux ou trois infusions avant de bouger le cran.
- *Galette qui cède encore* (première goutte avant +1,8 s ou résistance
  sous 5,5 bar·s/g) : les grains sont écartés, et l'infusion suivante
  passe au **chiffre 26**, ViCafé et préparation inchangés, pour la piste
  du rodage. Le transfert reste à départager ensuite.

**Prochaine infusion** : ViCafé neuf, Philos 28, le reste inchangé.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.14, pression seule à 9,0 bar, ViCafé neuf, Philos 28) |
| --- | --- |
| Grains | ViCafé ; date de torréfaction et jour d'ouverture notés |
| Moulin | chiffre 28 ; grains et dose sortie du moulin pesés |
| Préparation | transfert à l'envers puis WDT, comme le 25/11 |
| Dose | 7,5 g sortis du moulin ; ratio = final / dose |
| Balance | 0,0 g au début de la capture ; session guidée ou non |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance ; une fin sur le poids signale une galette qui laisse passer à 1,2 bar |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | 5,5 bar·s/g ou plus pour une galette saine ; 7 à 7,5 visés |
| Débit | 1,1 à 1,2 g/s depuis 8 bar visés ; au-dessus de 1,4 g/s à galette saine, le 28 ouvre trop pour ce café |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 18,5 et 21 s après le début de l'infusion (10,4 s le 25/11) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée |
| Mesures | TDS si possible |
| Tasse | channelling noté ; acidité et amertume au regard de la north star et du 25/11 (fade, un peu amer, sans acidité) |
