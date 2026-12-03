# Journal des infusions

Ce journal consigne l'analyse de chaque infusion capturée tant que le
firmware n'est pas stabilisé. Il couvre l'hydraulique (remplissage,
pré-infusion, montée, débit) autant que la chauffe. Il ne décrit pas les
lois ; il dit ce que chaque infusion a montré et ce qu'on règle ensuite. La façon de
capturer, d'analyser et d'écrire une entrée est dans
[methode-infusion.md](methode-infusion.md).

| Sujet | Document |
| --- | --- |
| Loi de chauffe pendant l'infusion, simulation, remboursement de la précharge | [chauffe-infusion.md](chauffe-infusion.md) |
| Régulation de la chaudière, sonde, journal thermique jusqu'au 4 octobre | [chauffe-chaudiere.md](chauffe-chaudiere.md) |
| Régulation au repos | [chauffe-repos.md](chauffe-repos.md) |
| Débit libre selon la puissance de pompe, choix de remplissage et de pré-infusion | [purge_sans_resistance.html](purge_sans_resistance.html) |
| Réglages (`filling.*`, `preinfusion.*`) et règles de fin de phase | [firmware.md](firmware.md) |

Les fichiers `captures/` sont locaux et ignorés par Git.

## Réglages en cours

Profil actif « single espresso » : **ViCafé neuf** à partir de l'infusion qui suit le 25 novembre à 9 h 07 (Cozy Chocolate du 15 au 25 novembre,
ViCafé du 29 octobre au 11 novembre), panier LM1 41 mm, **porte-filtre
sans fond**. Dernière configuration sauvegardée : `configs/261202-104419.json`
(schéma 14 ; `configs/261201-102721.json` et `configs/261129-133741.json` avant) ; les changements suivants sont lus dans les captures. Le profil
« turbo shot » et ses essais sont dans [turboshot.md](turboshot.md).
L'historique des réglages avant le 4 novembre est dans
`git show 7c17133:docs/journal-infusions.md`.

| Réglage | Valeur | Depuis |
| --- | --- | --- |
| Firmware | **écran et sensors 1.0.0** le 2/12 après 14 h 00 (machine terminée ; l'écran accepte une majeure 1) ; écran et sensors 0.5.21 le 2/12 (consigne de la MPB015) ; écran et sensors 0.5.20 le 30/11 à 7 h 58 (poids de la cellule moyenné sur ses quatre dernières conversions) ; écran et sensors 0.5.19 le 28/11 à 8 h 02 (pile de l'écran, `DESK_WITHOUT_SENSORS`) ; écran 0.5.18 et sensors 0.5.17 depuis le 27/11 à 10 h 22, sensors laissé en 0.5.17 (0.5.18 corrige surtout la pile de l'écran) (départ du guide sur une balance stable à zéro, goutte de pré-infusion comptée depuis la pré-infusion) ; à 15 h 01 le 26/11, écran 0.5.16 et sensors 0.5.17, l'écran 0.5.17 flashé étant revenu à 0.5.16 | 26 novembre, 14 h 03 pour 0.5.16 (écran 0.5.15 et sensors 0.5.14 le 25 novembre à 14 h 12, écran 0.5.14 le 25 novembre à 9 h 07, 0.5.8 le 17 novembre à 14 h 30 ; écran 0.5.4 et sensors 0.5.3 le 14 novembre, écran 0.4.28 au 11 novembre) |
| Pompe | **à engrenage MPB015** (0,36 ml/tour, 100 % = 2 500 tr/min), fuite interne ≈ 5,5 ml/s à 9 bar, plateau de 9 bar vers 46 à 47 % pour ≈ 1,5 ml/s ; aspiration plafonnée vers 7,4 ml/s, d'où 50 % au plus à basse pression. MPB003 du 14/11 au 1/12 (fuite ≈ 3,2 ml/s à 9 bar, plateau vers 66 à 71 %). Digmesa à 2 490 imp/L. Voir [pompe-engrenage.md](pompe-engrenage.md) | 2 décembre (MPB003 depuis le 14 novembre, vibratoire OLAB avant) |
| Balance | **cellule du bac** (NAU7802, 1 kg), voir [tray-with-scale.md](tray-with-scale.md) ; Acaia Lunar avant | 26 novembre, 14 h 03 |
| Dose | **7,5 g**, pesée à chaque infusion | 30 octobre ; pesée depuis le 2 novembre |
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 27** à partir de l'infusion qui suit le 30/11 à 7 h 58 (28 depuis le 27/11 à 14 h 41, moulin nettoyé avant le 30/11 ; 27 le 26/11 à 15 h 01 et le 27/11 à 10 h 22, 26 le 26/11 à 14 h 03, 32 par erreur à 14 h 12, 28 le 25/11 à 9 h 07, 30 et 32 avant) ; ViCafé depuis le 25/11 à 14 h 12, Cozy Chocolate avant. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | 8 s à 90 % | 4 octobre |
| Consigne | **90 °C** à partir de l'infusion qui suit le 30/11 à 14 h 04 | 30 novembre (92 °C du 17 novembre ; 90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | pompe à **40 %** (MPB015), fin à 0,8 bar (10 s au plus) | 2 décembre (100 % avec la MPB003 depuis le 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | pompe à **25 %** (MPB015, 50 % avec la MPB003 jusqu'au 1/12), **fin à 6 s, fin sur le poids désactivée** | infusion qui suit le 29/11 à 13 h 19 (fin à 4 s ou au premier poids en tasse depuis le 5 octobre, 7 h 59) |
| Infusion | pompe jusqu'à **60 %** (MPB015, 100 % avec la MPB003 jusqu'au 1/12), cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **0,5 g** avant la cible à partir de l'infusion qui suit le 29/11 à 13 h 19 (1,0 g depuis le 4 novembre après 9 h 44, 1,5 g du 31 octobre) ; **sans cible débit** à partir de l'infusion qui suit le 01/12 à 9 h 38 (1,30 g/s depuis l'infusion qui suit le 27/11 à 14 h 41 ; aucune du 24/11 à 14 h 18 au 27/11 à 14 h 41) | cible depuis le 1er novembre, 13 h 31 |
| Purge | pompe à **50 %** (MPB015), 10 s au plus (lu dans `configs/261202-104419.json`) | 2 décembre (100 % avec la MPB003) ; 15 s depuis la configuration du 25/11 ; 100 % et 30 s dans celle du 20/11 ; 80 % et 10 s au plus du 24 octobre, 10 h 22 |
| Machine | fermée (panneaux posés), filtre ECM Aqua Aroma Crema dans le réservoir ; état final. Remplissage à 70 % : 2,9 à 3,3 ml/s avec la vibratoire, 3,6 ml/s avec la MPB003 | 10 octobre |

Depuis l'écran 0.4.22, la capture (schéma v3) enregistre les versions du
firmware et le profil utilisé.

## Synthèse

Valeurs du rapport (définitions dans [methode-infusion.md](methode-infusion.md#grandeurs-relevées)). « NTC tasse » est dans le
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
| **15/11 21 h 41**, **pompe à engrenage MPB003**, Cozy Chocolate, remplissage à 70 %, 9,05 bar·s/g, pic à 9,92 bar | **10,08 s, 36,1 ml, 0,48 bar**, 3,59 ml/s | 3,96 s, 8,4 ml, échéance | 67,1 ml | 6,6 s | 18,2 s, 0,99 g/s, 1,17 ml/s | 20,7 g | 91,72 °C |
| **16/11 11 h 29**, écran 0.5.5 (Kd 7,5), **deux crans plus gros**, 6,72 bar·s/g, plateau oscillant, très bon | **10,00 s, 36,1 ml, 0,46 bar**, 3,61 ml/s | 4,04 s, 8,4 ml, échéance | 63,5 ml | 7,6 s | 11,8 s, 1,27 g/s, 2,01 ml/s | 21,2 g | 92,90 °C |
| **16/11 15 h 02**, écran 0.5.6 (Kd 3 à la montée), **remplissage à 100 %**, 8,28 bar·s/g | 5,58 s, 30,5 ml, 0,91 bar, 5,47 ml/s | 4,13 s, 8,4 ml, échéance | 42,6 ml | 4,2 s | 15,9 s, 1,08 g/s, 1,14 ml/s | 20,6 g | 89,79 °C |
| **17/11 8 h 08**, 0.5.7 (vanne fermée avec la pompe), **consigne 92 °C**, 7,4 g, 5,84 bar·s/g, très satisfait | 8,94 s, 50,6 ml, 0,87 bar, 5,66 ml/s | 3,27 s, 6,4 ml, goutte | 58,2 ml | 5,6 s | 9,2 s, 1,49 g/s, 1,66 ml/s | 20,7 g | **96,57 °C** |
| **17/11 14 h 30**, 0.5.8 (vanne fermée sous 7,5 bar), 7,6 g, hors guide, 5,50 bar·s/g, **MPB003 validée au goût** | 8,41 s, 47,4 ml, 0,90 bar, 5,63 ml/s | 3,78 s, 8,0 ml, goutte | avant l'infusion, sans tare | 5,4 s | 8,6 s, 1,61 g/s, 1,64 ml/s | 21,6 g | 94,03 °C |
| 18/11 8 h 16, 7,5 g, guidée, 6,29 bar·s/g, rinçage à 9,04 bar, dernier jour de l'ancien moulin | 6,68 s, 36,5 ml, 0,89 bar, 5,47 ml/s | 2,16 s, 4,8 ml, goutte | 42,2 ml | 5,9 s | 8,8 s, 1,43 g/s, 1,46 ml/s | 21,3 g | 93,30 °C |
| **18/11 14 h 42**, **Mazzer Philos**, chiffre 30, 7,4 g, 6,42 bar·s/g, plus clair, sans amertume | 9,09 s, 51,8 ml, 0,92 bar, 5,70 ml/s | 4,03 s, 7,6 ml, échéance | 68,7 ml | 4,4 s | 13,0 s, 1,36 g/s, 1,43 ml/s | 21,1 g | 95,43 °C |
| 19/11 9 h 42, chiffre 30, 9,19 bar·s/g, extraction 21,9 % | 6,58 s, 36,5 ml, 0,87 bar, 5,56 ml/s | 4,12 s, 8,0 ml, échéance | 55,0 ml | 3,7 s | 19,6 s, 0,97 g/s, 1,03 ml/s | 20,9 g | 94,03 °C |
| 19/11 14 h 54, chiffre 30, tassage soigné, 8,34 bar·s/g, un peu amer | 7,49 s, 42,2 ml, 0,89 bar, 5,63 ml/s | 4,02 s, 7,6 ml, échéance | 59,4 ml | 4,0 s | 17,5 s, 1,05 g/s, 1,10 ml/s | 20,5 g | 95,75 °C |
| **20/11 7 h 47**, **chiffre 32**, 6,20 bar·s/g, extraction 21,1 %, **north star** | 5,95 s, 32,9 ml, 0,93 bar, 5,54 ml/s | 3,92 s, 7,2 ml, échéance | 48,2 ml | 4,5 s | 12,3 s, 1,38 g/s, 1,44 ml/s | 21,2 g | 93,95 °C |
| 20/11 14 h 02, écran 0.5.10, 7,4 g, 4,05 bar·s/g, bon | 7,05 s, 39,8 ml, 0,90 bar, 5,64 ml/s | 4,03 s, 7,6 ml, échéance | 52,6 ml | 6,6 s | 5,4 s, 2,11 g/s, 2,23 ml/s | 21,7 g | 94,83 °C |
| **20/11 14 h 27**, **cible débit 1,25 g/s**, consigne de 7,7 à 3,3 bar, extraction 21,4 % | 6,80 s, 37,8 ml, 0,84 bar, 5,55 ml/s | 4,01 s, 8,0 ml, échéance | 52,2 ml | jamais (7,71 bar max) | — (18 g à 13,1 s) | 21,3 g | 93,98 °C |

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
pour celles du 10 au 11 novembre, `git show 2c2f8c2:docs/journal-infusions.md`
pour celles du 15 au 18 novembre à 8 h 16, `git show 10bac6f:docs/journal-infusions.md`
pour celles du 18 novembre à 14 h 42 au 20 novembre à 14 h 27. Les chiffres de chaque infusion restent dans la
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


### Du 15 au 18 novembre — pompe à engrenage MPB003, arrêt de la vanne

Cozy Chocolate à l'ancien moulin, single espresso, porte-filtre sans
fond, 7,4 à 7,6 g, cible 20 g, anticipation de 1,0 g. La MPB003 remplace
la vibratoire le 14 ([pompe-engrenage.md](pompe-engrenage.md)) ; écran et
sensors passent de 0.5.4 à 0.5.8.

- Le 15, première infusion à la MPB003 : galette serrée (9,05 bar·s/g),
  plateau de 9 bar à ± 0,05 bar par 66 à 71 % et une fuite interne de
  3,17 ml/s, comme contre l'OPV. **Pic à 9,92 bar** : la régulation réglée
  sur la vibratoire coupe trop tard. Remplissage à 70 % fini sur
  l'échéance à 0,48 bar. Premier TDS au DiFluid R2 : 7,63 à 7,75 %, 21,1 à
  21,4 %. Mouture desserrée de deux crans.
- Le 16 à 11 h 29, écran 0.5.5 (PI à chaque mesure, Kd = 7,5 %/(bar/s)) :
  6,72 bar·s/g, mais **le plateau oscille** de 7,3 à 9,7 bar, pompe par
  à-coups. Le remplissage finit encore sur l'échéance : c'est la pompe, pas
  la galette. Les rinçages montrent que **le Digmesa sous-comptait la
  vibratoire** : ses volumes de remplissage et de goutte ne servent plus de
  référence. Goût **« dans les meilleurs cafés »**, acidulé et fruité,
  21,5 %. Modèle pompe + galette calé sur les deux captures
  (`simulate_brew_pressure.py`) : Kd limité à la montée et ramené à 3.
- Le 16 à 15 h 02, écran 0.5.6 (Kd = 3 à la seule montée) et
  **remplissage à 100 %** : pic à 9,05 bar, plateau à ± 0,08 bar ;
  remplissage fini sur la pression en 5,58 s, à 5,47 ml/s. La durée du
  remplissage, chauffe à 90 %, explique une part de la montée de la NTC
  (+1,33 °C contre +2,6 à +3,2 °C sur 10 s). De l'eau reste sur la
  galette : la vanne attendait l'arrêt du tachymètre et le groupe se
  vidait vers 6,5 bar. Très bon, un peu moins acide, tasse à 89,79 °C,
  20,9 %.
- Le 17 à 8 h 08, 0.5.7 (vanne fermée avec la pompe) et **consigne de
  92 °C** : la purge aspire fort depuis ≈ 8,9 bar et la galette sort
  dégradée. Le plateau reste à 8,73 bar, l'intégrale n'ayant pas le temps
  de refermer l'écart. Tasse à +4,57 °C, sans cause établie. Très
  satisfait.
- Le 17 à 14 h 30, 0.5.8 (vanne fermée quand le groupe passe sous 7,5 bar,
  au plus tard 1 s après la consigne à 0) : fermeture entre 0,48 et
  0,61 s, chaudière fermée à 6,74 bar, 2,3 g de gouttes. Hors guide.
  **MPB003 validée au goût.**
- Le 18 à 8 h 16, réglages inchangés : 6,29 bar·s/g, fermeture entre 0,60
  et 0,73 s, plateau à 8,83 bar, tasse à +1,30 °C en routine guidée.
  Rinçage à 9,04 bar, sans cause établie. Ces infusions servent de
  référence au réglage du Mazzer Philos, en service à partir de 14 h 42.

### Ce qui reste établi au 18 novembre

| Sujet | Acquis |
| --- | --- |
| Pompe | MPB003 : plateau de 9 bar vers 66 à 73 % pour 1 à 1,6 ml/s, fuite interne ≈ 3,1 ml/s ; validée au goût |
| Régulation | PI à chaque mesure, Kd = 3 %/(bar/s) pendant la seule montée : pic vers 9,05 bar, plateau à ± 0,1 bar, 8,7 à 8,9 bar en fin d'infusion |
| Remplissage | à 100 %, fin sur la pression vers 0,9 bar, 5,5 à 5,7 ml/s ; le Digmesa sous-comptait la vibratoire |
| Arrêt | vanne fermée sous 7,5 bar (0.5.8) : fermeture vers 0,5 à 0,7 s, ≈ 6,3 à 6,7 bar dans la chaudière fermée, ≈ 2 g de gouttes |
| Concentration | 20,9 à 21,6 % d'extraction sur les quatre relevés au DiFluid R2 |

### Du 18 au 20 novembre — Mazzer Philos, du chiffre 30 au 32, premières cibles débit

Cozy Chocolate, single espresso, porte-filtre sans fond, 7,4 à 7,5 g,
cible 20 g, anticipation de 1,0 g, consigne 92 °C, pression seule à
9,0 bar sauf le 20 à 14 h 27. Coupelle vidée dans le panier, puis WDT.
Écran et sensors 0.5.8, puis 0.5.9 et 0.5.10 le 20.

- Le 18 à 14 h 42, **première infusion au Philos, chiffre 30** :
  6,42 bar·s/g, à 2 ou 3 % de la référence de l'ancien moulin ; goutte
  tardive (+3,17 s). Plus clair, sans amertume, filet centré.
- Le 19, au même chiffre : **9,19 bar·s/g** à 9 h 42 (extraction
  21,9 %), 8,34 à 14 h 54 avec un tassage soigné, un peu amer. Au même
  chiffre et à préparation égale, **43 % d'écart** entre deux galettes ;
  David y voit le tassage, rien ne le mesure. Chiffre 32, le 31 sauté.
- Le 20 à 7 h 47, **chiffre 32 : 6,20 bar·s/g**, 1,38 g/s depuis 8 bar,
  18 g à 16,2 s, tasse à +1,95 °C, extraction 21,1 % ; noisette, sans
  amertume, acidité contenue. **North star** de David : les infusions
  suivantes s'y comparent. Pour lui, la pression seule est l'idéal quand
  la galette est régulière ; le débit sert à masquer sa dispersion.
- Le 20 à 14 h 02, 0.5.10, 7,4 g : **4,05 bar·s/g**, 2,11 g/s, bon.
  La dose n'explique qu'une petite part de l'écart ; la consigne n'est pas
  atteinte faute d'intégrale (8,6 bar au plateau).
- Le 20 à 14 h 27, **première cible débit, 1,25 g/s** en cascade sur le
  PI de pression : la consigne descend de 7,7 à 3,3 bar sans ramener le
  débit à la cible, la galette s'ouvrant plus vite qu'elle ne suit.
  Extraction 21,4 %, un peu plus acide. Décision : 0.5.11, boucle de
  débit plus réactive.

## Entrées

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

### 25 novembre, 14 h 12 — `261125-141735`

**Contexte.** Écran **0.5.15** (affichage des critères de pré-infusion
corrigé, rien ne change dans la machine), sensors 0.5.14, cible débit
« aucune », pression seule à 9,0 bar, **Philos au chiffre 32** : David a tourné la
bague dans le mauvais sens, quatre chiffres plus gros que le matin au lieu
de rester au 28. Consigne à
92 °C, remplissage à 100 %. **ViCafé**, première infusion de ce café au
Philos ; **torréfié vers le 10 novembre** (15 jours) : le paquet ne porte
que la date limite (MHD) du 10 août 2027, et le site de ViCafé la place
9 mois après la torréfaction ; paquet ouvert le jour même. Single
espresso, porte-filtre sans fond, transfert à l'envers puis WDT, **7,6 g
de grains à l'entrée et 7,2 g sortis du moulin** : David a nettoyé le
moulin au changement de café, et les 0,4 g retenus se voient parce
qu'aucun reste du café précédent n'est poussé dans la dose. Cible 20 g,
anticipation de 1,0 g. Infusion guidée. Pas de TDS. Boîtier de l'écran à
35,0 °C et 31,8 %.

**Observé par David.** Infusion toujours très rapide, **gros
channelling**, **galette en soupe** après l'infusion. David y voit un
remplissage ou une pré-infusion qui détrempe la galette. **Goût plutôt
amer, peu d'acidité**, peut-être masquée par l'amertume.

**Routine** : guide ouvert à 89,08 °C ; rinçage de 5,03 s, 27,7 ml,
27,2 g, pression maximale 0,28 bar. Minimum de 83,5 °C pendant l'attente,
consigne atteinte à la fin du rinçage ; porte-filtre en place **902,1 s**
après la consigne (338,1 s le matin) ; préparation de 136,5 s. Tasse de
115,6 g. Balance perdue 17,3 s au total pendant le guide, jamais pendant
la capture ; elle lit −0,1 g au début de la capture, −0,2 g pendant la
pré-infusion.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,24 → 0,32 bar |
| Remplissage | 8,01 s | 8,17 s, sur la pression | 45,0 ml (5,50 ml/s) | 0,32 → 0,85 bar |
| Pré-infusion | 16,18 s | **4,04 s, à l'échéance** | 7,6 ml (1,89 ml/s) | 0,85 → 1,28 bar |
| Infusion | 20,22 s | 8,54 s | 31,3 ml | **3,97 bar max** |

- **Rien ne traverse pendant la pré-infusion** : la balance reste à
  −0,2 g jusqu'au début de l'infusion, à 1,28 bar.
- **Première goutte (0,3 g) à 21,46 s, à 1,56 bar**, 54,6 ml, **1,24 s
  après le début de l'infusion**.
- **La pression n'atteint jamais 8 bar.** La rampe met la pompe à 100 %
  à 22,9 s (+2,7 s) et l'y laisse jusqu'à l'arrêt : 4 336 à 4 394 tr/min,
  ≈ 4,1 ml/s au Digmesa. La pression plafonne à **3,97 bar à 26,01 s**,
  puis retombe à 3,64 bar à l'arrêt. `regulation` reste à `ramp` les
  8,3 s de l'infusion : la consigne de 9 bar n'est jamais approchée.
- **Résistance d'environ 1 bar·s/g.** Le script ne trouve pas de plateau.
  Pression moyenne divisée par le débit en tasse, par seconde, estimée à
  la main sur la capture : 2,9 à 3,1 bar·s/g pendant la montée (22 à
  24 s), **1,05 à 1,23 bar·s/g de 24 à 28 s**, 0,78 la dernière seconde.
  C'est 3,6 bar·s/g ce matin, 5,98 le 22/11 à 13 h 47, 6,20 pour la north
  star.
- **De 10 à 18 g : 2,12 s, soit 3,8 g/s** en tasse.
- **19,2 g à l'arrêt de la pompe**, **23,0 g final**, **3,8 g de
  gouttes**, ratio 3,19 sur 7,2 g. Pompe en marche 20,65 s ; 7,30 s de la
  première goutte à l'arrêt.
- **Après l'arrêt** (3,64 bar à 28,76 s) : tachymètre à 0 à 0,66 s,
  2,10 bar à 0,66 s, puis 3,03 bar en fin de capture.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **25/11 14 h 12, ViCafé, Philos 32, 7,2 g** | 2,7 s | 4,5 s | 6,3 s | **8,4 s** |
  | 25/11 9 h 07, Cozy Chocolate, Philos 28, 7,5 g | 1,8 s | 4,6 s | 7,0 s | 10,4 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,88 °C au départ, **+1,73 °C pendant le
remplissage**, −0,14 °C pendant la pré-infusion ; 93,97 °C au début de
l'infusion, 92,38 à 95,86 °C pompe en marche, 95,51 °C à l'arrêt. **Tasse
: 95,48 °C, +3,48 °C sur la consigne**, dans la plage attendue mais la
plus chaude depuis le 18/11. La NTC monte de 1,5 °C pendant l'infusion,
chauffe coupée ; les infusions précédentes la voient baisser ou rester
stable. Ce n'est pas expliqué : le débit de 4 ml/s, le double des
infusions précédentes, brasse peut-être la chaudière vers la sonde,
hypothèse non vérifiée.

**Lecture.**

- *Galette, mesuré.* Ce n'est pas une galette qui cède : elle n'oppose
  presque rien dès le début. À 100 % de pompe, elle ne monte pas au-dessus
  de 4 bar, à environ 1 bar·s/g, trois fois et demie moins que ce matin et
  le niveau des turbo shots à 15 g du 26/10 (1,10 bar·s/g). La soupe et le
  channelling suivent : une galette qui passe 3,8 g/s ne se tient pas.
- *Mouillage, mesuré (hypothèse de David).* Le remplissage et la
  pré-infusion sont ceux des galettes saines : même pression (0,85 →
  1,28 bar, contre 0,93 → 1,32 bar pour la north star), même durée de
  pré-infusion, et rien en tasse avant l'infusion. Les 45,0 ml de
  remplissage sont dans la plage des infusions MPB003 (28,1 à 49,0 ml) ;
  le 19/11 à 14 h 54 en a pris 42,2 et tenait 8,34 bar·s/g. Le mouillage
  n'a donc rien de nouveau ; il ne détrempe une galette que si la mouture
  est trop grosse pour tenir de toute façon. Rien ne mesure ici l'effet
  d'un puck screen.
- *Dose, estimé.* 7,2 g au lieu de 7,5 g, soit 4 % de moins. À résistance
  proportionnelle à la dose, la règle du script, 7,5 g donneraient
  ≈ 1,1 bar·s/g : la dose n'explique pas l'écart. Rien ne sépare non plus
  ses effets de ceux du café, mais le café en pèse l'essentiel.
- *Cran, déduit.* Trois choses changent à la fois depuis le matin : le
  café, le cran (28 → 32) et la dose (7,5 → 7,2 g). Le cran suffit à
  expliquer l'écart : de 3,6 à environ 1,0 bar·s/g sur quatre chiffres,
  c'est ≈ ×1,4 par chiffre, proche du ×1,5 par cran de l'ancien moulin sur
  le ViCafé (7,7 → 5,0 bar·s/g le 5/11). Au même chiffre 32, la north star
  sur le Cozy Chocolate tenait 6,20 bar·s/g, avec des grains torréfiés
  depuis 30 jours et un paquet ouvert depuis 2 jours. Rien ne sépare l'effet du café de celui du cran.
- *Nettoyage du moulin, hypothèse non vérifiée.* Si les meules ont été
  démontées, le zéro de la bague a pu bouger. Le changement de cran
  suffit à expliquer la mesure sans cette hypothèse.
- *Grains du Cozy Chocolate.* Le test prévu n'a pas eu lieu : le ViCafé
  au chiffre 28 reste à faire. La règle « galette qui cède encore → 26 »
  ne s'applique pas. À ×1,4 à 1,5 par chiffre, revenir de 32 à 28
  multiplierait la résistance par 4 à 5, soit ≈ 4 à 5 bar·s/g si le
  ViCafé se comporte comme le Cozy Chocolate ; c'est une estimation.
- *Goût.* Amer, peu d'acidité, à 3,8 g/s et 95,5 °C en tasse. Le
  channelling extrait trop sur quelques chemins et trop peu ailleurs ;
  rien ne départage cela de la chauffe sans TDS.

Bilan de cette infusion par rapport à l'attendu du 25/11 à 9 h 07 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Grains | ViCafé ; date de torréfaction et jour d'ouverture notés | ViCafé torréfié vers le 10/11 (MHD au 10 août 2027, moins 9 mois) ; ouvert le 25/11 |
| Moulin | chiffre 28 ; grains et dose sortie du moulin pesés | **32**, bague tournée dans le mauvais sens ; 7,6 g de grains, 7,2 g sortis, moulin nettoyé |
| Préparation | transfert à l'envers puis WDT, comme le 25/11 | inchangée |
| Dose | 7,5 g sortis du moulin ; ratio = final / dose | **7,2 g** ; ratio 3,19 |
| Balance | 0,0 g au début de la capture ; session guidée ou non | −0,1 g ; guidée ; perdue 17,3 s pendant le guide |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,85 bar, 5,50 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance ; une fin sur le poids signale une galette qui laisse passer à 1,2 bar | 4,04 s à l'échéance : atteint |
| Mouillage | première goutte à +2,0 à +3,7 s ; avant +1,8 s, la galette a cédé | **+1,24 s** |
| Pression | plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | **3,97 bar au plus, jamais 8 bar** |
| Résistance | 5,5 bar·s/g ou plus pour une galette saine ; 7 à 7,5 visés | **≈ 1,0 à 1,2 bar·s/g**, estimée sans plateau |
| Débit | 1,1 à 1,2 g/s depuis 8 bar visés | **3,8 g/s de 10 à 18 g** |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | sans objet, arrêt à 3,64 bar ; tachymètre à 0 à 0,66 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | 19,2 g à l'arrêt, **23,0 g final** (3,8 g de gouttes) |
| Arrivée | 18 g entre 18,5 et 21 s après le début de l'infusion | **8,4 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C ; perte de la NTC en pré-infusion notée | +3,48 °C ; −0,14 °C en pré-infusion |
| Mesures | TDS si possible | pas de TDS |
| Tasse | channelling noté ; acidité et amertume au regard de la north star et du 25/11 | **gros channelling, galette en soupe** ; amer, peu d'acidité |

**Décision** (David). **Chiffre 26** à la prochaine infusion, ViCafé,
préparation inchangée. David veut partir d'une mouture trop fine pour
ouvrir ensuite : une infusion lente se règle plus facilement qu'une
galette sans résistance. Écran 0.5.15, sensors 0.5.14, pression seule à
9,0 bar, consigne 92 °C, dose de 7,5 g et cible de 20 g ne changent pas.

Attendus estimés : de 32 à 26, six chiffres à ×1,4 à 1,5 chacun
multiplient la résistance par 7,5 à 11, soit environ 7 à 11 bar·s/g depuis
≈ 1,0. Au plateau de 8,6 à 8,9 bar, cela donne 0,8 à 1,2 g/s.

**Prochaine infusion** : ViCafé, Philos 26, 7,5 g, le reste inchangé.

| Point | Attendu (prochaine infusion, écran 0.5.15, sensors 0.5.14, pression seule à 9,0 bar, ViCafé, Philos 26) |
| --- | --- |
| Moulin | chiffre 26 ; grains et dose sortie du moulin pesés ; rétention attendue proche de 0 maintenant que le moulin est amorcé au ViCafé |
| Préparation | transfert à l'envers puis WDT |
| Dose | 7,5 g sortis du moulin ; ratio = final / dose |
| Balance | 0,0 g au début de la capture ; session guidée ou non |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance |
| Mouillage | première goutte à +2,0 à +4,0 s ; avant +1,8 s, la galette a cédé |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | 7 à 11 bar·s/g estimés ; au-dessus de 7,5, la mouture est trop fine comme voulu et s'ouvre ensuite ; sous 5,5, la galette a cédé ou le ViCafé demande encore plus fin |
| Débit | 0,8 à 1,2 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final |
| Arrivée | 18 g entre 18 et 26 s après le début de l'infusion (8,4 s le 25/11 à 14 h 12) |
| Chauffe | tasse entre +0,1 et +4,6 °C |
| Mesures | TDS si possible |
| Tasse | channelling et état de la galette notés ; amertume et acidité au regard du 25/11 à 14 h 12 (amer, peu d'acidité) |

### 26 novembre, 14 h 03 — `261126-140647`

**Contexte.** Écran et sensors **0.5.16** : **première infusion pesée par
la cellule du bac** (NAU7802, 1 kg, voir
[tray-with-scale.md](tray-with-scale.md)), l'Acaia Lunar n'est plus
cherchée. Pression seule à 9,0 bar, consigne 92 °C, remplissage à 100 %,
cible 20 g, anticipation de 1,0 g. ViCafé, **Philos au chiffre 26**,
transfert à l'envers puis WDT. **7,55 g de grains** à l'entrée ; la dose
sortie du moulin n'a pas été pesée, David l'estime entre 7,5 et 7,6 g
(analyse à `--dose-g 7.55`). Infusion guidée. Pas de TDS. Boîtier de
l'écran à 32,0 °C et 39,4 %.

**Observé par David.** Cran 26 « apparemment trop fin », ce qu'il
cherchait : refermer pour pouvoir ouvrir ensuite. **Aucun channelling.**
**Goût bien plus acide, sans amertume.**

**Routine** : guide ouvert à 89,98 °C ; rinçage de 5,00 s, 26,9 ml,
**32,9 g** (27,2 g pour 27,7 ml à la Lunar le 25/11), pression maximale
0,55 bar. Minimum de 82,0 °C pendant l'attente ; porte-filtre en place
**347,7 s** après la consigne ; préparation de 120,3 s. Tasse de 118,2 g.
Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,25 → 0,34 bar |
| Remplissage | 8,00 s | 8,30 s, sur la pression | 45,8 ml (5,51 ml/s) | 0,34 → 0,89 bar |
| Pré-infusion | 16,30 s | **0 s, sautée** | — | — |
| Infusion | 16,30 s | 27,77 s | 38,2 ml | 0,89 → 8,98 bar (9,20 max) |

- **Pré-infusion sautée par le bruit de la cellule.** La capture lit
  −0,5 g jusqu'au départ de la pompe, la balance passe à 0,0 g à 8,2 s,
  puis oscille entre −0,1 et +0,2 g pendant tout le remplissage, pompe à
  100 %, rien en tasse. À la fin du remplissage elle lit 0,1 g, le seuil
  de la première goutte (+0,1 g) : l'infusion démarre aussitôt, sans les
  4 s à 50 %. Même cas que le 29/10 à 9 h 19 à la Lunar (−0,1 → 0,0 g).
- **Première goutte : le repère du script (0,3 g à 17,60 s, 1,09 bar,
  +1,30 s) est du bruit** : la lecture reste entre 0,1 et 0,4 g jusqu'à
  22 s. La montée régulière commence vers **22,0 à 22,2 s, après 8 bar**
  (21,73 s), soit ≈ +5,8 s après le début de l'infusion ; c'est une
  lecture de la courbe, pas une mesure du script.
- **8 bar à 21,73 s**, +5,42 s après le début de l'infusion (rampe 4,5 s),
  0,1 g en tasse. Pic à **9,20 bar à 24,04 s**, puis plateau à
  8,93 ± 0,09 bar.
- **Résistance de 10,36 bar·s/g** (10,29 ramenée à 7,5 g) au plateau, de
  23,74 à 43,92 s : 0,86 g/s en tasse, 0,80 ml/s au Digmesa, pompe à 59
  à 67 %, 2 338 tr/min, glissement de 3,10 ml/s. C'est ≈ 1,0 la veille au
  chiffre 32, 3,6 au chiffre 28 sur le Cozy Chocolate, 6,20 pour la north
  star.
- **Depuis 8 bar : 22,35 s, 0,93 g/s** en tasse, 0,79 ml/s en amont.
  Phase « infusion » de 27,77 s.
- **Arrêt de la pompe à 44,08 s, 20,9 g lus**, pour un arrêt prévu à
  19,0 g. La lecture accélère dans la dernière demi-seconde, pompe en
  marche et pression stable à 8,9 bar : 16,6 g à 43,6 s, 17,4 g à 43,8 s,
  18,4 g à 43,9 s, 20,9 g à 44,1 s, soit 5 à 12 g/s contre 0,86 g/s au
  plateau et un Digmesa qui ne bouge pas.
- **Poids après l'arrêt : inexploitable en l'état.** La lecture monte de
  20,9 à **31,6 g à 47,1 s** (≈ 3,5 g/s), **tombe de 10,5 g en 0,15 s**
  (20,3 g à 47,4 s), remonte vite (23,4 g à 48,2 s) puis lentement jusqu'à
  **28,0 g en fin de capture**, encore en hausse. Le script prend le
  maximum : « 31,6 g final, 10,7 g de gouttes, ratio 4,18 » ne décrivent
  pas la tasse. Ratio à l'arrêt : 2,77 ; en fin de capture : 3,71.
- **Après l'arrêt**, la pression ne retombe pas comme les jours
  précédents : 8,06 bar à 0,5 s, tachymètre à 0 à 0,52 s, minimum de
  6,60 bar à 0,8 s, puis **remontée jusqu'à 8,49 bar en fin de capture**,
  pompe et chauffe coupées (3,64 → 2,10 → 3,03 bar le 25/11 à 14 h 12).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **26/11 14 h 03, ViCafé, Philos 26, 7,55 g, cellule du bac** | 7,7 s | 16,3 s | 21,6 s | **27,6 s** |
  | 25/11 14 h 12, ViCafé, Philos 32, 7,2 g | 2,7 s | 4,5 s | 6,3 s | 8,4 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

  Le 18 g est lu à 43,9 s, pendant l'accélération de la lecture : il est
  sans doute un peu en avance sur la tasse.

**Thermique.** NTC à 92,18 °C au départ, 93,06 °C au début de
l'infusion (le script ne sépare pas remplissage et pré-infusion quand la
pré-infusion manque), 91,45 à 93,59 °C pompe en marche, baisse de
0,73 °C, 92,23 °C à l'arrêt, 91,63 °C en fin de capture. **Tasse :
92,37 °C, +0,37 °C sur la consigne** (92,34 °C sur 20,7 g à
`analyze_hf_capture.py`, 92,83 °C pondérée par le volume). Plus de
montée de la NTC chauffe coupée comme le 25/11 à 14 h 12 : à 0,8 ml/s,
le brassage supposé la veille n'a pas lieu.

**Lecture.**

- *Mouture, mesuré.* 10,36 bar·s/g, dans les 7 à 11 estimés et
  au-dessus de 7,5 : trop fin comme voulu. Six chiffres font ×10 depuis
  ≈ 1,0, soit ≈ ×1,47 par chiffre, dans le ×1,4 à 1,5 retenu. Rien ne
  sépare l'effet du cran de celui de la dose (7,55 g contre 7,2 g, +5 %),
  mais la dose n'en pèse que ≈ 5 % à la règle du script.
- *Galette, mesuré.* Plateau stable (± 0,09 bar), pompe de 59 à 67 % sans
  dérive qui signalerait une galette qui cède, et aucun channelling vu par
  David.
- *Pré-infusion, mesuré.* Le seuil de +0,1 g est à la hauteur du bruit de
  la cellule pendant le remplissage à 100 %. Tant que ce seuil et ce bruit
  ne changent pas, la pré-infusion sur le poids se déclenchera au hasard.
  L'infusion a donc démarré sans le temps de mouillage à 50 %, ce qui
  change aussi le goût à comparer : deux réglages changent à la fois
  (cran et pré-infusion), et rien ne sépare leurs effets sur la tasse.
- *Poids à l'arrêt et après, hypothèses non vérifiées.* La cellule lit
  autre chose que la tasse à partir de 43,6 s : une lecture qui accélère
  pompe en marche puis chute de 10,5 g d'un coup n'est pas un écoulement.
  Pistes, aucune testée : un pont d'eau ou un contact entre la grille de
  la tasse et la grille extérieure, qui porte une part du poids puis
  cède (le risque que décrit
  [tray-with-scale.md](tray-with-scale.md#phase-2-drip-tray-scale-design-brief)) ;
  la tasse ou le porte-filtre qui touche ; l'eau de la vanne trois voies
  qui atteint la grille pesée. La pression qui reste au-dessus de 6,6 bar
  après l'arrêt pousse sans doute encore du café à travers une galette à
  10 bar·s/g, ce qui expliquerait une partie de la hausse lente jusqu'à
  28,0 g. Le vrai poids en tasse n'est pas connu.
- *Rinçage, à vérifier.* 32,9 g pour 26,9 ml, soit 1,22 g/ml, contre
  0,98 à la Lunar la veille. L'eau du rinçage tombe sur la grille sans
  tasse, une partie s'y attarde peut-être ; une calibration trop haute
  donnerait le même écart et gonflerait toutes les lectures. Une tasse
  pesée à la cuisine trancherait.
- *Goût.* Plus acide, sans amertume, sans channelling, à +0,37 °C contre
  +3,48 °C la veille. Avec une mouture plus fine, une infusion plus
  longue et sans pré-infusion, rien ne départage les causes sans TDS.

Bilan de cette infusion par rapport à l'attendu du 25/11 à 14 h 12 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 26 ; grains et dose sortie du moulin pesés | 26 ; 7,55 g de grains, **dose sortie non pesée** (7,5 à 7,6 g estimés) |
| Préparation | transfert à l'envers puis WDT | inchangée |
| Dose | 7,5 g sortis du moulin ; ratio = final / dose | 7,55 g de grains ; ratio **inconnu** (2,77 à l'arrêt, 3,71 en fin de capture) |
| Balance | 0,0 g au début de la capture ; session guidée ou non | −0,5 g, remise à 0,0 g au départ de la pompe ; guidée ; **cellule du bac** |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,89 bar, 5,51 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance | **sautée** (0,1 g de bruit de la cellule) |
| Mouillage | première goutte à +2,0 à +4,0 s | sans objet sans pré-infusion ; montée régulière vers +5,8 s, après 8 bar |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8 bar à +5,42 s ; plateau à 8,93 bar ; pic à 9,20 bar : atteint |
| Résistance | 7 à 11 bar·s/g ; au-dessus de 7,5, trop fin comme voulu | **10,36 bar·s/g** : trop fin comme voulu |
| Débit | 0,8 à 1,2 g/s depuis 8 bar | 0,93 g/s : atteint |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **8,06 bar à 0,5 s**, tachymètre à 0 à 0,52 s, 6,60 bar à 0,8 s puis remontée à 8,49 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt, 20,5 à 21,7 g final | **20,9 g lus à l'arrêt** ; final inconnu (31,6 g au maximum, 28,0 g en fin de capture) |
| Arrivée | 18 g entre 18 et 26 s après le début de l'infusion | **27,6 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C | +0,37 °C : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | channelling et état de la galette notés ; amertume et acidité au regard du 25/11 à 14 h 12 | aucun channelling ; **bien plus acide, sans amertume** |

**Décision** (David). **Chiffre 27** à la prochaine infusion, ViCafé,
préparation inchangée. **Tasse pesée à la cuisine** en fin d'infusion,
pour valider la cellule. **Écran 0.5.17** (commit `b1dd2e7`) :

- le guide ne lance l'infusion qu'une fois la balance stable à zéro
  (une seconde entre −0,3 et +0,3 g, étendue de 0,2 g au plus). Faute de
  quoi, il refait une tare 3 s après la première, puis lance quand même
  3 s plus tard ;
- la première goutte de la pré-infusion (+0,1 g, seuil inchangé) compte
  depuis le début de la pré-infusion, plus depuis le début du
  remplissage ;
- la fenêtre de stabilité du guide passe de 32 à 128 pesées : à 40 Hz,
  32 pesées ne couvraient que 0,8 s, et la tare à vide après le retrait de
  la tasse ne pouvait pas partir avec la cellule (lu dans le code, pas
  vérifié sur la machine).

Une nouvelle grille de tasse, plus éloignée de la grille extérieure, est
en impression. Si le saut de poids revient, on s'y intéressera. Consigne
92 °C, pression seule à 9,0 bar, dose de 7,5 g, cible de 20 g et
anticipation de 1,0 g ne changent pas. Deux choses changent à la fois, le
cran et la pré-infusion : la pré-infusion se lit sur sa durée et sur la
première goutte, le cran sur la résistance au plateau.

Attendus estimés : de 26 à 27, ÷1,4 à 1,5 sur 10,36 bar·s/g, soit 6,9 à
7,4 bar·s/g. Au plateau de 8,9 bar, cela donne 1,2 à 1,3 g/s.

**Prochaine infusion** : ViCafé, Philos 27, 7,5 g, écran 0.5.17.

| Point | Attendu (prochaine infusion, écran 0.5.17, pression seule à 9,0 bar, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains et dose sortie du moulin pesés |
| Préparation | transfert à l'envers puis WDT |
| Dose | 7,5 g sortis du moulin ; ratio = poids de la tasse pesée à la cuisine / dose |
| Départ | infusion lancée moins de 6,5 s après « démarrer » ; poids à ±0,3 g au début de la capture ; nombre de tares noté |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | **4 s à l'échéance**, sans fin sur le poids ; une fin sur le poids avec moins de 0,3 g en tasse veut dire que le bruit la termine encore |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | 6,9 à 7,4 bar·s/g estimés ; sous 5,5, la galette a cédé |
| Débit | 1,1 à 1,3 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s |
| Rendement | 19,0 à 19,3 g lus à l'arrêt ; tasse pesée entre 20,5 et 21,7 g de café ; la lecture de la cellule en fin de capture à ±0,5 g de la pesée |
| Balance | pas d'accélération de la lecture avant l'arrêt, ni de chute après (nouvelle grille) |
| Arrivée | 18 g entre 19 et 23 s après le début de l'infusion (27,6 s le 26/11) |
| Chauffe | tasse entre +0,1 et +4,6 °C |
| Mesures | TDS si possible |
| Tasse | channelling et galette notés ; acidité au regard du 26/11 à 14 h 03 (bien plus acide, sans amertume) |

### 26 novembre, 15 h 01 — `261126-150537`

**Contexte.** **Écran 0.5.16, sensors 0.5.17** : seul le sensors a été
flashé, et le sensors 0.5.17 ne change que la version. Le départ du guide
sur une balance stable et la référence de pré-infusion prise à son début
n'ont donc pas encore tourné. **Nouvelle grille de tasse**, plus loin de la
grille extérieure. Pression seule à 9,0 bar, consigne 92 °C, remplissage
à 100 %, cible 20 g, anticipation de 1,0 g. ViCafé, **Philos au
chiffre 27**, transfert à l'envers puis WDT, **7,3 g sortis du moulin**
(grains non communiqués). Infusion guidée. Pas de TDS. Boîtier de l'écran
à 38,6 °C et 29,8 %.

**Observé par David.** **Café pesé dans la tasse : 20,3 g.** **Moins
d'acidité, café intéressant, bon.** La grille reste assez proche de la
grille extérieure côté machine, mais l'espace est là. Elle tourne
facilement : il faut veiller à la remettre droite. Le goujon entre
`scale_tower` et `scale_adapter` devrait peut-être être plus long.

**Routine** : guide ouvert à 90,52 °C ; rinçage de 5,04 s, 28,1 ml,
16,7 g, pression maximale 0,14 bar. Minimum de 88,0 °C pendant
l'attente ; porte-filtre en place **665,1 s** après la consigne ;
préparation de 142,7 s. Tasse de 115,0 g. Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,12 s | — | 0,13 → 0,32 bar |
| Remplissage | 8,12 s | 9,31 s, sur la pression | 52,2 ml (5,61 ml/s) | 0,32 → 0,93 bar |
| Pré-infusion | 17,44 s | **3,92 s, à l'échéance** | 6,8 ml (1,74 ml/s) | 0,93 → 1,61 bar |
| Infusion | 21,36 s | 19,58 s | 30,5 ml | 1,61 → 8,92 bar (9,14 max) |

- **Départ** : la capture lit 0,45 g, puis la lecture revient en ≈ 1 s
  entre −0,1 et +0,1 g. C'est le cas que l'écran 0.5.17 ferait attendre.
  La lecture vaut −0,03 g au départ de la pompe, sans saut ensuite :
  elle reste entre −0,13 et +0,21 g pendant le remplissage, entre −0,02 et
  +0,06 g pendant la pré-infusion.
- **Pré-infusion à l'échéance**, rien en tasse. La référence du firmware
  0.5.16 (début du remplissage, −0,03 g) était juste cette fois.
- **Première goutte (0,3 g) à 24,73 s, à 6,42 bar**, 68,7 ml, **+3,38 s**
  après le début de l'infusion. *Correction du script* : jusqu'ici, la
  première goutte se cherchait dès le début de la capture, et les 0,45 g
  du départ la plaçaient à 0,00 s. Elle se cherche maintenant à partir du
  remplissage, avec un test. Le 26/11 à 14 h 03 n'est pas concerné (même
  17,60 s).
- **8 bar à 25,13 s** (+3,77 s, rampe 3,2 s), 0,8 g en tasse. Pic à
  **9,14 bar à 26,77 s**, puis plateau à 8,86 ± 0,06 bar.
- **Résistance de 7,26 bar·s/g** (**7,46 ramenée à 7,5 g**) de 27,21 à
  40,81 s : 1,22 g/s, 1,27 ml/s au Digmesa, pompe à 65 à 72 %,
  2 644 tr/min, glissement de 3,14 ml/s.
- **Depuis 8 bar : 15,81 s, 1,17 g/s** en tasse, 1,24 ml/s en amont.
- **19,3 g lus à l'arrêt de la pompe** (40,94 s), **20,6 g au maximum**,
  20,55 g en fin de capture, 1,4 g de gouttes. La lecture monte
  régulièrement jusqu'à 20,6 g à 1,4 s de l'arrêt, puis reste stable :
  **ni l'accélération ni la chute du 26/11 à 14 h 03**.
- **Cellule contre balance de cuisine : 20,55 g lus contre 20,3 g pesés**,
  +0,25 g, soit +1,2 %. Une partie peut être de l'eau restée sur la
  grille, qui ne part pas avec la tasse ; rien ne sépare cela d'une
  calibration un peu haute. Le rinçage n'apporte rien : 16,7 g pour
  28,1 ml aujourd'hui, 32,9 g pour 26,9 ml à 14 h 03, l'eau tombe sur la
  grille sans tasse.
- **Ratio 2,78** sur la tasse pesée (20,3 / 7,3), 2,82 au maximum de la
  cellule.
- **Après l'arrêt**, comme à 14 h 03 : 7,6 bar à 0,5 s, tachymètre à 0 à
  0,66 s, minimum de 6,07 bar à 0,66 s, puis **remontée à 8,29 bar en fin
  de capture**, pompe arrêtée. Le 25/11 à 14 h 12, la pression retombait
  à 2,10 bar puis remontait à 3,03 bar.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **26/11 15 h 01, ViCafé, Philos 27, 7,3 g** | 4,1 s | 8,5 s | 12,7 s | **18,7 s** |
  | 26/11 14 h 03, ViCafé, Philos 26, 7,55 g, sans pré-infusion | 7,7 s | 16,3 s | 21,6 s | 27,6 s |
  | 22/11 13 h 47, Philos 30, 7,4 g | 3,0 s | 6,2 s | 9,9 s | 14,8 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,18 °C au départ, −0,71 °C pendant le
remplissage, +0,47 °C pendant la pré-infusion ; 92,24 °C au début de
l'infusion, 91,78 à 94,94 °C pompe en marche, 93,04 °C à l'arrêt,
90,91 °C en fin de capture. **Tasse : 94,27 °C, +2,27 °C sur la
consigne** (94,25 °C sur 19,1 g à `analyze_hf_capture.py`, 92,94 °C
pondérée par le volume) ; +0,37 °C à 14 h 03. Boîtier à 38,6 °C, le plus
chaud de la journée (32,0 °C à 14 h 03).

**Lecture.**

- *Mouture, mesuré.* 7,46 bar·s/g ramenés à 7,5 g, dans les 6,9 à 7,4
  estimés, au bord haut. Un chiffre fait ÷1,39 (10,36 → 7,46, à dose
  ramenée), proche du ÷1,4 à 1,5 retenu. Au-dessus des 6,20 de la north
  star et dans les 7 à 7,5 visés.
- *Dose, mesuré.* 7,3 g au lieu de 7,5 g : la règle du script ramène la
  résistance à 7,5 g ; le ratio de 2,78 vient en partie de la dose plus
  faible.
- *Pré-infusion, mesuré.* Elle a duré son temps : sans le saut de la
  cellule du 26/11 à 14 h 03, la référence de 0.5.16 suffit. Le
  correctif de 0.5.17 reste à vérifier.
- *Grille, mesuré.* Aucune lecture anormale à l'arrêt ni après, et
  +0,25 g sur la pesée de cuisine. L'hypothèse d'un contact entre les
  grilles le 26/11 à 14 h 03 est compatible avec ce résultat, sans être
  prouvée : rien d'autre n'a changé côté balance.
- *Pression après l'arrêt, non expliqué.* Deux infusions de suite, la
  pression reste au-dessus de 6 bar et remonte, pompe et chauffe
  coupées. Ce sont les deux premières sous la cellule et les deux galettes
  les plus résistantes depuis le 22/11 ; rien ne sépare ces deux pistes.
- *Chauffe.* +2,27 °C contre +0,37 °C à 14 h 03, avec la même consigne.
  La NTC monte de 2,7 °C pendant l'infusion. Rien ne départage l'effet de
  la pré-infusion (absente à 14 h 03), du débit plus fort et du boîtier
  plus chaud.
- *Goût.* Moins acide qu'à 14 h 03, bon. Le cran (26 → 27), la
  pré-infusion retrouvée et la tasse plus chaude changent à la fois : rien
  ne sépare leurs effets sans TDS.

Bilan de cette infusion par rapport à l'attendu du 26/11 à 14 h 03 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains et dose sortie du moulin pesés | 27 ; 7,3 g sortis, grains non communiqués |
| Préparation | transfert à l'envers puis WDT | inchangée |
| Dose | 7,5 g ; ratio = tasse pesée / dose | **7,3 g** ; ratio 2,78 |
| Départ | infusion lancée moins de 6,5 s après « démarrer » ; ±0,3 g au début de la capture | **écran 0.5.16, non vérifié** ; 0,45 g au début de la capture |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,93 bar, 5,61 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, sans fin sur le poids | 3,92 s à l'échéance : atteint |
| Mouillage | première goutte à +2,0 à +4,0 s | +3,38 s : atteint |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,86 bar ; pic à 9,14 bar : atteint |
| Résistance | 6,9 à 7,4 bar·s/g | 7,26 (**7,46 ramenée à 7,5 g**) : atteint, au bord haut |
| Débit | 1,1 à 1,3 g/s depuis 8 bar | 1,17 g/s : atteint |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **7,6 bar à 0,5 s** ; tachymètre à 0 à 0,66 s ; remontée à 8,29 bar |
| Rendement | 19,0 à 19,3 g lus à l'arrêt ; 20,5 à 21,7 g pesés ; cellule à ±0,5 g de la pesée | 19,3 g ; **20,3 g pesés** ; cellule à +0,25 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune : atteint |
| Arrivée | 18 g entre 19 et 23 s | **18,7 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C | +2,27 °C : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | acidité au regard du 26/11 à 14 h 03 | moins acide, intéressant, bon |

Pas de décision après cette infusion : réglages inchangés, Philos 27,
attendus du 26/11 à 14 h 03 repris par l'infusion suivante.

### 27 novembre, 10 h 22 — `261127-102619`

**Contexte.** **Écran 0.5.18, sensors 0.5.17** : le départ du guide sur
une balance stable à zéro et la goutte de pré-infusion comptée depuis la
pré-infusion tournent pour la première fois. Pression seule à 9,0 bar,
consigne 92 °C, remplissage à 100 %, cible 20 g, anticipation de 1,0 g.
ViCafé, **Philos au chiffre 27**, transfert à l'envers puis WDT,
**7,7 g moulus, ramenés à 7,5 g à la cuillère** : David l'estime plus
proche de 7,6 g. Moudre 7,7 g pousse hors du moulin la rétention du
réglage précédent : le panier a plus de chances d'être tout entier au
chiffre 27. Le reste de la préparation, tassage compris, est inchangé.
Infusion guidée. **TDS mesuré.** Boîtier de l'écran à
32,8 °C et 34,5 %.

**Observé par David.** **Grosse résistance, infusion longue, aucun
channelling.** **Galette très dense : aucun café visible sous le panier
avant l'infusion.** **Café pesé dans la tasse : 20,1 g**, sur une balance
au dixième : entre 20,05 et 20,15 g. **Goût acide**,
compatible avec une mouture trop fine d'après son expérience, mais pas si
mal dans l'ensemble.

**Routine** : guide ouvert à 87,71 °C ; rinçage de 5,06 s, 27,7 ml,
33,8 g, pression maximale 0,29 bar. Minimum de 81,5 °C pendant
l'attente ; retour à la consigne en 210,8 s, porte-filtre en place
**721,5 s** après la consigne ; préparation de 197,2 s. Tasse de 116,1 g.
Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,09 s | — | 0,24 → 0,33 bar |
| Remplissage | 8,09 s | 7,92 s, sur la pression | 44,6 ml (5,63 ml/s) | 0,33 → 0,89 bar |
| Pré-infusion | 16,01 s | **4,11 s, à l'échéance** | 7,6 ml (1,86 ml/s) | 0,89 → 1,39 bar |
| Infusion | 20,12 s | 25,21 s | 30,1 ml | 1,39 → 8,92 bar (9,13 max) |

- **Départ** : 0,04 g au début de la capture, puis entre −0,10 et
  +0,10 g pendant le remplissage, entre −0,08 et +0,07 g pendant la
  pré-infusion. La capture ne date pas le lancement par rapport à
  l'appui sur « démarrer » (`start_pressed_ms` vaut 0 par construction) :
  le délai et le nombre de tares ne se lisent pas.
- **Pré-infusion à l'échéance**, rien en tasse : première pré-infusion
  avec la référence de 0.5.17, prise à son début.
- **Première goutte (0,3 g) à 24,37 s, à 8,78 bar**, 63,1 ml, **+4,25 s**
  après le début de l'infusion, après le seuil de 8 bar.
- **8 bar à 23,81 s** (+3,69 s, rampe 3,0 s), 0,1 g en tasse. Pic à
  **9,13 bar à 25,14 s**, puis plateau à 8,87 ± 0,06 bar. *Correction du
  script* : la cellule lisait −0,014 g au seuil, et le poids masqué
  laissait vides le poids au seuil et le débit depuis 8 bar. Le poids au
  seuil reprend maintenant la dernière lecture valide depuis le départ de
  la pompe, avec un test.
- **Résistance de 9,72 bar·s/g** (même valeur ramenée à 7,5 g ; **9,59**
  si la dose faisait 7,6 g) de 26,01 à 45,21 s : 0,91 g/s, 0,94 ml/s au
  Digmesa, pompe à 59 à 70 %, 2 421 tr/min, glissement de 3,09 ml/s.
- **Depuis 8 bar : 21,51 s, 0,89 g/s** en tasse, 0,91 ml/s en amont.
- **19,3 g lus à l'arrêt de la pompe** (45,33 s), sur la cible.
  **20,18 g en fin de capture.** Le poids final du script, 20,7 g, est
  une lecture isolée à 20,67 g à 46,96 s, entourée de 20,06 et 20,31 g ;
  les gouttes font plutôt 0,9 g que 1,4 g.
- **Cellule contre balance de cuisine : 20,18 g lus en fin de capture
  contre 20,1 g pesés**, +0,08 g, entre +0,03 et +0,13 g avec la
  résolution de la balance de cuisine (+0,25 g le 26/11 à 15 h 01).
- **Ratio 2,68** sur la tasse pesée (20,1 / 7,5).
- **TDS 7,98 %** (indice 1,34718, prisme à 23,9 °C, échantillon à
  23,7 °C), **extraction 21,4 %** sur la tasse pesée et 7,5 g ; 21,1 % à
  7,6 g. Premier TDS au Philos et à la cellule du bac.
- **Après l'arrêt**, troisième fois de suite : environ 7,4 bar à 0,5 s,
  tachymètre à 0 avant 0,65 s, minimum de 6,52 bar à 0,65 s, puis
  **remontée à 8,67 bar en fin de capture**, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **27/11 10 h 22, ViCafé, Philos 27, 7,5 g** | 5,7 s | 12,1 s | 17,4 s | **24,3 s** |
  | 26/11 15 h 01, ViCafé, Philos 27, 7,3 g | 4,1 s | 8,5 s | 12,7 s | 18,7 s |
  | 26/11 14 h 03, ViCafé, Philos 26, 7,55 g, sans pré-infusion | 7,7 s | 16,3 s | 21,6 s | 27,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,12 °C au départ, +0,27 °C pendant le
remplissage, +0,17 °C pendant la pré-infusion ; 93,13 °C au début de
l'infusion, 92,68 à 96,22 °C pompe en marche, 93,44 °C à l'arrêt,
91,22 °C en fin de capture. **Tasse : 95,15 °C, +3,15 °C sur la
consigne** (95,14 °C sur 19,2 g à `analyze_hf_capture.py`, 93,61 °C
pondérée par le volume) ; +2,27 °C le 26/11 à 15 h 01.

**Lecture.**

- *Mouture, mesuré.* 9,72 bar·s/g au même chiffre 27 que les 7,46 de la
  veille : +30 %, soit autant qu'un chiffre de bague (÷1,39 de 26 à 27).
  La dose, 7,5 à 7,6 g contre 7,3 g, est déjà ramenée par le script et
  n'explique que 0 à 1,3 % de l'écart. La préparation est la même.
  Restent, sans mesure qui les sépare : la rétention du moulin, le
  retrait de 0,2 g à la cuillère, qui ôte peut-être plutôt les particules
  grossières du dessus, et la répétabilité du moulin au même chiffre.
  D'après David, après un changement de chiffre, les un ou deux premiers
  cafés varient, sauf à moudre plus que la dose ou une dose à jeter. Le
  26/11 à 15 h 01 était le premier au 27, avec 7,3 g moulus : sa dose
  portait la rétention du chiffre 26, plus fin, ce qui irait dans le sens
  d'une résistance plus forte, pas plus faible ; la rétention n'agit
  peut-être pas que par la finesse. Aujourd'hui, 7,7 g moulus, la dose
  est plus sûrement au 27.
- *Extraction, mesuré.* 21,4 % pour une tasse acide. Rien à comparer au
  Philos : c'est le premier TDS depuis le changement de moulin.
- *Pré-infusion, mesuré.* À l'échéance avec la référence de 0.5.17 ; la
  goutte vient après le seuil de 8 bar, comme une galette plus serrée le
  donne.
- *Balance, mesuré.* À ±0,1 g de zéro jusqu'à l'infusion, +0,08 g sur la
  pesée de cuisine en fin de capture. Une seule lecture parasite après
  l'arrêt (20,67 g), qui gonfle le poids final du script. Avec le
  +0,25 g de la veille, **David considère la cellule validée** ; restent
  des détails de géométrie de la grille, secondaires.
- *Pression après l'arrêt, estimé.* Elle remonte encore au-dessus de
  8 bar, avec la galette la plus résistante des trois. Pour David, c'est
  probablement le moment où la vanne se ferme ; pas prioritaire.
- *Chauffe.* +3,15 °C, avec un boîtier à 32,8 °C : le boîtier chaud ne
  suffit pas à expliquer le +2,27 °C de la veille. La phase pompe en
  marche est plus longue (25,2 s contre 19,6 s) et la NTC y monte à
  96,22 °C.
- *Goût.* Acide, comme le 26/11 à 14 h 03, à une résistance (10,36) du
  même ordre ; moins acide le 26/11 à 15 h 01, à 7,46. Le lien entre
  résistance et acidité tient sur ces trois infusions, sans TDS aux deux
  premières.

Bilan de cette infusion par rapport à l'attendu du 26/11 à 14 h 03 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains et dose sortie du moulin pesés | 27 ; 7,7 g sortis, ramenés à 7,5 g |
| Préparation | transfert à l'envers puis WDT | inchangée |
| Dose | 7,5 g ; ratio = tasse pesée / dose | 7,5 g (7,6 g estimés par David) ; ratio 2,68 |
| Départ | infusion lancée moins de 6,5 s après « démarrer » ; ±0,3 g au début de la capture ; tares notées | **délai et tares non lisibles dans la capture** ; 0,04 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,89 bar, 5,63 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, sans fin sur le poids | 4,11 s à l'échéance : atteint |
| Mouillage | première goutte à +2,0 à +4,0 s | **+4,25 s** |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,87 bar ; pic à 9,13 bar : atteint |
| Résistance | 6,9 à 7,4 bar·s/g | **9,72 bar·s/g** : non atteint |
| Débit | 1,1 à 1,3 g/s depuis 8 bar | **0,89 g/s** : non atteint |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s | **≈ 7,4 bar à 0,5 s** ; tachymètre à 0 avant 0,65 s ; remontée à 8,67 bar |
| Rendement | 19,0 à 19,3 g lus à l'arrêt ; 20,5 à 21,7 g pesés ; cellule à ±0,5 g de la pesée | 19,3 g ; **20,1 g pesés** ; cellule à +0,08 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune ; une lecture isolée à 20,67 g |
| Arrivée | 18 g entre 19 et 23 s | **24,3 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C | +3,15 °C : atteint |
| Mesures | TDS si possible | **7,98 %, extraction 21,4 %** |
| Tasse | acidité au regard du 26/11 à 14 h 03 | acide, pas si mal ; aucun channelling |

**Décision** (David). **Chiffre 28**, déjà réglé, à la prochaine
infusion, ViCafé ; préparation (7,7 g moulus ramenés à 7,5 g, tassage) et
le reste inchangés. **Sensors reste en 0.5.17** : 0.5.18 corrige surtout
la pile de l'écran. La pression qui remonte après l'arrêt attend. Une seule chose change : le cran,
qui se lit sur la résistance au plateau.

Attendus estimés : un chiffre fait ÷1,39 de 26 à 27, soit 7,0 bar·s/g
depuis les 9,72 d'aujourd'hui, ou 5,4 depuis les 7,46 de la veille. Au
même chiffre, deux jours de suite ont donné un écart de 30 % : la
fourchette garde les deux, **5,2 à 7,5 bar·s/g**. Au plateau de 8,9 bar,
cela donne 1,2 à 1,7 g/s, et 18 g entre 14 et 19 s après le début de
l'infusion.

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g.

| Point | Attendu (prochaine infusion, écran 0.5.18, sensors 0.5.17, pression seule à 9,0 bar, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; 7,7 g moulus, ramenés à 7,5 g ; premier café au 28, la rétention du 27 peut encore s'y mêler |
| Préparation | transfert à l'envers puis WDT |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance ; une fin sur le poids avec la première goutte est possible si la galette cède |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar |
| Résistance | 5,2 à 7,5 bar·s/g estimés ; sous 4,5, la galette a cédé |
| Débit | 1,2 à 1,7 g/s depuis 8 bar |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s ; la remontée après l'arrêt notée |
| Rendement | 19,0 à 19,3 g lus à l'arrêt ; tasse pesée entre 20,0 et 20,8 g ; cellule en fin de capture à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 14 et 19 s après le début de l'infusion (24,3 s le 27/11) |
| Chauffe | tasse entre +0,1 et +4,6 °C |
| Mesures | TDS ; extraction sur la tasse pesée |
| Tasse | channelling et galette notés ; acidité au regard du 27/11 à 10 h 22 (acide, pas si mal) |

### 27 novembre, 14 h 41 — `261127-144337`

**Contexte.** Écran 0.5.18, sensors 0.5.17, comme à 10 h 22. Pression
seule à 9,0 bar, consigne 92 °C, remplissage à 100 %, cible 20 g,
anticipation de 1,0 g. ViCafé, **Philos au chiffre 28**, premier café à
ce chiffre ; **7,7 g moulus, ramenés à 7,5 g** à la cuillère ; transfert à l'envers puis WDT,
tassage inchangé. Infusion guidée. **Tasse non pesée à la cuisine**
(oubli) : le rendement ne se lit que sur la cellule. **Pas de TDS** : le
R2 ne répondait pas en BLE au moment de la mesure. Boîtier de l'écran à
38,9 °C et 31,3 %.

**Observé par David.** **Très bon goût, « ça me convient ».** Rien de
signalé sur le filet ni sur la galette.

**Routine** : guide ouvert à 91,78 °C ; rinçage de 5,07 s, 27,3 ml,
31,2 g, pression maximale 0,29 bar. Consigne retrouvée dès la fin du
rinçage, minimum de 87,6 °C pendant l'attente ; porte-filtre en place
**670,4 s** après la consigne ; préparation de 270,0 s. Tasse de 115,5 g.
Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,10 s | — | 0,24 → 0,33 bar |
| Remplissage | 8,10 s | 9,01 s, sur la pression | 50,6 ml (5,62 ml/s) | 0,33 → 0,87 bar |
| Pré-infusion | 17,11 s | **4,03 s, à l'échéance** | 7,2 ml (1,79 ml/s) | 0,87 → 1,63 bar |
| Infusion | 21,14 s | 14,17 s | 27,7 ml | 1,63 → 8,84 bar (8,93 max) |

- **Départ** : 0,03 g au début de la capture, entre −0,02 et +0,12 g
  pendant la précharge, à ±0,02 g pendant le remplissage et la
  pré-infusion.
- **Pré-infusion à l'échéance**, rien en tasse.
- **Première goutte (0,3 g) à 23,57 s, à 3,45 bar**, 63,1 ml,
  **+2,43 s** après le début de l'infusion, avant le seuil de 8 bar.
  Marge de remplissage : 12,5 ml.
- **8 bar à 25,06 s** (+3,92 s, rampe 3,0 s), 1,8 g en tasse. Pic à
  **8,93 bar à 26,22 s**, plateau à 8,80 ± 0,04 bar.
- **Résistance de 4,98 bar·s/g** (même valeur ramenée à 7,5 g) de 27,08
  à 35,12 s : 1,77 g/s, 1,75 ml/s au Digmesa, pompe à 72 à 78 %,
  2 936 tr/min, glissement de 3,15 ml/s.
- **Depuis 8 bar : 10,24 s, 1,69 g/s** en tasse, 1,72 ml/s en amont.
- **19,1 g lus à l'arrêt de la pompe** (35,30 s), sur la cible.
  **20,46 g en fin de capture.** Le poids final du script, 20,7 g, est
  une lecture isolée à 20,69 g à 38,19 s, entourée de 20,35 et 20,29 g ;
  les gouttes font plutôt 1,4 g que 1,6 g.
- **Ratio 2,73** sur la cellule en fin de capture (20,46 / 7,5) ; pas
  de pesée de cuisine pour le recouper (+0,08 g et +0,25 g sur les deux
  précédentes).
- **Après l'arrêt** : 6,54 bar à 0,5 s, tachymètre à 0 à 0,5 s, minimum
  de 6,54 bar, puis **remontée continue jusqu'à 7,97 bar** en fin de
  capture, pompe arrêtée ; 8,67 bar à 10 h 22.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **27/11 14 h 41, ViCafé, Philos 28, 7,5 g** | 3,4 s | 6,2 s | 9,3 s | **13,7 s** |
  | 27/11 10 h 22, ViCafé, Philos 27, 7,5 g | 5,7 s | 12,1 s | 17,4 s | 24,3 s |
  | 26/11 15 h 01, ViCafé, Philos 27, 7,3 g | 4,1 s | 8,5 s | 12,7 s | 18,7 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,13 °C au départ, **+1,48 °C pendant le
remplissage** (+0,27 °C à 10 h 22), +0,04 °C pendant la pré-infusion ;
94,15 °C au début de l'infusion, 92,64 à 96,71 °C pompe en marche,
95,89 °C à l'arrêt, 93,67 °C en fin de capture. **Tasse : 96,11 °C,
+4,11 °C sur la consigne** (96,10 °C sur 19,1 g à
`analyze_hf_capture.py`, 94,40 °C pondérée par le volume) ; +3,15 °C à
10 h 22.

**Lecture.**

- *Mouture, mesuré.* 4,98 bar·s/g au chiffre 28 contre 9,72 au 27 le
  matin : ÷1,95 pour un chiffre, plus que le ÷1,39 de 26 à 27. Contre
  les 7,46 du 26/11 à 15 h 01 au 27, c'est ÷1,50. L'écart de 30 % entre
  les deux infusions au 27 tient encore : on ne sait pas lequel des deux
  représente le chiffre 27. La dose, 7,5 g dans les deux cas, ne
  l'explique pas, ni la préparation, la même. Premier café au 28 : la rétention venait du 27, plus
  fin, et irait vers une résistance plus forte, pas plus faible.
- *Galette, mesuré.* Au-dessus du seuil de 4,5 qui dirait une galette
  cédée, avec un plateau stable (±0,04 bar) et rien de signalé par
  David. La première goutte revient avant 8 bar (+2,43 s), comme quand
  la galette est moins serrée.
- *Rapprochement avec la north star, mesuré.* 4,98 contre 6,20 bar·s/g,
  18 g à 13,7 s contre 16,2 s : un peu plus rapide que le 20/11 à
  7 h 47, avec un goût que David trouve très bon. Sans TDS, l'extraction
  ne se compare pas aux 21,4 % du matin.
- *Chauffe, mesuré.* +4,11 °C, dans la fourchette mais près du haut.
  La NTC monte de 1,48 °C pendant le remplissage, contre 0,27 °C le
  matin, et le boîtier est à 38,9 °C contre 32,8 °C. Rien ne sépare les
  deux ici ; hypothèse non testée : la chauffe à la sortie du guide,
  la consigne étant retrouvée dès la fin du rinçage.
- *Pression après l'arrêt, mesuré.* Quatrième fois de suite qu'elle
  remonte, ici jusqu'à 7,97 bar, moins haut qu'avec la galette serrée du
  matin (8,67).

Bilan de cette infusion par rapport à l'attendu du 27/11 à 10 h 22 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; 7,7 g moulus, ramenés à 7,5 g | 28 ; 7,7 g moulus, ramenés à 7,5 g |
| Préparation | transfert à l'envers puis WDT | inchangée |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose | 7,5 g ; **tasse non pesée** ; 2,73 sur la cellule |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | 0,03 g, au plus +0,12 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,87 bar, 5,62 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids | 4,03 s à l'échéance : atteint |
| Mouillage | première goutte à +2,0 à +4,0 s | +2,43 s : atteint |
| Pression | 8 bar atteint ; plateau de 8,6 à 8,9 bar ; pic sous 9,4 bar | 8,80 bar ; pic à 8,93 bar : atteint |
| Résistance | 5,2 à 7,5 bar·s/g ; sous 4,5, la galette a cédé | **4,98 bar·s/g** : juste sous la fourchette, au-dessus de 4,5 |
| Débit | 1,2 à 1,7 g/s depuis 8 bar | 1,69 g/s : atteint |
| Arrêt | 6,1 à 6,8 bar à 0,5 s, fermeture entre 0,4 et 0,75 s ; remontée notée | 6,54 bar à 0,5 s, tachymètre à 0 à 0,5 s : atteint ; remontée à 7,97 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 20,0 et 20,8 g ; cellule à ±0,3 g de la pesée | 19,1 g : atteint ; **pas de pesée** ; 20,46 g sur la cellule |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune ; une lecture isolée à 20,69 g |
| Arrivée | 18 g entre 14 et 19 s | **13,7 s**, juste avant |
| Chauffe | tasse entre +0,1 et +4,6 °C | +4,11 °C : atteint |
| Mesures | TDS ; extraction sur la tasse pesée | **pas de TDS** (R2 introuvable) |
| Tasse | channelling et galette notés ; acidité au regard du 27/11 à 10 h 22 | **très bon**, convient à David ; rien de signalé |

**Décision** (David). **Chiffre 28 gardé**, ViCafé, 7,7 g moulus
ramenés à 7,5 g, préparation inchangée. **Régulation au débit activée**,
cible **vers 1,2 ou 1,3 g/s** (`brew.target_flow_g_s`, valeur exacte
choisie par David au réglage), plafond de 9,0 bar. Première infusion au
débit depuis 0.5.14 : la régulation ne prend la main qu'après la
première goutte **et** 8,1 bar, et sa consigne ne descend pas sous
6 bar. Une seule chose change : la cible débit ; le cran est le même
qu'aujourd'hui.

Attendus estimés, sur la résistance d'aujourd'hui (4,98 bar·s/g) : à
1,30 g/s la consigne descend vers 6,5 bar ; à 1,20 g/s, vers 6,0 bar,
soit le plancher. Si la galette perd de la résistance quand la pression
baisse (−25 % le 24/11 de 7 à 4,4 bar ; ici le débit monte déjà de 1,65
à 1,85 ml/s au plateau à 8,8 bar), la consigne touche le plancher de
6 bar et le débit reste au-dessus de la cible, vers 1,3 à 1,5 g/s.
Durée : environ 4 s jusqu'à 8,1 bar avec 2 g en tasse, puis 17 g à
1,2–1,3 g/s, soit 18 g vers 16 à 18 s après le début de l'infusion,
sous l'échéance de 27 s.

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g, cible débit 1,2 ou
1,3 g/s.

| Point | Attendu (prochaine infusion, écran 0.5.18, sensors 0.5.17, cible débit 1,2 ou 1,3 g/s, plafond 9,0 bar, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; 7,7 g moulus, ramenés à 7,5 g ; deuxième café au 28 |
| Préparation | transfert à l'envers puis WDT |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion |
| Montée | 8,1 bar atteint vers +4 s, pic sous 9,4 bar ; la régulation passe à `flow` juste après (instant du démarrage au débit noté) |
| Consigne | descend de 9 vers 6,0 à 6,5 bar ; temps en `flow_floor` noté ; plancher touché si la galette faiblit |
| Résistance | 4,5 à 5,5 bar·s/g au début du débit ; sa baisse jusqu'à l'arrêt notée (−25 % le 24/11 sans plancher) |
| Débit | `cup_flow_g_s` à ±0,1 g/s de la cible hors plancher ; 1,2 à 1,5 g/s en tasse depuis 8 bar |
| Arrêt | pression à l'arrêt vers 6 à 6,5 bar ; pression à 0,5 s et remontée notées (hors de la plage de 6,1 à 6,8 bar, qui suppose un arrêt près de 9 bar) |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 20,0 et 20,8 g ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 16 et 18 s après le début de l'infusion (13,7 s le 27/11 à 14 h 41) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse pendant le remplissage notée (+1,48 °C le 27/11 à 14 h 41) |
| Mesures | TDS ; extraction sur la tasse pesée |
| Tasse | goût au regard du 27/11 à 14 h 41 (très bon) ; channelling et galette notés |

### 28 novembre, 8 h 02 — `261128-081139`

**Contexte.** **Écran et sensors 0.5.19**, lus dans la capture (0.5.18
et 0.5.17 la veille) : la pile de l'écran et `DESK_WITHOUT_SENSORS`,
rien sur l'infusion. **Première infusion à la cible débit de 1,30 g/s**
(`brew.target_flow_g_s`), plafond de 9,0 bar. Consigne 92 °C,
remplissage à 100 %, cible 20 g, anticipation de 1,0 g. ViCafé,
**Philos au chiffre 28**, deuxième café à ce chiffre ; **7,75 g de grains
pour 7,5 g sortis du moulin**, sans retrait à la cuillère : la rétention
a fait l'écart (David l'estime plutôt à 7,6 g). **Préparation changée :
coupelle inclinée et tapotée au-dessus du panier**, au lieu du transfert
à l'envers ; WDT aux aiguilles ensuite, comme avant. Infusion guidée.
**Tasse pesée à la cuisine : 19,8 g.** Pas de TDS. **Salon à 44 %, point de
rosée 9,2 °C** ; extérieur à 91 %, rosée −1,3 °C. Boîtier de l'écran à
34,7 °C et 32,8 %.

**Observé par David.** **Grosse résistance de la galette**, qu'il
attribue peut-être à la météo. **D'expérience, le transfert à l'envers
donne une galette moins résistante que la coupelle inclinée et
tapotée**, alors que le WDT devrait aligner les deux. **Goût bon, peu
d'acidité, assez équilibré.**

**Routine** : guide ouvert à 90,32 °C ; rinçage de 5,05 s, 27,7 ml,
32,1 g, pression maximale 0,19 bar. Consigne retrouvée dès la fin du
rinçage, minimum de 85,6 °C pendant l'attente ; porte-filtre en place
**964,8 s** après la consigne ; préparation de 128,4 s. Tasse de 117,9 g.
Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,17 → 0,33 bar |
| Remplissage | 8,03 s | 6,68 s, sur la pression | 36,5 ml (5,47 ml/s) | 0,33 → 0,94 bar |
| Pré-infusion | 14,71 s | **4,10 s, à l'échéance** | 7,6 ml (1,86 ml/s) | 0,94 → 1,61 bar |
| Infusion | 18,80 s | 19,92 s | 28,9 ml | 1,61 → 8,14 bar (9,43 max) |

- **Départ** : 0,00 g au début de la capture, entre −0,13 et +0,18 g
  jusqu'à l'infusion.
- **Pré-infusion à l'échéance**, rien en tasse.
- **Première goutte (0,3 g) à 21,86 s, à 5,50 bar**, 51,8 ml,
  **+3,05 s** après le début de l'infusion, avant le seuil de 8 bar.
  Marge de remplissage : 15,3 ml (12,5 ml la veille).
- **8 bar à 22,69 s** (+3,88 s, rampe 3,1 s), 1,0 g en tasse. **Pic à
  9,43 bar à 23,29 s.**
- **Régulation** : rampe 3,1 s, pression 0,7 s, **débit 13,8 s**, jamais
  au plancher. Passage au débit à 22,87 s (+4,07 s), à 8,66 bar et 1,1 g.
  Le débit en tasse de la régulation reste entre 0,75 et 1,2 g/s jusqu'à
  30 s : **la consigne reste au plafond de 9,0 bar** de 22,9 à 30 s. Elle
  ne descend qu'ensuite, quand le débit approche la cible, jusqu'à
  **7,86 bar au plus bas** (37,5 s), 8,21 bar à l'arrêt.
- **Résistance de 7,26 bar·s/g** (même valeur ramenée à 7,5 g) de 24,79
  à 38,67 s, à 8,59 ± 0,34 bar : 1,18 g/s, 1,21 ml/s au Digmesa, pompe à
  63 à 71 %, 2 545 tr/min, glissement de 3,03 ml/s. La fenêtre mêle le
  plateau à 9 bar et la descente de la consigne. Au Digmesa, 1,13 ml/s à
  8,95 bar à 26 s, 1,33 ml/s à 8,07 bar à 38,5 s : la galette cède en
  cours d'infusion.
- **Depuis 8 bar : 16,04 s, 1,13 g/s** en tasse, 1,18 ml/s en amont.
- **19,1 g lus à l'arrêt de la pompe** (38,73 s), sur la cible.
  **19,97 g en fin de capture**, 20,0 g en poids final au script ;
  0,9 g de gouttes.
- **Ratio 2,64** sur la tasse pesée (19,8 / 7,5).
- **Cellule contre balance de cuisine : 19,97 g lus en fin de capture
  contre 19,8 g pesés**, +0,17 g (+0,08 g le 27/11 à 10 h 22).
- **Après l'arrêt** : ≈ 7,2 bar à 0,5 s (7,44 bar à 0,43 s, 6,63 à
  0,62 s), tachymètre à 0 à 0,62 s, minimum de 6,63 bar, puis
  **remontée à 7,96 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **28/11 8 h 02, Philos 28, coupelle inclinée, débit 1,30 g/s** | 3,8 s | 8,7 s | 12,8 s | **19,1 s** |
  | 27/11 14 h 41, Philos 28, transfert à l'envers, pression seule | 3,4 s | 6,2 s | 9,3 s | 13,7 s |
  | 27/11 10 h 22, Philos 27, transfert à l'envers, pression seule | 5,7 s | 12,1 s | 17,4 s | 24,3 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,05 °C au départ, **+0,61 °C pendant le
remplissage** (+1,48 °C la veille à 14 h 41), −0,39 °C pendant la
pré-infusion ; 92,55 °C au début de l'infusion, 92,36 à 94,44 °C pompe
en marche, 92,46 °C à l'arrêt, 89,95 °C en fin de capture. **Tasse :
93,66 °C, +1,66 °C sur la consigne** (93,65 °C sur 19,2 g à
`analyze_hf_capture.py`, 93,07 °C pondérée par le volume) ; +4,11 °C la
veille à 14 h 41.

**Lecture.**

- *Résistance, mesuré.* 7,26 bar·s/g au chiffre 28, contre 4,98 la
  veille au même chiffre : +46 %. Avant le passage de la consigne sous
  9 bar, la galette laisse passer moins de 1,2 g/s à 8,9 bar, comme une
  galette à plus de 7 bar·s/g : **la régulation au débit n'explique pas
  la résistance**, elle s'est comportée en pression seule tant que la
  galette était serrée. Sa descente de 9,0 à 7,86 bar abaisse plutôt la
  résistance de la fenêtre.
- *Causes possibles, non séparées.* Trois choses changent avec la
  régulation, et aucune mesure ne les sépare : la **coupelle inclinée et
  tapotée** au lieu du transfert à l'envers, la **dose sans retrait à la
  cuillère** (le retrait, la veille, ôtait peut-être les grossières du
  dessus) et la **météo**. Le premier café au 28 portait la rétention du
  27, plus fin, et c'est lui qui est le plus rapide. Au même chiffre, le
  Philos a déjà donné 30 % (chiffre 27, 26 et 27/11) et 43 % d'écart
  (chiffre 30, 18 et 19/11) à préparation égale : l'écart du jour en est
  à peine au-dessus.
- *Transfert, hypothèse non testée.* L'observation de David va dans le
  sens de l'écart. Mécanismes possibles : en tapotant, les fines
  descendent vers le fond (ségrégation par vibration) et le lit se tasse ;
  si les aiguilles brassent surtout le dessus et à l'horizontale, une
  couche de fines reste contre la grille du panier et freine le débit. Le
  retournement dépose le lit d'un bloc, moins tassé. Seule une
  alternance des deux méthodes à cran et dose égaux les départage ; les
  ratés au transfert à l'envers des 25 et 26/11 montrent qu'il faut
  plusieurs infusions par méthode.
- *Météo, estimé.* Salon à 44 %, point de rosée 9,2 °C, plus sec que les
  48 à 51 % (rosée 11,2 à 11,9 °C) relevés du 19 au 23/11. Sur ces
  relevés, la résistance varie de 6,20 à 9,19 bar·s/g sans suivre
  l'humidité : aucun lien mesuré.
- *Régulation au débit, mesuré.* Pour 1,30 g/s à 7,26 bar·s/g, il
  faudrait ≈ 9,4 bar : au-dessus du plafond de 9,0 bar. La consigne tient
  donc le plafond, puis descend quand la galette cède. Le pic de 9,43 bar
  vient de la montée, 0,6 s après le seuil de 8 bar, avant toute action
  du débit.
- *Chauffe, mesuré.* +1,66 °C, la plus basse depuis le 26/11, avec une
  hausse de 0,61 °C au remplissage (1,48 la veille) et 965 s sur le
  groupe après la consigne. Une phase pompe en marche de 19,9 s contre
  14,2 s.
- *Goût, observé.* Bon, peu d'acidité, assez équilibré, à 7,26 bar·s/g
  et 1,13 g/s : moins acide que les galettes de 9,72 et 10,36 bar·s/g
  des 26 et 27/11, en pression seule. Le lien entre résistance et
  acidité ne tient donc pas seul ; la consigne descendue sous 9 bar en
  fin d'infusion est l'autre différence, sans mesure qui la sépare.
- *Pression après l'arrêt, mesuré.* Cinquième remontée de suite, ici à
  7,96 bar, comme la veille (7,97).

Bilan de cette infusion par rapport à l'attendu du 27/11 à 14 h 41 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; 7,7 g moulus, ramenés à 7,5 g ; deuxième café au 28 | 28 ; **7,75 g de grains, 7,5 g sortis, sans retrait** |
| Préparation | transfert à l'envers puis WDT | **coupelle inclinée et tapotée**, puis WDT |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose | 7,5 g ; ratio 2,64 sur 19,8 g pesés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | 0,00 g, −0,13 à +0,18 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,94 bar, 5,47 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids | 4,10 s à l'échéance : atteint |
| Mouillage | première goutte à +2,0 à +4,0 s | +3,05 s : atteint |
| Montée | 8,1 bar vers +4 s, pic sous 9,4 bar ; passage à `flow` juste après | passage à +4,07 s, à 8,66 bar ; **pic à 9,43 bar** |
| Consigne | de 9 vers 6,0 à 6,5 bar ; temps au plancher noté | **au plafond jusqu'à 30 s, 7,86 bar au plus bas** ; jamais au plancher |
| Résistance | 4,5 à 5,5 bar·s/g au début du débit ; baisse notée | **7,26 bar·s/g** : non atteint ; débit amont de 1,13 à 1,33 ml/s |
| Débit | `cup_flow_g_s` à ±0,1 g/s de la cible hors plancher ; 1,2 à 1,5 g/s depuis 8 bar | **0,75 à 1,2 g/s jusqu'à 30 s** ; **1,13 g/s** depuis 8 bar : non atteint |
| Arrêt | vers 6 à 6,5 bar ; pression à 0,5 s et remontée notées | **8,14 bar à l'arrêt** ; ≈ 7,2 bar à 0,5 s ; remontée à 7,96 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 20,0 et 20,8 g ; cellule à ±0,3 g | 19,1 g : atteint ; **19,8 g pesés**, juste sous la plage ; cellule à +0,17 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune |
| Arrivée | 18 g entre 16 et 18 s | **19,1 s** |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse au remplissage notée | +1,66 °C : atteint ; +0,61 °C au remplissage |
| Mesures | TDS ; extraction sur la tasse pesée | **pas de TDS** |
| Tasse | goût au regard du 27/11 à 14 h 41 ; channelling et galette notés | **bon, peu d'acidité, assez équilibré** ; grosse résistance |

**Décision** (David). **Rien ne change** à la prochaine infusion, la
deuxième du jour : Philos 28, 7,75 g de grains pour 7,5 g sortis, **même
transfert (coupelle inclinée et tapotée)** puis WDT, cible débit
1,30 g/s. Elle sépare le moment de la journée, à méthode égale, de la
méthode de transfert. **Le 29/11, deux infusions au transfert à
l'envers**, matin et après-midi : les deux méthodes auront chacune un
matin et un après-midi, au même cran et à la même dose.

Attendus estimés : au même chiffre, le Philos a varié de 30 à 43 % à
préparation égale ; autour des 7,26 bar·s/g de ce matin, cela donne
**5,5 à 9,5 bar·s/g**. Au-dessus de ≈ 6,9 bar·s/g (9,0 bar / 1,30 g/s),
la consigne reste au plafond jusqu'à ce que la galette cède, comme ce
matin ; en dessous, elle descend vers 1,30 g/s, à ≈ 7,2 bar pour
5,5 bar·s/g. Débit de 1,0 à 1,35 g/s depuis 8 bar, 18 g entre 16 et 22 s.
Si l'après-midi donne une galette nettement plus rapide (sous
6 bar·s/g), le moment de la journée compte, comme le 27/11 (9,72 le
matin, 4,98 l'après-midi).

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g, coupelle inclinée et
tapotée, cible débit 1,30 g/s.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.19, cible débit 1,30 g/s, plafond 9,0 bar, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; 7,75 g de grains, 7,5 g sortis ; troisième café au 28 |
| Préparation | coupelle inclinée et tapotée, puis WDT, comme le 28/11 à 8 h 02 |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion |
| Montée | passage à `flow` vers +4 s ; pic sous 9,5 bar (9,43 le 28/11 à 8 h 02) |
| Consigne | au plafond tant que la galette dépasse ≈ 6,9 bar·s/g ; plus bas notée ; temps au plancher noté |
| Résistance | 5,5 à 9,5 bar·s/g ; débit amont au début et à la fin du débit noté (1,13 → 1,33 ml/s le 28/11) |
| Débit | 1,0 à 1,35 g/s depuis 8 bar ; `cup_flow_g_s` à ±0,1 g/s de la cible quand la consigne n'est pas au plafond |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées (8,14, ≈ 7,2 et 7,96 bar le 28/11) |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 19,6 et 20,8 g ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 16 et 22 s après le début de l'infusion (19,1 s le 28/11 à 8 h 02) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse pendant le remplissage notée |
| Mesures | TDS si possible ; extraction sur la tasse pesée |
| Tasse | goût au regard du 28/11 à 8 h 02 (bon, peu d'acidité, équilibré) ; channelling et galette notés |

### 28 novembre, 14 h 51 — `261128-145613`

**Contexte.** Écran et sensors 0.5.19, comme le matin. Cible débit
1,30 g/s, plafond de 9,0 bar, consigne 92 °C, remplissage à 100 %, cible
20 g, anticipation de 1,0 g. ViCafé, Philos au chiffre 28, troisième café
à ce chiffre ; **8,05 g de grains, 7,8 g sortis du moulin, ramenés à
7,5 g à la cuillère** (0,3 g retirés ; le matin, 7,5 g sortis sans
retrait). Coupelle inclinée et tapotée, puis WDT, comme le matin.
Infusion guidée. **Premier café sur le bac et les deux grilles
réimprimés** (taquets des rails et cheminée sans TPU, voir
[tray-with-scale.md](tray-with-scale.md)). **Tasse pesée à la cuisine :
19,7 g** (David écrit aussi 19,6 g). Pas de TDS. Boîtier de l'écran à 31,2 °C et 39 %.

**Observé par David.** **Infusion cohérente avec celle du matin.**
**Accélération en cours d'infusion**, prise en charge par la régulation au
débit, fin vers 6 à 7 bar. **Café bon, peu d'acidité.** **À la fin de la
pré-infusion, un arc de cercle de café apparaît sous le panier** : c'est
l'infusion qui finit de mouiller le fond. Rendement jugé faible.

**Routine** : guide ouvert à 90,72 °C ; rinçage de 5,03 s, 27,3 ml,
36,7 g, pression maximale 0,36 bar. **Retour à la consigne en 213,7 s**
(dès la fin du rinçage le matin), minimum de 84,1 °C ; porte-filtre en
place **124,0 s** après la consigne ; préparation de 154,2 s. Tasse de
115,6 g. Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,13 s | — | 0,25 → 0,33 bar |
| Remplissage | 8,13 s | 7,50 s, sur la pression | 42,2 ml (5,62 ml/s) | 0,33 → 0,90 bar |
| Pré-infusion | 15,63 s | **3,95 s, à l'échéance** | 6,8 ml (1,73 ml/s) | 0,90 → 1,44 bar |
| Infusion | 19,58 s | 17,77 s | 30,1 ml | 1,44 → 6,27 bar (8,71 max) |

- **Départ** : 0,03 g au début de la capture, entre −0,17 et +0,15 g
  jusqu'à l'infusion.
- **Pré-infusion à l'échéance**, rien en tasse (−0,03 g à sa fin).
- **Première goutte (0,3 g) à 22,93 s, à 5,20 bar**, 58,6 ml,
  **+3,36 s** après le début de l'infusion, avant le seuil de 8 bar.
  Marge de remplissage : **16,4 ml** (15,3 ml le matin, 12,5 ml le 27/11
  à 14 h 41).
- **8 bar à 23,94 s** (+4,36 s, rampe 3,5 s), 1,5 g en tasse. Pic à
  **8,71 bar à 25,02 s**.
- **Régulation** : rampe 3,5 s, pression 0,9 s, **débit 11,7 s**, jamais
  au plancher. Passage au débit à 24,07 s (+4,50 s), à 8,44 bar et 1,7 g.
  Consigne vers 8,8 à 8,9 bar jusqu'à 27 s, puis **descente continue** :
  8,4 bar à 28 s, 7,8 à 30,5 s, 7,0 à 33,5 s, **6,32 bar au plus bas**,
  6,27 bar à l'arrêt. `cup_flow_g_s` bruité, de 0,8 à 2,1 g/s d'un
  échantillon à l'autre.
- **Résistance de 5,59 bar·s/g** (même valeur ramenée à 7,5 g) de 25,95
  à 37,19 s, à 7,55 ± 0,71 bar : 1,35 g/s, 1,32 ml/s au Digmesa, pompe à
  65 à 73 %, 2 684 tr/min, glissement de 3,15 ml/s. La fenêtre couvre
  toute la descente de la consigne. Au Digmesa, 1,31 ml/s à 8,53 bar de
  26 à 28 s, 1,38 ml/s à 6,71 bar de 35 à 37,3 s : **la galette perd
  ≈ 25 % de résistance** (6,5 → 4,9 bar·s/ml), comme le 24/11 (−25 %).
- **Depuis 8 bar : 13,41 s, 1,31 g/s** en tasse, 1,32 ml/s en amont.
- **19,1 g lus à l'arrêt de la pompe** (37,35 s), sur la cible.
  **19,7 g en fin de capture** (19,68 à 19,75 g sur la dernière seconde),
  19,8 g en poids final au script ; **0,64 g de gouttes** de 19,08 à
  19,72 g (0,9 g le matin, ≈ 1,4 g le 27/11 à 14 h 41).
- **Ratio 2,63** sur la tasse pesée (19,7 / 7,5) ; 2,64 au script.
- **Cellule contre balance de cuisine** : 19,7 g lus en fin de capture,
  19,7 g pesés, à 0,0 g près.
- **Après l'arrêt** : 5,84 bar à 0,53 s, tachymètre à 0 à 0,53 s,
  minimum de 5,78 bar à 0,41 s, puis **remontée à 7,86 bar** en fin de
  capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **28/11 14 h 51, Philos 28, coupelle, retrait, débit 1,30 g/s** | 3,7 s | 7,6 s | 11,4 s | **17,0 s** |
  | 28/11 8 h 02, Philos 28, coupelle, sans retrait, débit 1,30 g/s | 3,8 s | 8,7 s | 12,8 s | 19,1 s |
  | 27/11 14 h 41, Philos 28, transfert à l'envers, pression seule | 3,4 s | 6,2 s | 9,3 s | 13,7 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,20 °C au départ, **−0,21 °C pendant le
remplissage** (+0,61 °C le matin), −0,53 °C pendant la pré-infusion ;
91,96 °C au début de l'infusion, 91,93 à 93,83 °C pompe en marche,
92,08 °C à l'arrêt, 90,48 °C en fin de capture. **Tasse : 93,32 °C,
+1,32 °C sur la consigne** (93,32 °C sur 19,1 g à
`analyze_hf_capture.py`, 93,03 °C pondérée par le volume) ; +1,66 °C le
matin.

**Lecture.**

- *Résistance, mesuré.* 5,59 bar·s/g contre 7,26 le matin : −23 %, dans
  la fourchette attendue de 5,5 à 9,5. Le 27/11 aussi, l'après-midi était
  plus rapide (4,98 contre 9,72). **Deux choses changent depuis le
  matin** : le moment de la journée et le **retour du retrait de 0,3 g à
  la cuillère** ; rien ne les sépare. Le matin, l'absence de retrait était
  déjà une des causes possibles de la galette serrée.
- *Régulation au débit, mesuré.* La lecture de David est la bonne : la
  galette cède d'environ 25 % pendant l'infusion, et la régulation baisse
  la consigne de 8,9 à 6,3 bar pour tenir le débit. Le débit amont ne
  monte que de 1,31 à 1,38 ml/s et le débit en tasse depuis 8 bar,
  1,31 g/s, est sur la cible. Sous ≈ 6,9 bar·s/g au départ, la consigne
  quitte le plafond tôt (vers 27 s, contre 30 s le matin).
- *Rendement, mesuré.* L'anticipation de 1,0 g a été fixée le 4/11 en
  pression seule, avec un arrêt vers 9 bar et ≈ 1,4 g de gouttes. Les
  gouttes suivent la pression à l'arrêt : ≈ 1,4 g à 8,8 bar (27/11
  14 h 41), 0,9 g à 8,1 bar (ce matin), **0,64 g à 6,3 bar** (ici). Avec
  la consigne qui finit vers 6 à 6,5 bar, l'arrêt à 19,0 g ne donne plus
  que 19,6 à 19,7 g. Estimé, arrêt à cible − anticipation + gouttes :

  | Anticipation | Arrêt | Fin à 6,3 bar (0,64 g) | à 8,1 bar (0,9 g) | à 8,8 bar (1,4 g) |
  | --- | ---: | ---: | ---: | ---: |
  | 1,0 g (actuel) | 19,0 g | 19,6–19,7 g | 19,9 g | 20,4 g |
  | 0,7 g | 19,3 g | 19,9–20,0 g | 20,2 g | 20,7 g |
  | 0,5 g | 19,5 g | 20,1–20,2 g | 20,4 g | 20,9 g |

  Monter la cible à 20,5 g avec 1,0 g d'anticipation revient à
  l'anticipation de 0,5 g. Une anticipation qui suivrait la pression ou le
  débit à l'arrêt serait un changement de firmware.
- *Mouillage, observé et mesuré.* La pré-infusion s'arrête à l'échéance de
  4 s après 6,8 ml, à 1,44 bar ; la première goutte vient à +3,36 s de
  l'infusion, à 5,20 bar, 16,4 ml après la fin du remplissage. L'arc vu
  par David à la fin de la pré-infusion dit la même chose : le fond n'est
  pas mouillé partout quand la rampe commence. À 1,73 ml/s, une échéance
  de 6 s ajouterait ≈ 3,5 ml, une de 8 s ≈ 7 ml ; la fin sur le poids est
  déjà active et couperait la pré-infusion à la première goutte. Estimé,
  non testé : il manque ≈ 9,6 ml (16,4 − 6,8) entre la fin de la
  pré-infusion et la goutte, mais la rampe les pousse à 2 à 8 bar ; à
  1,4 à 2 bar, la goutte demanderait peut-être plus de volume, ou
  seulement plus de temps.
- *Chauffe, mesuré.* +1,32 °C, la plus basse depuis le 26/11, avec une
  NTC qui baisse au remplissage (−0,21 °C) ; 214 s pour retrouver la
  consigne après le rinçage, puis 124 s sur le groupe.
- *Goût, observé.* Bon, peu d'acidité, comme le matin, à 5,59 contre
  7,26 bar·s/g, tous deux au débit de 1,30 g/s avec une consigne qui
  descend en fin d'infusion.
- *Pression après l'arrêt, mesuré.* Sixième remontée de suite, à
  7,86 bar (7,96 le matin).

Bilan de cette infusion par rapport à l'attendu du 28/11 à 8 h 02 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; 7,75 g de grains, 7,5 g sortis ; troisième café au 28 | 28 ; **8,05 g de grains, 7,8 g sortis, ramenés à 7,5 g** |
| Préparation | coupelle inclinée et tapotée, puis WDT | inchangée |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose | 7,5 g ; ratio 2,63 sur 19,7 g pesés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | 0,03 g, −0,17 à +0,15 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,90 bar, 5,62 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids | 3,95 s à l'échéance : atteint ; **arc de café sous le panier à la fin** |
| Mouillage | première goutte à +2,0 à +4,0 s | +3,36 s : atteint |
| Montée | passage à `flow` vers +4 s ; pic sous 9,5 bar | +4,50 s ; pic à 8,71 bar : atteint |
| Consigne | au plafond tant que la galette dépasse ≈ 6,9 bar·s/g ; plus bas et temps au plancher notés | sous le plafond dès le passage, descente à partir de 27 s ; **6,32 bar au plus bas** ; jamais au plancher |
| Résistance | 5,5 à 9,5 bar·s/g ; débit amont au début et à la fin noté | **5,59 bar·s/g** : atteint ; 1,31 → 1,38 ml/s |
| Débit | 1,0 à 1,35 g/s depuis 8 bar ; `cup_flow_g_s` à ±0,1 g/s de la cible hors plafond | 1,31 g/s : atteint ; 1,35 g/s au plateau, valeur instantanée bruitée |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées | 6,27 bar ; 5,84 bar à 0,53 s ; remontée à 7,86 bar |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 19,6 et 20,8 g ; cellule à ±0,3 g | 19,1 g : atteint ; 19,7 g pesés : atteint, en bas de la plage ; cellule à 0,0 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune |
| Arrivée | 18 g entre 16 et 22 s | 17,0 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse au remplissage notée | +1,32 °C : atteint ; −0,21 °C au remplissage |
| Mesures | TDS si possible ; extraction sur la tasse pesée | **pas de TDS** |
| Tasse | goût au regard du 28/11 à 8 h 02 ; channelling et galette notés | **bon, peu d'acidité**, cohérent avec le matin ; arc à la fin de la pré-infusion |

**Décision** (David). **Seule la méthode de transfert change** :
**coupelle renversée** sur le panier, puis WDT. Le **retrait à la
cuillère fait partie de la méthode** : sortir plus de 7,5 g et retirer
l'excédent, pour avoir toujours 7,5 g. Chiffre 28, cible débit 1,30 g/s,
anticipation de 1,0 g, pré-infusion inchangés. Après deux infusions au
transfert à l'envers, David changera les réglages selon les conclusions ;
il prévoit alors de passer l'**anticipation à 0,5 g**.

La comparaison des deux méthodes est imparfaite : la coupelle inclinée du
matin était sans retrait, celle de l'après-midi avec. Seule l'infusion de
14 h 51 a la même dose que les infusions au transfert à l'envers à venir.

Attendus estimés : au transfert à l'envers et au chiffre 28, la galette a
fait 4,98 bar·s/g l'après-midi du 27/11 ; au même chiffre, le Philos varie
de 30 à 43 %, et les deux matins mesurés (27 et 28/11) étaient plus
serrés que l'après-midi. D'où **4,5 à 9,5 bar·s/g**. Si l'expérience de
David tient, la galette est moins résistante qu'à la coupelle au même
moment de la journée (7,26 le 28/11 au matin, 5,59 l'après-midi). Au-dessus
de ≈ 6,9 bar·s/g, la consigne reste au plafond jusqu'à ce que la galette
cède ; en dessous de ≈ 6,2 bar·s/g au départ, avec une perte de 25 %, elle
finit au plancher de 6 bar. Rendement à anticipation inchangée : 19,6 à
19,7 g pesés si l'arrêt se fait vers 6,3 bar, 19,9 g vers 8,1 bar,
20,4 g vers 8,8 bar.

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g après retrait,
coupelle renversée, cible débit 1,30 g/s.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.19, cible débit 1,30 g/s, plafond 9,0 bar, anticipation 1,0 g, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g à la cuillère |
| Préparation | **coupelle renversée** sur le panier, puis WDT |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids ; arc sous le panier à la fin noté |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion ; marge de remplissage notée (16,4 ml le 28/11 à 14 h 51) |
| Montée | passage à `flow` vers +4 à +4,5 s ; pic sous 9,5 bar |
| Consigne | au plafond si la galette dépasse ≈ 6,9 bar·s/g ; plus bas, temps au plancher notés |
| Résistance | 4,5 à 9,5 bar·s/g ; débit amont au début et à la fin du débit noté (1,31 → 1,38 ml/s le 28/11 à 14 h 51) |
| Débit | 1,0 à 1,4 g/s depuis 8 bar ; 1,30 ± 0,1 g/s quand la consigne n'est ni au plafond ni au plancher |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes après l'arrêt rapprochées de la pression à l'arrêt |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 19,5 et 20,5 g selon la pression à l'arrêt ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après (deuxième café sur le bac réimprimé) |
| Arrivée | 18 g entre 15 et 22 s après le début de l'infusion (17,0 s le 28/11 à 14 h 51) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse pendant le remplissage notée |
| Mesures | pas de TDS |
| Tasse | goût au regard du 28/11 (bon, peu d'acidité) ; channelling et galette notés |

### 29 novembre, 10 h 22 — `261129-102617`

**Contexte.** Écran et sensors 0.5.19, comme la veille. Cible débit
1,30 g/s, plafond de 9,0 bar, consigne 92 °C, remplissage à 100 %, cible
20 g, anticipation de 1,0 g. ViCafé, Philos au chiffre 28, quatrième café
à ce chiffre ; **8,0 g de grains, 7,8 g sortis du moulin, ramenés à
7,5 g à la cuillère**, comme le 28/11 à 14 h 51. **Préparation changée :
coupelle renversée sur le panier** (transfert à l'envers), puis WDT, au
lieu de la coupelle inclinée et tapotée. Infusion guidée. **Tasse pesée à
la cuisine : 19,5 g.** Pas de TDS. Boîtier de l'écran à 32,3 °C et
36,7 %.

**Observé par David.** **Première goutte toujours après la
pré-infusion.** **Goût bon, légèrement acide.**

**Routine** : guide ouvert à 87,81 °C ; rinçage de 5,03 s, 28,1 ml,
29,7 g, pression maximale 0,16 bar. **Retour à la consigne en 86,0 s**
(213,7 s la veille à 14 h 51), minimum de 83,4 °C ; porte-filtre en place
**482,6 s** après la consigne ; préparation de 180,5 s. Tasse de 118,0 g.
Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,25 → 0,32 bar |
| Remplissage | 8,03 s | 6,14 s, sur la pression | 33,3 ml (5,43 ml/s) | 0,32 → 0,93 bar |
| Pré-infusion | 14,17 s | **4,13 s, à l'échéance** | 7,6 ml (1,85 ml/s) | 0,93 → 1,57 bar |
| Infusion | 18,30 s | 17,38 s | 29,3 ml | 1,57 → 6,01 bar (8,71 max) |

- **Départ** : 0,08 g au début de la capture, entre −0,11 et +0,11 g
  jusqu'à l'infusion.
- **Pré-infusion à l'échéance**, rien en tasse.
- **Première goutte (0,3 g) à 21,35 s, à 4,56 bar**, 49,4 ml,
  **+3,05 s** après le début de l'infusion, avant le seuil de 8 bar.
  Marge de remplissage : **16,1 ml** (16,4 ml la veille à 14 h 51, 15,3 ml
  le matin).
- **8 bar à 22,61 s** (+4,31 s, rampe 3,4 s), 1,6 g en tasse. Pic à
  **8,71 bar à 23,56 s**.
- **Régulation** : rampe 3,4 s, pression 0,9 s, **débit 11,4 s**. Passage
  au débit à 22,67 s (+4,37 s), à 8,12 bar et 1,5 g. Consigne à 8,8 à
  8,9 bar de 23,2 à 25,6 s, puis descente : 8,3 bar à 27 s, 7,2 bar de
  29,8 à 30,3 s, **remontée à 7,7 bar vers 31 s**, 6,8 bar à 32,3 s, puis
  **6,03 bar à l'arrêt**, son plus bas, à 0,03 bar du plancher de 6 bar
  sans s'y poser. Les deux descentes plus rapides suivent des pointes de
  `cup_flow_g_s` de 1,6 à 2,2 g/s (29 à 29,5 s, 31,6 à 32 s).
- **Résistance de 5,49 bar·s/g** (même valeur ramenée à 7,5 g) de 24,62
  à 35,50 s, à 7,47 ± 0,75 bar : 1,36 g/s, 1,33 ml/s au Digmesa, pompe à
  65 à 73 %, 2 663 tr/min, glissement de 3,11 ml/s. Au Digmesa, 1,23 à
  1,25 ml/s à 8,1 à 8,45 bar de 25,9 à 27 s, 1,34 à 1,40 ml/s à 6,0 à
  6,6 bar de 33,8 à 35,5 s : **la galette perd ≈ 30 % de résistance**
  (6,7 → 4,6 bar·s/ml), ≈ 25 % la veille à 14 h 51.
- **Depuis 8 bar : 13,07 s, 1,33 g/s** en tasse, 1,32 ml/s en amont.
- **18,9 g lus à l'arrêt de la pompe** (35,67 s ; 18,62 g au dernier
  échantillon d'infusion). **19,7 g en fin de capture** (19,63 à 19,74 g
  sur la dernière seconde), 19,9 g en poids final au script ; **≈ 0,8 g
  de gouttes** de 18,9 à 19,7 g (1,0 g au script).
- **Ratio 2,60** sur la tasse pesée (19,5 / 7,5) ; 2,65 au script.
- **Cellule contre balance de cuisine** : 19,7 g lus en fin de capture,
  19,5 g pesés, +0,2 g.
- **Après l'arrêt** : 5,54 bar à 0,48 s, tachymètre à 0 à 0,48 s,
  minimum de 5,47 bar à 0,16 s, puis **remontée à 6,47 bar** en fin de
  capture, encore en hausse, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **29/11 10 h 22, Philos 28, coupelle renversée, retrait, débit 1,30 g/s** | 3,7 s | 7,3 s | 11,0 s | **16,8 s** |
  | 28/11 14 h 51, Philos 28, coupelle inclinée, retrait, débit 1,30 g/s | 3,7 s | 7,6 s | 11,4 s | 17,0 s |
  | 28/11 8 h 02, Philos 28, coupelle inclinée, sans retrait, débit 1,30 g/s | 3,8 s | 8,7 s | 12,8 s | 19,1 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 91,94 °C au départ, +0,27 °C pendant le
remplissage, **−0,84 °C pendant la pré-infusion** ; 91,64 °C au début de
l'infusion (91,96 °C la veille à 14 h 51, 92,55 °C le matin), 91,18 à
93,05 °C pompe en marche, 91,14 °C à l'arrêt, 89,05 °C en fin de capture.
**Tasse : 92,43 °C, +0,43 °C sur la consigne** (92,41 °C sur 18,8 g à
`analyze_hf_capture.py`, 92,43 °C pondérée par le volume) ; +1,32 °C la
veille à 14 h 51, la plus basse depuis le 26/11 à 14 h 03 (+0,37 °C).

**Lecture.**

- *Résistance, mesuré.* 5,49 bar·s/g, dans la fourchette attendue de 4,5
  à 9,5. Les quatre infusions au chiffre 28 :

  | Infusion | Transfert | Retrait | Moment | Régulation | Résistance |
  | --- | --- | --- | --- | --- | ---: |
  | 27/11 14 h 41 | coupelle renversée | oui | après-midi | pression seule | 4,98 bar·s/g |
  | 28/11 8 h 02 | coupelle inclinée | non | matin | débit 1,30 g/s | 7,26 bar·s/g |
  | 28/11 14 h 51 | coupelle inclinée | oui | après-midi | débit 1,30 g/s | 5,59 bar·s/g |
  | **29/11 10 h 22** | **coupelle renversée** | oui | **matin** | débit 1,30 g/s | **5,49 bar·s/g** |

  Ce matin, le retournement donne une galette aussi ouverte que la coupelle
  inclinée de l'après-midi, à dose égale, et 24 % plus ouverte que la
  coupelle sans retrait du matin. **Rien ne sépare encore la méthode du
  retrait** : contre le 28/11 à 8 h 02, les deux changent ; contre le
  28/11 à 14 h 51, la méthode et le moment changent. Ce matin ne montre
  pas le matin plus serré des 27 et 28/11, mais les deux matins serrés
  avaient l'un le chiffre 27, l'autre pas de retrait.
- *Ce que l'après-midi séparera, estimé.* Au retournement l'après-midi,
  avec retrait, la seule différence avec le 28/11 à 14 h 51 sera la
  méthode. Le Philos varie de 30 à 43 % à préparation égale : un écart de
  moins de ≈ 30 % entre les deux après-midi ne dira rien seul.
- *Régulation au débit, mesuré.* Galette sous ≈ 6,9 bar·s/g dès le
  passage au débit : la consigne quitte le plafond tout de suite et suit la
  galette qui cède, de 8,9 à 6,0 bar. Depuis 8 bar, 1,33 g/s, sur la cible.
  L'attendu de la veille, « en dessous de ≈ 6,2 bar·s/g au départ, avec
  une perte de 25 %, elle finit au plancher de 6 bar », est presque
  atteint : 6,03 bar à l'arrêt, avec une perte de ≈ 30 %. Une galette un
  peu plus ouverte, ou une infusion un peu plus longue, aurait fini au
  plancher et le débit serait passé au-dessus de la cible.
- *Rendement, mesuré.* Arrêt à 6,0 bar, ≈ 0,8 g de gouttes, 19,5 g
  pesés : sur l'estimation de la veille (19,6 à 19,7 g pour un arrêt vers
  6,3 bar), un peu en dessous. Les gouttes suivent la pression à l'arrêt :
  ≈ 1,4 g à 8,8 bar, 0,9 g à 8,1 bar, 0,64 g à 6,3 bar, ≈ 0,8 g à
  6,0 bar ; sous 6,5 bar, elles restent entre 0,6 et 0,8 g.
- *Mouillage, mesuré.* Comme la veille : pré-infusion à l'échéance,
  goutte à +3,05 s, à 4,56 bar, 16,1 ml après la fin du remplissage. La
  méthode de transfert ne change pas la marge (16,4 ml la veille).
- *Chauffe, mesuré.* +0,43 °C, NTC plus basse au début de l'infusion
  (91,64 °C) après une pré-infusion qui la fait baisser de 0,84 °C ; 483 s
  sur le groupe après la consigne, retrouvée en 86 s.
- *Goût, observé.* Bon, légèrement acide : un peu plus d'acidité que les
  deux infusions à la coupelle inclinée du 28/11 (« peu d'acidité »), à
  résistance égale à celle de 14 h 51 (5,49 contre 5,59 bar·s/g) et au même
  débit. Une infusion par méthode ne permet pas d'attribuer l'écart.
- *Pression après l'arrêt, mesuré.* Septième remontée de suite, ici de
  5,47 à 6,47 bar en 10 s, partie plus bas qu'hier (5,78 → 7,86 bar).

Bilan de cette infusion par rapport à l'attendu du 28/11 à 14 h 51 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g à la cuillère | 28 ; 8,0 g de grains, 7,8 g sortis, ramenés à 7,5 g |
| Préparation | coupelle renversée sur le panier, puis WDT | inchangée par rapport à l'attendu |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose | 7,5 g ; ratio 2,60 sur 19,5 g pesés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | 0,08 g, −0,11 à +0,11 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,93 bar, 5,43 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids ; arc sous le panier noté | 4,13 s à l'échéance : atteint ; première goutte après la pré-infusion |
| Mouillage | première goutte à +2,0 à +4,0 s ; marge de remplissage notée | +3,05 s : atteint ; marge de 16,1 ml |
| Montée | passage à `flow` vers +4 à +4,5 s ; pic sous 9,5 bar | +4,37 s ; pic à 8,71 bar : atteint |
| Consigne | au plafond si la galette dépasse ≈ 6,9 bar·s/g ; plus bas, temps au plancher notés | sous le plafond dès le passage ; **6,03 bar au plus bas**, à l'arrêt ; jamais au plancher |
| Résistance | 4,5 à 9,5 bar·s/g ; débit amont au début et à la fin noté | **5,49 bar·s/g** : atteint ; 1,23 → 1,37 ml/s |
| Débit | 1,0 à 1,4 g/s depuis 8 bar ; 1,30 ± 0,1 g/s hors plafond et plancher | 1,33 g/s : atteint ; 1,36 g/s au plateau |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes rapprochées de la pression | 6,01 bar ; 5,54 bar à 0,48 s ; remontée à 6,47 bar ; ≈ 0,8 g de gouttes |
| Rendement | 19,0 à 19,3 g à l'arrêt ; tasse pesée entre 19,5 et 20,5 g ; cellule à ±0,3 g | **18,9 g**, juste sous la plage ; 19,5 g pesés : atteint, en bas de la plage ; cellule à +0,2 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune |
| Arrivée | 18 g entre 15 et 22 s | 16,8 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse au remplissage notée | +0,43 °C : atteint ; +0,27 °C au remplissage |
| Mesures | pas de TDS | pas de TDS |
| Tasse | goût au regard du 28/11 ; channelling et galette notés | **bon, légèrement acide** ; rien de signalé sur la galette |

**Décision** (David). **Rien ne change** : la prochaine infusion, cet
après-midi, reprend celle-ci (Philos 28, sortir plus de 7,5 g et ramener à
7,5 g à la cuillère, coupelle renversée puis WDT, cible débit 1,30 g/s,
anticipation de 1,0 g). C'est la deuxième au transfert à l'envers prévue
le 28/11 ; elle ne diffère du 28/11 à 14 h 51 que par la méthode de
transfert. David changera ensuite les réglages selon les conclusions
(anticipation à 0,5 g envisagée).

Attendus estimés : au retournement et au chiffre 28, 4,98 bar·s/g le
27/11 l'après-midi et 5,49 ce matin ; avec la dispersion du Philos (30 à
43 %), **4,0 à 7,5 bar·s/g**. Si l'expérience de David tient, la galette
est plus ouverte que les 5,59 bar·s/g de la coupelle inclinée du 28/11 à
14 h 51 ; un écart de moins de ≈ 30 % ne départage pas les méthodes. Sous
≈ 5,5 bar·s/g au départ, avec une perte de 25 à 30 %, la consigne atteint
le plancher de 6 bar avant l'arrêt et le débit passe au-dessus de la
cible. Arrêt vers 6 à 6,5 bar : 0,6 à 0,8 g de gouttes, 19,5 à 19,8 g
pesés.

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g après retrait,
coupelle renversée, cible débit 1,30 g/s.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.19, cible débit 1,30 g/s, plafond 9,0 bar, anticipation 1,0 g, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g à la cuillère ; cinquième café au 28 |
| Préparation | coupelle renversée sur le panier, puis WDT, comme le 29/11 à 10 h 22 |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids |
| Mouillage | première goutte à +2,0 à +4,0 s du début de l'infusion ; marge de remplissage notée (16,1 ml le 29/11 à 10 h 22) |
| Montée | passage à `flow` vers +4 à +4,5 s ; pic sous 9,5 bar |
| Consigne | au plafond si la galette dépasse ≈ 6,9 bar·s/g ; plus bas noté ; plancher de 6 bar atteint si la galette part sous ≈ 5,5 bar·s/g, temps au plancher noté |
| Résistance | 4,0 à 7,5 bar·s/g, comparée aux 5,59 bar·s/g du 28/11 à 14 h 51 ; débit amont au début et à la fin du débit noté (1,23 → 1,37 ml/s le 29/11 à 10 h 22) |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 g/s quand la consigne n'est ni au plafond ni au plancher |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes rapprochées de la pression (≈ 0,8 g à 6,0 bar le 29/11) |
| Rendement | 18,9 à 19,3 g à l'arrêt ; tasse pesée entre 19,4 et 20,2 g selon la pression à l'arrêt ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 15 et 20 s après le début de l'infusion (16,8 s le 29/11 à 10 h 22) |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse pendant le remplissage notée |
| Mesures | TDS si possible ; extraction sur la tasse pesée |
| Tasse | goût au regard du 29/11 à 10 h 22 (bon, légèrement acide) et du 28/11 à 14 h 51 (bon, peu d'acidité) ; channelling et galette notés |

### 29 novembre, 13 h 19 — `261129-132527`

**Contexte.** Réglages du matin, inchangés : écran et sensors 0.5.19,
cible débit 1,30 g/s, plafond de 9,0 bar, consigne 92 °C, remplissage à
100 % fini à 0,8 bar (10 s au plus), pré-infusion à 50 % finie à 4 s ou
au premier poids, cible 20 g, anticipation de 1,0 g. ViCafé, Philos au
chiffre 28, cinquième café à ce chiffre ; **8,0 g de grains, 7,7 g sortis
du moulin, ramenés à 7,5 g à la cuillère**. Coupelle renversée sur le
panier, puis WDT, comme le matin. Infusion guidée. **Tasse pesée à la
cuisine : même poids que la cellule**, 19,9 g. Pas de TDS. Boîtier de
l'écran à 36,0 °C et 30,9 %.

**Observé par David.** **Goût agréable, légèrement acide, un tout petit
peu trop d'amertume.** **La galette semble accélérer en cours
d'infusion** : montée en pression correcte, petit plateau avec une bonne
résistance, puis baisse de résistance compensée par la régulation au
débit. **Pas de channelling visible ; la galette s'est un peu relevée à la
purge**, peut-être un tassage pas tout à fait de niveau. **Le café apparaît
légèrement à la fin de la pré-infusion** ; pour David, la pré-infusion est
trop courte.

**Routine** : guide ouvert à 88,38 °C ; rinçage de 5,04 s, 28,1 ml,
28,2 g, pression maximale 0,16 bar. Retour à la consigne en 125,8 s,
minimum de 82,5 °C ; porte-filtre en place **1 032,9 s** après la
consigne (482,6 s le matin) ; préparation de 192,6 s. Tasse de 125,5 g
(118,0 g le matin : autre tasse). Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,09 s | — | 0,23 → 0,32 bar |
| Remplissage | 8,09 s | 7,41 s, **sur la pression** | 41,0 ml (5,53 ml/s) | 0,32 → 0,88 bar |
| Pré-infusion | 15,50 s | **2,48 s, sur le poids** | 5,6 ml (2,26 ml/s) | 0,88 → 1,13 bar |
| Infusion | 17,98 s | 17,75 s | 33,7 ml | 1,13 → 5,94 bar (8,49 max) |

- **Départ** : 0,04 g au début de la capture, entre −0,10 et +0,11 g
  jusqu'à l'infusion.
- **Remplissage fini sur la pression**, à 0,88 bar après 7,41 s, loin de
  l'échéance de 10 s : 41,0 ml contre 33,3 ml le matin et 42,2 ml le 28/11
  à 14 h 51.
- **Pré-infusion finie sur le poids** après 2,48 s (les trois précédentes
  à l'échéance de 4 s), à 0,09 g lus, 1,13 bar. **Le poids ne monte
  durablement qu'à partir de 21,3 s** : il reste entre −0,05 et +0,18 g
  de 18 à 21,3 s, dans le bruit de la cellule au repos (−0,10 à
  +0,11 g). Le déclenchement de +0,1 g est donc au niveau du bruit ; les
  premières gouttes vues par David à ce moment n'ont pas de poids
  mesurable.
- **Première goutte (0,3 g) à 21,86 s, à 4,57 bar**, 59,0 ml,
  **+3,87 s** après le début de l'infusion. Marge de remplissage :
  **18,0 ml** (16,1 ml le matin).
- **8 bar à 23,54 s** (+5,55 s, rampe 3,9 s), 2,3 g en tasse ; +4,31 s le
  matin. La rampe part de 1,13 bar au lieu de 1,57. Pic à **8,49 bar à
  24,55 s**.
- **Régulation** : rampe 3,9 s, pression 1,1 s, débit 10,6 s. Passage au
  débit à 23,54 s (+5,55 s), à 8,15 bar et 2,3 g. **Petit plateau** :
  consigne de 8,9 à 8,6 bar de 24,2 à 26,5 s. Puis descente continue :
  8,0 bar à 27,2 s, 7,1 à 28,1 s, 6,5 à 29,4 s, **6,00 bar à 30,9 s**. Ensuite
  6,00 à 6,05 bar jusqu'à l'arrêt, **≈ 4,8 s au plancher** (0,1 s
  « débit au plancher » au script, qui ne compte pas ces 4,8 s). La
  pression mesurée reste à 5,83–5,93 bar, sous la consigne.
- **Résistance de 4,62 bar·s/g** (même valeur ramenée à 7,5 g) de 25,57
  à 35,55 s, à 6,51 ± 0,85 bar : 1,41 g/s, 1,33 ml/s au Digmesa, pompe à
  65 à 71 %, 2 721 tr/min, glissement de 3,21 ml/s. Au Digmesa, 1,33 à
  1,37 ml/s à 8,2 à 8,3 bar de 26,2 à 26,8 s, 1,48 à 1,51 ml/s à 5,9 bar
  de 34,1 à 35,6 s : **la galette perd ≈ 35 % de résistance** (6,1 →
  3,9 bar·s/ml), ≈ 30 % le matin.
- **Au plancher, le débit dépasse la cible** : 12,31 g à 30,88 s, 18,91 g
  à 35,55 s, soit 1,41 g/s, et le Digmesa monte de 1,18 à 1,51 ml/s.
- **Depuis 8 bar : 12,20 s, 1,38 g/s** en tasse, 1,38 ml/s en amont.
- **19,2 g lus à l'arrêt de la pompe** (35,73 s). **19,9 g en fin de
  capture** (19,87 à 19,93 g sur la dernière seconde), 20,0 g en poids
  final au script ; **≈ 0,7 g de gouttes** à un arrêt vers 5,9 bar (0,8 g
  au script).
- **Ratio 2,65** sur la tasse pesée (19,9 / 7,5) ; 2,67 au script.
- **Cellule contre balance de cuisine** : même poids, selon David.
- **Après l'arrêt** : minimum de 5,74 bar à 0,31 s, ≈ 5,85 bar à 0,5 s,
  puis **remontée à 7,61 bar** en fin de capture, encore en hausse, pompe
  arrêtée (6,47 bar le matin, 7,86 bar le 28/11 à 14 h 51).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **29/11 13 h 19, Philos 28, coupelle renversée, retrait, débit 1,30 g/s** | 4,6 s | 7,7 s | 11,3 s | **17,0 s** |
  | 29/11 10 h 22, Philos 28, coupelle renversée, retrait, débit 1,30 g/s | 3,7 s | 7,3 s | 11,0 s | 16,8 s |
  | 28/11 14 h 51, Philos 28, coupelle inclinée, retrait, débit 1,30 g/s | 3,7 s | 7,6 s | 11,4 s | 17,0 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,04 °C au départ, **+1,32 °C pendant le
remplissage** (+0,27 °C le matin), +0,27 °C pendant la pré-infusion ;
**94,05 °C au début de l'infusion** (91,64 °C le matin), 92,46 à 95,24 °C
pompe en marche, 93,66 °C à l'arrêt. **Tasse : 94,68 °C, +2,68 °C sur la
consigne** (94,67 °C sur 19,1 g à `analyze_hf_capture.py`, 93,81 °C
pondérée par le volume) ; +0,43 °C le matin.

**Lecture.**

- *Méthode de transfert, mesuré.* Seule la méthode change depuis le 28/11
  à 14 h 51 : 4,62 bar·s/g au retournement contre 5,59 à la coupelle
  inclinée, −17 %. C'est moins que la dispersion du Philos à préparation
  égale (30 à 43 %) : **seule, cette paire ne départage pas les
  méthodes**. Les trois infusions au retournement avec retrait au chiffre
  28 (4,98, 5,49, 4,62 bar·s/g) sont toutes sous les deux à la coupelle
  inclinée (7,26 sans retrait, 5,59 avec). Ça va dans le sens de
  l'expérience de David, sur trop peu d'infusions pour le mesurer.
- *Régulation au débit, mesuré.* La lecture de David est la bonne :
  plateau de 8,9 à 8,6 bar pendant ≈ 2,3 s, puis la galette cède de ≈ 35 %
  et la consigne descend jusqu'au plancher de 6 bar, atteint à 30,9 s.
  Pendant les 4,8 s au plancher, la galette continue de s'ouvrir et le
  débit passe à 1,41 g/s, au-dessus de la cible, comme attendu sous
  ≈ 5,5 bar·s/g.
- *Pré-infusion, mesuré.* La fin vient du seuil de poids (+0,1 g), atteint
  à 2,48 s, et non de l'échéance. Le poids réel ne suit que 3,3 s plus
  tard : le seuil est au niveau du bruit de la cellule du bac (±0,1 g au
  repos). Même seuil le matin et le 28/11 sans déclenchement : sur
  l'échéance, la pré-infusion aurait duré 4 s, comme ces trois-là. Le
  remplissage n'y est pour rien : il finit sur la pression. 5,6 ml en
  pré-infusion, 18,0 ml entre la fin du remplissage et la goutte.
- *Montée, mesuré.* La rampe part de 1,13 bar après une pré-infusion
  écourtée et atteint 8 bar à +5,55 s, 1,2 s plus tard que le matin,
  2,3 g en tasse au passage au débit (1,5 g le matin).
- *Chauffe, mesuré.* +2,68 °C, contre +0,43 °C le matin. La NTC monte de
  1,32 °C pendant le remplissage et de 0,27 °C pendant la pré-infusion,
  et l'infusion démarre à 94,05 °C. La chaudière est restée 1 033 s sur
  le groupe après la consigne (483 s le matin).
- *Goût, observé.* Agréable, légèrement acide comme le matin, avec un
  peu plus d'amertume. Deux différences avec le matin, non séparées : la
  tasse plus chaude de 2,25 °C et la fin d'infusion au plancher, débit
  au-dessus de la cible.
- *Galette relevée à la purge, hypothèse non testée.* La pression remonte
  à 7,61 bar dans la chaudière fermée en 10 s, et la purge s'ouvre sur
  cette pression : le retour vers le groupe soulève une galette déjà
  ouverte à 3,9 bar·s/ml en fin d'infusion. Un tassage pas de niveau,
  comme le pense David, donnerait une galette plus fragile d'un côté.
  Aucune mesure ne départage les deux.
- *Pression après l'arrêt, mesuré.* Huitième remontée de suite.

**Pistes pour la pré-infusion (estimées, à décider par David).** La
courbe pression–volume de cette capture : 0,88 bar à 41,0 ml (fin du
remplissage), 1,0 bar à 45,0 ml, 1,13 bar à 46,6 ml (fin de
pré-infusion), 1,5 bar à ≈ 49,5 ml, première goutte à 59,0 ml et
4,57 bar.

| Réglage | Effet estimé |
| --- | --- |
| Échéance du remplissage (10 s) | aucun : le remplissage finit sur la pression, à 7,41 s |
| `filling.pressure_bar` de 0,8 à 1,0 bar | ≈ +4 ml à 100 % ; la poussée vers la galette se fait plein débit, à ≈ 5,5 ml/s |
| Fin de pré-infusion sur le poids désactivée | 4 s à chaque fois, ≈ 8 ml à ≈ 2 ml/s ; les +1,5 s d'aujourd'hui auraient ajouté ≈ 3 ml |
| Échéance de pré-infusion de 4 à 6 s, poids désactivé | ≈ +3,5 à 4 ml sur 4 s ; vers 1,3 à 1,6 bar à la fin |
| Échéance de 4 à 8 s, poids désactivé | ≈ +7 ml sur 4 s ; vers 1,6 à 2 bar, probablement des gouttes en tasse |

Avec la fin sur le poids active et un seuil au niveau du bruit de la
cellule, une échéance plus longue ne sert à rien : le bruit peut la
couper. Un seuil plus haut serait un changement de firmware.

Bilan de cette infusion par rapport à l'attendu du 29/11 à 10 h 22 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g ; cinquième café au 28 | 28 ; 8,0 g de grains, 7,7 g sortis, ramenés à 7,5 g |
| Préparation | coupelle renversée, puis WDT | inchangée par rapport à l'attendu ; tassage peut-être pas de niveau |
| Dose | 7,5 g ; ratio = tasse pesée / dose | 7,5 g ; ratio 2,65 sur 19,9 g |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | 0,04 g, −0,10 à +0,11 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,88 bar, 5,53 ml/s : atteint |
| Pré-infusion | 4 s à l'échéance, ou fin sur le poids | **2,48 s sur le poids**, déclenchée au niveau du bruit |
| Mouillage | première goutte à +2,0 à +4,0 s ; marge notée | +3,87 s : atteint ; marge de 18,0 ml |
| Montée | passage à `flow` vers +4 à +4,5 s ; pic sous 9,5 bar | **+5,55 s** : non atteint ; pic à 8,49 bar : atteint |
| Consigne | plancher de 6 bar atteint si la galette part sous ≈ 5,5 bar·s/g ; temps au plancher noté | **plancher à 30,9 s, ≈ 4,8 s** jusqu'à l'arrêt : atteint |
| Résistance | 4,0 à 7,5 bar·s/g, comparée aux 5,59 du 28/11 à 14 h 51 ; débit amont noté | **4,62 bar·s/g** : atteint, −17 % ; 1,35 → 1,50 ml/s |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 g/s hors plafond et plancher | 1,38 g/s : atteint ; 1,41 g/s au plancher |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes rapprochées de la pression | 5,94 bar ; ≈ 5,85 bar à 0,5 s ; remontée à 7,61 bar ; ≈ 0,7 g de gouttes |
| Rendement | 18,9 à 19,3 g à l'arrêt ; tasse pesée entre 19,4 et 20,2 g ; cellule à ±0,3 g | 19,2 g : atteint ; 19,9 g : atteint ; cellule égale à la pesée : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune |
| Arrivée | 18 g entre 15 et 20 s | 17,0 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse au remplissage notée | +2,68 °C : atteint ; +1,32 °C au remplissage |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 29/11 à 10 h 22 et du 28/11 à 14 h 51 ; channelling et galette notés | **agréable, légèrement acide, un peu trop d'amertume** ; pas de channelling ; galette relevée à la purge |

*Bruit de la cellule, estimé (question de David).* Le firmware prend la
référence de la pré-infusion sur un seul échantillon, à son entrée, et la
termine sur un seul échantillon à +0,1 g : le bruit compte deux fois. Sur
les sept captures faites avec la cellule du bac (26/11 15 h 01 à 29/11
13 h 19, ≈ 9 échantillons par seconde dans la capture), le poids varie de
−0,12 à +0,15 g pendant le remplissage et la pré-infusion, et autant
pompe arrêtée pendant la précharge (−0,13 à +0,18 g, ±0,4 g le 26/11 à
15 h 01) : **le bruit ne vient pas surtout des à-coups de pression**. Les
critères rejoués sur ces captures, comparés au moment où le poids dépasse
durablement 0,3 g :

| Critère | Fausse fin | Avance (−) ou retard (+) sur 0,3 g durable |
| --- | --- | --- |
| Un échantillon à +0,1 g (actuel) | 13 h 19 (et 28/11 14 h 51 au rejeu, pas sur la machine) | −0,37 à 0 s hors fausses fins |
| Un échantillon à +0,3 g | aucune | 0 s (par construction) |
| Moyenne sur 200 ms à +0,1 g, référence moyennée sur 400 ms | aucune | −0,31 à 0 s |
| Moyenne sur 400 ms à +0,1 g | aucune | −0,31 à +0,13 s |
| Minimum sur 400 ms à +0,1 g | aucune | 0 à +0,38 s |
| Hausse monotone sur 400 ms et +0,1 g | aucune | −0,37 à +0,13 s |

Le rejeu ne reproduit pas exactement le firmware : au 28/11 à 14 h 51, il
voit une fausse fin que la machine n'a pas eue (échantillons et référence
différents). Sept captures ne donnent que peu d'occasions de fausse fin.
Le test monotone casse sur un vrai filet dès qu'un échantillon de bruit
redescend de plus de 0,02 g ; la moyenne ou le seuil à 0,3 g sont plus
simples. Changement de firmware, non décidé ; la fin sur le poids est
désactivée pour la suite.

**Conclusions de David.** Tassage probablement un peu moins régulier sur
cette infusion. La méthode de transfert (coupelle renversée ou inclinée)
ne semble rien changer. La pré-infusion doit être adaptée. La température
est une piste pour la suite.

**Décision** (David). **Pré-infusion : fin sur le poids désactivée,
échéance de 4 à 6 s**, pompe à 50 % inchangée. Température inchangée à
92 °C ; une baisse reste une piste pour plus tard. Le reste ne change pas :
Philos 28, sortir plus de 7,5 g et ramener à 7,5 g à la cuillère, coupelle
renversée puis WDT, cible débit 1,30 g/s, cible 20 g.

**Anticipation d'arrêt de 1,0 à 0,5 g**, ajoutée par David en appliquant
les réglages (configuration `configs/261129-133741.json`, qui confirme la
pré-infusion au temps seul, à 6 s). Deux réglages changent : la
pré-infusion agit avant la goutte, l'anticipation sur le seul rendement
(arrêt à 19,5 g, gouttes rapprochées de la pression à l'arrêt). Seul le
poids en tasse dépend des deux, par la durée de l'infusion qui fixe la
pression à l'arrêt.

Attendus estimés. Pré-infusion de 6 s à ≈ 1,9 à 2,3 ml/s : **10 à 12 ml**
(7,6 ml en 4,13 s ce matin), fin vers **1,6 à 2,0 bar** (1,57 bar à
4,13 s ce matin, ≈ +0,15 bar/s). Sur les 16 à 18 ml de marge mesurés, il
en reste ≈ 6 à 8 ml : goutte à 0,3 g dans l'infusion, plus tôt, vers +2
à +3,5 s ; quelques gouttes visibles, jusqu'à ≈ 0,5 g, possibles à la fin
de la pré-infusion. La rampe part plus haut : 8 bar vers +3,5 à +4,5 s.
L'effet d'un meilleur mouillage sur la résistance n'est pas mesuré ;
dispersion du Philos inchangée : **4,0 à 7,5 bar·s/g**. Cycle allongé de
≈ 2 s. Rendement, sur les gouttes mesurées (0,6 à 0,8 g sous 6,5 bar,
0,9 g à 8,1 bar, ≈ 1,4 g à 8,8 bar) : arrêt à 19,4 à 19,8 g, **tasse de
20,0 à 20,4 g** si l'arrêt se fait vers 6 bar, jusqu'à ≈ 20,9 g vers
8,8 bar.

**Prochaine infusion** : ViCafé, Philos 28, 7,5 g après retrait, coupelle
renversée, pré-infusion de 6 s sans fin sur le poids, cible débit
1,30 g/s, anticipation de 0,5 g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.19, pré-infusion 6 s à 50 % sans fin sur le poids, cible débit 1,30 g/s, plafond 9,0 bar, **anticipation 0,5 g**, ViCafé, Philos 28) |
| --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g à la cuillère |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | **6 s à l'échéance**, 10 à 12 ml, fin vers 1,6 à 2,0 bar ; poids en tasse à la fin noté (≤ 0,5 g) |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de remplissage notée (16 à 18 ml les 29/11) |
| Montée | 8 bar et passage à `flow` vers +3,5 à +4,5 s ; pic sous 9,5 bar |
| Consigne | au plafond si la galette dépasse ≈ 6,9 bar·s/g ; plus bas et temps au plancher notés |
| Résistance | 4,0 à 7,5 bar·s/g ; perte en cours d'infusion notée (≈ 30 à 35 % les 29/11) |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 g/s hors plafond et plancher |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes rapprochées de la pression |
| Rendement | **19,4 à 19,8 g à l'arrêt** ; tasse pesée entre 20,0 et 20,4 g vers 6 bar à l'arrêt (≈ 20,9 g vers 8,8 bar) ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 15 et 20 s après le début de l'infusion |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausse pendant le remplissage et la pré-infusion notée |
| Mesures | TDS si possible |
| Tasse | goût au regard des 29/11 (agréable, légèrement acide, un peu d'amertume à 13 h 19) ; galette à la purge notée |

### 30 novembre, 7 h 58 — `261130-080400`

**Contexte.** **Écran et sensors 0.5.20** (poids de la cellule lu comme
la moyenne de ses quatre dernières conversions), pré-infusion de **6 s à
50 % sans fin sur le poids**, **anticipation de 0,5 g**, cible débit
1,30 g/s, plafond de 9,0 bar, consigne 92 °C, remplissage à 100 % fini à
0,8 bar, cible 20 g. ViCafé, Philos au chiffre 28, sixième café à ce
chiffre. **Premier café après nettoyage** : backflush de la machine au
Pulycaff et moulin nettoyé. **7,8 g de grains, 7,5 g dans le panier** :
le moulin nettoyé a retenu 0,3 g, sans retrait à la cuillère. Coupelle
renversée puis WDT, comme prévu. Infusion guidée. Pas de pesée de la
tasse rapportée, pas de TDS. Boîtier de l'écran à 35,1 °C et 32,1 %.

**Observé par David.** **Peu de résistance.** **Goût un peu amer, pas
d'acidité.** Pour David, le moulin varie d'une dose à l'autre, et
peut-être le tassage aussi. Le rodage pourrait l'expliquer.

**Routine** : guide ouvert à 89,43 °C ; rinçage de 5,0 s, 27,7 ml,
30,0 g, pression maximale 0,21 bar. Retour à la consigne en 75,2 s,
minimum de 85,1 °C ; porte-filtre en place **1 049,2 s** après la
consigne (1 032,9 s le 29/11 à 13 h 19, 482,6 s à 10 h 22) ; préparation
de 126,1 s. Tasse de 125,5 g. Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,23 → 0,31 bar |
| Remplissage | 8,00 s | 8,09 s, sur la pression | 45,0 ml (5,56 ml/s) | 0,31 → 0,86 bar |
| Pré-infusion | 16,10 s | **6,02 s, à l'échéance** | **11,2 ml** (1,87 ml/s) | 0,86 → **1,49 bar** |
| Infusion | 22,12 s | 14,52 s | 31,3 ml | 1,49 → 5,80 bar (8,15 max) |

- **Départ** : entre −0,05 et +0,04 g de la capture jusqu'à l'infusion.
  `weight_std_g` monte à 0,17 g pendant la précharge et reste sous 0,09 g
  pendant la pré-infusion.
- **Pré-infusion à l'échéance de 6 s**, 11,2 ml, 1,49 bar à la fin
  (≈ +0,10 bar/s). **Le poids reste à 0 g** (−0,05 à +0,01 g) : pas de
  goutte pesée avant l'infusion.
- **Première goutte (0,3 g) à 24,84 s, à 3,04 bar**, 63,1 ml,
  **+2,72 s** après le début de l'infusion (+3,87 s le 29/11 à 13 h 19).
  Marge de remplissage : **18,1 ml** (18,0 et 16,1 ml le 29/11).
- **Montée** : la pompe passe de 50 à 100 % par pas de 5 % entre 22,1 et
  24,7 s. **8 bar à 27,46 s (+5,34 s)**, 3,6 g en tasse ; pic à
  **8,15 bar** à 28,09 s.
- **Régulation** : rampe 4,0 s, pression 1,3 s, débit 3,3 s, **débit au
  plancher 4,8 s**. Passage au débit à 27,76 s (+5,64 s), à 8,11 bar et
  4,1 g. **Aucun plateau** : la consigne descend dès le passage au débit,
  8,6 bar à 28,0 s, 7,3 à 29,2 s, 6,4 à 30,5 s, **6,00 bar à 31,6 s**,
  puis reste au plancher jusqu'à l'arrêt. La pression mesurée reste à
  5,68–5,79 bar, sous la consigne.
- **Résistance de 3,31 bar·s/g** (même valeur ramenée à 7,5 g) de 29,54
  à 36,45 s, à 5,86 ± 0,26 bar : 1,77 g/s, 1,74 ml/s au Digmesa, pompe à
  68 à 73 %, 2 926 tr/min, glissement de 3,13 ml/s. **Plus basse des six
  infusions au chiffre 28** (4,98, 7,26, 5,59, 5,49, 4,62). Au Digmesa,
  sur les échantillons : ≈ 4,1 bar·s/ml vers 29,9 s (6,54 bar,
  1,59 ml/s), ≈ 3,1 à 36,4 s (5,79 bar, 1,88 ml/s) : **la galette perd
  ≈ 25 %** de résistance après 8 bar, en partant déjà plus bas (6,1 →
  3,9 bar·s/ml le 29/11 à 13 h 19).
- **Au plancher, le débit dépasse la cible** : 1,6 à 2,0 g/s à
  `cup_flow_g_s`, Digmesa de 1,46 à 1,88 ml/s.
- **Depuis 8 bar : 9,18 s, 1,77 g/s** en tasse, 1,71 ml/s en amont.
- **19,8 g lus à l'arrêt de la pompe** (36,64 s), pour un arrêt demandé à
  19,5 g : +0,3 g, à ≈ 1,9 g/s. **20,9 g en fin de capture** (20,90 à
  20,97 g sur la dernière seconde), 21,0 g en poids final au script ;
  **1,2 g de gouttes** à un arrêt vers 5,8 bar (0,7 à 0,8 g le 29/11 à
  13 h 19, à 5,9 bar mais 1,41 g/s).
- **Ratio 2,80** au script (21,0 / 7,5).
- **Après l'arrêt** : minimum de 5,29 bar à 0,21 s, 5,42 bar à 0,5 s,
  puis **remontée à 6,99 bar** en fin de capture, encore en hausse, pompe
  arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **30/11 7 h 58, Philos 28, pré-infusion 6 s, après nettoyage** | 3,6 s | 6,2 s | 9,1 s | **13,6 s** |
  | 29/11 13 h 19, Philos 28, pré-infusion finie sur le poids à 2,48 s | 4,6 s | 7,7 s | 11,3 s | 17,0 s |
  | 29/11 10 h 22, Philos 28, pré-infusion 4,13 s | 3,7 s | 7,3 s | 11,0 s | 16,8 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,08 °C au départ, **+1,11 °C pendant le
remplissage**, +0,07 °C pendant la pré-infusion ; 93,72 °C au début de
l'infusion, 92,57 à 95,04 °C pompe en marche, 93,33 °C à l'arrêt.
**Tasse : 94,38 °C, +2,38 °C sur la consigne** (94,37 °C sur 19,8 g à
`analyze_hf_capture.py`, 93,68 °C pondérée par le volume).

**Lecture.**

- *Résistance, mesuré ; causes non séparées.* 3,31 bar·s/g, −28 % sur le
  29/11 à 13 h 19. Plusieurs choses changent en même temps, et cette
  infusion ne les sépare pas : (1) la pré-infusion, de 2,48 à 6,02 s et
  de 5,6 à 11,2 ml ; (2) le premier café après le nettoyage du moulin, où
  0,3 g sont restés dans le moulin (la mouture qui sort d'un moulin
  propre peut différer, hypothèse non testée) ; (3) le backflush, qui
  nettoie la douchette ; (4) la dispersion du Philos à préparation égale,
  30 à 43 %, qui suffirait presque à elle seule. L'anticipation de 0,5 g
  et l'écran 0.5.20 n'agissent pas sur la résistance : le calcul se fait
  sur le poids gagné en tasse, et la moyenne de quatre conversions ne
  décale le poids que de quelques centièmes de seconde.
- *Pré-infusion, mesuré.* 6 s et 11,2 ml, comme estimé. La fin à
  1,49 bar est un peu plus basse que prévu : une galette moins résistante
  monte moins vite en pression. Il n'y a pas de goutte avant l'infusion,
  et la goutte vient 1,15 s plus tôt que le 29/11 à 13 h 19.
- *Montée, mesuré.* 8 bar à +5,34 s malgré une rampe partie de 1,49 bar.
  La galette passe 3,6 g avant 8 bar (2,3 g le 29/11 à 13 h 19) : avec
  une résistance basse, la pompe à 100 % met plus longtemps à monter la
  pression.
- *Régulation, mesuré.* La consigne ne tient jamais 9 bar. Elle descend
  au plancher en 3,8 s ; les 4,8 s suivantes, la galette s'ouvre encore,
  et le débit monte jusqu'à ≈ 1,9 g/s, bien au-dessus de la cible. Sous
  ≈ 4,5 bar·s/g, le plancher de 6 bar ne permet pas de tenir 1,30 g/s.
- *Gouttes, estimé.* 1,2 g, contre 0,7 à 0,8 g à une pression d'arrêt
  voisine : la différence suit le débit à l'arrêt (≈ 1,9 contre
  1,4 g/s), ce qui reste dans le filet après l'arrêt. L'anticipation de
  0,5 g ne compense pas un débit aussi élevé. Avec un débit proche de
  1,3 g/s, les gouttes reviendraient vers 0,7 à 0,9 g.
- *Chauffe, mesuré.* +2,38 °C après 1 049 s sur le groupe ; +2,68 °C le
  29/11 à 13 h 19 après 1 033 s, +0,43 °C le matin après 483 s. Ces trois
  points vont dans le même sens : plus le porte-filtre attend longtemps
  sur le groupe, plus la tasse est chaude. Ils ne suffisent pas à l'établir.
- *Goût, observé.* Un peu amer, sans acidité. Une galette aussi rapide
  devrait plutôt tirer vers l'acide. Plusieurs causes possibles, non
  séparées : la tasse à +2,38 °C, la fin au plancher à un débit
  au-dessus de la cible, avec une galette qui s'ouvre (passages
  préférentiels sans channelling visible), le ratio de 2,80 au lieu de
  2,65, ou un reste de détergent après le backflush (hypothèse non
  testée).
- *Pression après l'arrêt, mesuré.* Neuvième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 29/11 à 13 h 19 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 28 ; grains et poids sortis notés, ramenés à 7,5 g | 28 ; 7,8 g de grains, 7,5 g sortis (rétention du moulin nettoyé), sans retrait |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau | inchangée ; tassage à vérifier selon David |
| Dose | 7,5 g ; ratio = tasse pesée / dose | 7,5 g ; ratio 2,80 au script, pas de pesée rapportée |
| Départ | ±0,3 g | −0,05 à +0,04 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,86 bar, 5,56 ml/s : atteint |
| Pré-infusion | 6 s, 10 à 12 ml, fin vers 1,6 à 2,0 bar ; poids ≤ 0,5 g | 6,02 s, 11,2 ml : atteint ; **1,49 bar** : un peu sous l'attendu ; 0 g : atteint |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge notée | +2,72 s : atteint ; marge de 18,1 ml |
| Montée | 8 bar vers +3,5 à +4,5 s ; pic sous 9,5 bar | **+5,34 s** : non atteint ; 8,15 bar : atteint |
| Consigne | au plafond au-dessus de ≈ 6,9 bar·s/g ; plancher noté | jamais au plafond ; **plancher à 31,6 s, 4,8 s** |
| Résistance | 4,0 à 7,5 bar·s/g ; perte notée | **3,31 bar·s/g** : non atteint ; perte de ≈ 25 % |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 hors plafond et plancher | **1,77 g/s** : non atteint ; 1,5 à 2,1 g/s pendant les 3,3 s au débit |
| Arrêt | pression à l'arrêt, à 0,5 s, remontée ; gouttes | 5,80 bar ; 5,42 bar à 0,5 s ; remontée à 6,99 bar ; 1,2 g |
| Rendement | 19,4 à 19,8 g à l'arrêt ; tasse 20,0 à 20,4 g vers 6 bar | 19,8 g : atteint ; **20,9 g en fin de capture** : non atteint (gouttes) |
| Balance | ni accélération avant l'arrêt, ni chute après | aucune |
| Arrivée | 18 g entre 15 et 20 s | **13,6 s** : non atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; hausses notées | +2,38 °C : atteint ; +1,11 °C au remplissage, +0,07 °C en pré-infusion |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard des 29/11 ; galette à la purge | **un peu amer, pas d'acidité** ; peu de résistance |

**Décision** (David). **Philos au chiffre 27.** Le reste ne change pas :
pré-infusion de 6 s sans fin sur le poids, cible débit 1,30 g/s,
anticipation de 0,5 g, 7,5 g, coupelle renversée puis WDT, cible 20 g,
92 °C.

Attendus estimés. Au chiffre 27, avant les préparations actuelles :
7,26 bar·s/g le 26/11 à 15 h 01, 9,72 le 27/11 à 10 h 22 ; au 28, de
3,31 à 7,26. Le pas de 28 à 27 vaut ≈ +65 % sur les moyennes (8,5 contre 5,2 bar·s/g), avec une
dispersion du même ordre : **4,5 à 9 bar·s/g**. Au-dessus de
≈ 6,9 bar·s/g, la consigne reste au plafond de 9 bar et le débit sous
1,30 g/s ; en dessous, elle descend sans forcément atteindre le
plancher. Une galette plus résistante monte plus vite : 8 bar vers +4 à
+5 s, pré-infusion finie vers 1,5 à 1,9 bar. Gouttes de 0,8 à 1,4 g
selon la pression à l'arrêt (≈ 1,4 g vers 8,8 bar), tasse de 20,3 à
21,2 g. Le moulin a été nettoyé avant le café d'aujourd'hui : sa
rétention peut encore changer sur les doses suivantes.

**Remarque de David.** La pré-infusion plus longue est à surveiller :
un faible débit contre la galette pendant trop longtemps (remplissage
puis pré-infusion) pourrait la dégrader avant la montée en pression.
Une infusion **sans pré-infusion** est à essayer plus tard.

*Durée à faible débit, mesuré sur les six infusions au chiffre 28.*
Durée du début du remplissage au début de l'infusion et volume admis
avant la rampe :

| Infusion | Remplissage + pré-infusion | Volume avant la rampe | Résistance |
| --- | ---: | ---: | ---: |
| 29/11 13 h 19 | 7,41 + 2,48 = 9,89 s | 46,6 ml | 4,62 bar·s/g |
| 29/11 10 h 22 | 6,14 + 4,13 = 10,27 s | 40,9 ml | 5,49 bar·s/g |
| 28/11 8 h 02 | 6,68 + 4,10 = 10,78 s | 44,1 ml | 7,26 bar·s/g |
| 28/11 14 h 51 | 7,50 + 3,95 = 11,45 s | 49,0 ml | 5,59 bar·s/g |
| 27/11 14 h 41 | 9,01 + 4,03 = 13,04 s | 57,8 ml | 4,98 bar·s/g |
| **30/11 7 h 58** | 8,09 + **6,02** = **14,11 s** | 56,2 ml | **3,31 bar·s/g** |

Les deux infusions les plus longues sont parmi les trois moins
résistantes, ce qui va dans le sens de David. Le 29/11 à 13 h 19 fait
exception : l'infusion la plus courte, mais 4,62 bar·s/g, avec un
tassage peut-être pas de niveau. **Le sens de la cause n'est pas
établi** : le remplissage finit quand la pression atteint 0,8 bar, et
une galette qui laisse passer l'eau plus facilement y met plus de temps.
Une longue durée peut donc être la conséquence d'une galette peu
résistante autant que sa cause. Seule la pré-infusion est imposée ;
aujourd'hui, elle dure 2 s de plus que les autres pour ≈ 4 ml
de plus, au moment où la galette est la plus basse.

*Sans pré-infusion, estimé.* Le firmware la saute avec `time` et
`weight` désactivés, ou `time_s` à 0 : la rampe part à la fin du
remplissage, vers 0,85 bar, à ≈ 40 à 58 ml. Les 16 à 18 ml de marge
avant la goutte passent pendant la rampe, à 2 à 4 ml/s : goutte vers
+3 à +4,5 s après le début de l'infusion, cycle plus court de 4 à 6 s.
L'essai ne retire que la pré-infusion : le remplissage (6 à 9 s à
≈ 5,5 ml/s, sous 0,9 bar) reste. Pour lire son effet sur la résistance
malgré la dispersion du Philos, le faire à cran et préparation
inchangés, sur plus d'une infusion.

**Prochaine infusion** : ViCafé, **Philos 27**, 7,5 g en panier (grains
et poids sortis notés), coupelle renversée puis WDT, pré-infusion de 6 s
sans fin sur le poids, cible débit 1,30 g/s, anticipation de 0,5 g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.20, pré-infusion 6 s à 50 % sans fin sur le poids, cible débit 1,30 g/s, plafond 9,0 bar, anticipation 0,5 g, ViCafé, **Philos 27**) |
| --- | --- |
| Moulin | chiffre 27 ; grains et poids sortis notés (rétention après nettoyage) ; ramenés à 7,5 g |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau |
| Dose | 7,5 g ; ratio = tasse pesée à la cuisine / dose |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g ; durée remplissage + pré-infusion et volume avant la rampe rapprochés de la résistance |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge notée (16 à 18 ml) |
| Montée | 8 bar et passage à `flow` vers +4 à +5 s ; pic sous 9,5 bar |
| Consigne | au plafond si la galette dépasse ≈ 6,9 bar·s/g ; plus bas et temps au plancher notés |
| Résistance | **4,5 à 9 bar·s/g** ; perte en cours d'infusion notée (25 à 35 % au chiffre 28) |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 g/s hors plafond et plancher |
| Arrêt | pression à l'arrêt, à 0,5 s et remontée notées ; gouttes rapprochées de la pression et du débit à l'arrêt |
| Rendement | 19,5 à 19,8 g à l'arrêt ; tasse de 20,3 à 21,2 g selon la pression à l'arrêt ; cellule à ±0,3 g de la pesée |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 15 et 20 s après le début de l'infusion |
| Chauffe | tasse entre +0,1 et +4,6 °C ; durée sur le groupe rapprochée de l'écart en tasse |
| Mesures | TDS si possible |
| Tasse | goût au regard du 30/11 (un peu amer, pas d'acidité) et des 29/11 (légèrement acide) |

### 30 novembre, 14 h 04 — `261130-140557`

**Contexte.** Écran et sensors 0.5.20, pré-infusion de 6 s à 50 % sans
fin sur le poids, anticipation de 0,5 g, cible débit 1,30 g/s, plafond de
9,0 bar, consigne 92 °C, remplissage à 100 % fini à 0,8 bar, cible 20 g.
ViCafé, **Philos au chiffre 27** (28 ce matin), deuxième café après le
nettoyage du moulin. **7,8 g de grains, 7,5 g dans le panier** : 0,3 g
retenus, comme ce matin. Préparation inchangée (coupelle renversée puis
WDT). Infusion guidée. Pas de TDS. Boîtier de l'écran à 33,2 °C et
34,6 %.

**Observé par David.** **Bon goût.** **Poids en tasse identique à celui
de la machine** : pour David, la cellule du bac est validée, et il ne pèse
plus la tasse à la cuisine.

**Routine** : guide ouvert à 89,78 °C ; rinçage de 5,0 s, 28,1 ml,
30,8 g, **pression maximale de 8,95 bar** (0,21 bar ce matin). **Retour à
la consigne en 346,5 s, minimum de 79,8 °C** (75,2 s et 85,1 °C ce
matin). Porte-filtre en place 526,6 s après la consigne ; préparation de
142,0 s. Tasse de 114,8 g. **Pas de rinçage avant
le guide**, contrairement à l'habitude de David : le circuit fermé a pris
de la pression en chauffant, d'où le départ du rinçage à 8,95 bar, puis la
descente ; la longue remontée suit ce premier tirage d'eau de la session.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,28 → 0,38 bar |
| Remplissage | 8,03 s | 6,24 s, sur la pression | 33,7 ml (5,41 ml/s) | 0,38 → 0,92 bar |
| Pré-infusion | 14,26 s | 5,97 s, à l'échéance | 10,0 ml (1,68 ml/s) | 0,92 → **1,77 bar** |
| Infusion | 20,23 s | 18,46 s | 28,1 ml | 1,77 → 7,00 bar (8,71 max) |

- **Départ** : entre +0,1 et 0,0 g de la capture jusqu'à l'infusion ; poids
  à 0,0 g pendant toute la pré-infusion.
- **Pré-infusion à l'échéance**, 10,0 ml, fin à 1,77 bar (1,49 bar ce
  matin). Durée à faible débit : 6,24 + 5,97 = **12,21 s**, **43,8 ml**
  avant la rampe (14,11 s et 56,2 ml ce matin).
- **Première goutte (0,3 g) à 22,98 s, à 4,38 bar**, 49,4 ml, **+2,74 s**
  après le début de l'infusion. Marge de remplissage : **15,7 ml**.
- **Montée** : **8 bar à 24,34 s (+4,11 s)**, 1,7 g en tasse ; pic à
  **8,71 bar** à 24,65 s.
- **Régulation** : rampe 3,1 s, pression 0,7 s, **débit 12,4 s**. Passage
  au débit à +4,11 s, à 8,31 bar. **Consigne minimale de 6,97 bar** : la
  consigne descend sans atteindre le plancher de 6 bar.
- **Résistance de 5,98 bar·s/g** (même valeur ramenée à 7,5 g) de 26,50 à
  38,46 s, à 7,75 ± 0,49 bar : **1,30 g/s**, 1,24 ml/s au Digmesa, pompe à
  64 à 71 %, 2 635 tr/min, glissement de 3,15 ml/s. Au chiffre 27 avant le
  nettoyage : 7,26 (26/11 15 h 01) et 9,72 bar·s/g (27/11 10 h 22) ;
  north star : 6,20 bar·s/g. La perte de résistance en cours d'infusion
  n'est pas relevée : le script ne la donne pas.
- **Depuis 8 bar : 14,35 s, 1,25 g/s** en tasse, 1,26 ml/s en amont.
- **19,7 g à l'arrêt de la pompe** (38,69 s), pour un arrêt demandé à
  19,5 g. **20,4 g en poids final**, **0,7 g de gouttes** à un arrêt à
  7,00 bar et ≈ 1,3 g/s. Tasse identique selon David.
- **Ratio 2,72** au script (20,4 / 7,5).
- **Après l'arrêt** : 7,08 bar à la fin de la purge, puis **remontée à
  7,81 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **30/11 14 h 04, Philos 27** | 3,6 s | 7,2 s | 11,2 s | **17,3 s** |
  | 30/11 7 h 58, Philos 28, après nettoyage | 3,6 s | 6,2 s | 9,1 s | 13,6 s |
  | 29/11 13 h 19, Philos 28 | 4,6 s | 7,7 s | 11,3 s | 17,0 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 92,11 °C au départ, +1,09 °C pendant le
remplissage, **−1,97 °C pendant la pré-infusion** (+0,07 °C ce matin) ;
91,19 °C au début de l'infusion, 91,06 à 94,13 °C pompe en marche,
92,18 °C à l'arrêt. **Tasse : 93,42 °C, +1,42 °C sur la consigne**
(93,41 °C sur 19,8 g à `analyze_hf_capture.py`, 92,81 °C pondérée par le
volume).

**Lecture.**

- *Résistance, mesuré ; causes non séparées.* 5,98 bar·s/g, +81 % sur ce
  matin au chiffre 28, mais ce matin était la plus basse des infusions au
  28. Elle est sous les deux points au chiffre 27 d'avant le nettoyage
  (7,26 et 9,72) et sous le milieu de l'attendu (4,5 à 9) ; elle est au
  niveau de la north star (6,20) et dans la plage de référence de la
  MPB003 (5,5 à 6,3). Trois causes possibles, non séparées : le moulin
  nettoyé, qui moudrait autrement (hypothèse non testée) ; la
  pré-infusion de 6 s au lieu de 4 ; la dispersion du Philos, 30 à 43 %
  à préparation égale.
- *Régulation, mesuré.* Sous le seuil de ≈ 6,9 bar·s/g, comme prévu : la
  consigne ne reste pas au plafond, elle descend de 8,3 à 6,97 bar et
  tient **1,30 g/s pendant 12,4 s** sans toucher le plancher.
- *Pré-infusion et montée, mesuré.* Fin à 1,77 bar et 8 bar à +4,11 s :
  une galette plus résistante que ce matin monte plus vite. La durée à
  faible débit (12,21 s, 43,8 ml) est plus courte que ce matin, parce que
  le remplissage finit plus tôt (6,24 s contre 8,09 s) ; cela va dans le
  sens d'un remplissage qui dure plus longtemps sur une galette moins
  résistante, sans dire lequel cause l'autre.
- *Gouttes, mesuré.* 0,7 g à 7,0 bar et ≈ 1,3 g/s, un peu sous l'attendu
  (0,8 à 1,4 g) ; elles suivent le débit à l'arrêt, comme le 29/11 à
  13 h 19.
- *Chauffe, mesuré.* +1,42 °C après 527 s sur le groupe, entre +0,43 °C
  (483 s) et +2,38 à +2,68 °C (≈ 1 040 s) : la tasse est d'autant plus
  chaude que le porte-filtre attend longtemps sur le groupe. La baisse de
  1,97 °C pendant la pré-infusion (+0,07 °C ce matin) n'est pas
  expliquée ; elle suit peut-être la session sans rinçage
  préalable (hypothèse non testée).
- *Goût, observé.* Bon, après « un peu amer » ce matin : débit tenu à
  1,30 g/s, ratio de 2,72 au lieu de 2,80, tasse à +1,42 °C au lieu de
  +2,38 °C. Rien ne sépare ces trois changements.
- *Balance, observé.* David valide la cellule du bac contre la pesée à la
  cuisine ; la pesée n'entre plus aux attendus.
- *Pression après l'arrêt, mesuré.* Dixième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 30/11 à 7 h 58 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains et poids sortis notés, ramenés à 7,5 g | 27 ; 7,8 g de grains, 7,5 g sortis (0,3 g retenus) : atteint |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau | inchangée |
| Dose | 7,5 g ; ratio = tasse pesée / dose | 7,5 g ; ratio 2,72 ; tasse égale à la machine selon David |
| Départ | ±0,3 g | +0,1 à 0,0 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,92 bar, 5,41 ml/s : atteint |
| Pré-infusion | 6 s, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g ; durée et volume rapprochés de la résistance | 5,97 s, 10,0 ml, 1,77 bar, 0 g : atteint ; 12,21 s et 43,8 ml pour 5,98 bar·s/g |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge 16 à 18 ml | +2,74 s : atteint ; **marge de 15,7 ml** : juste sous l'attendu |
| Montée | 8 bar vers +4 à +5 s ; pic sous 9,5 bar | +4,11 s, 8,71 bar : atteint |
| Consigne | au plafond au-dessus de ≈ 6,9 bar·s/g ; plus bas et plancher notés | sous le seuil : consigne de 8,3 à 6,97 bar, jamais au plancher |
| Résistance | 4,5 à 9 bar·s/g ; perte notée | **5,98 bar·s/g** : atteint, moitié basse ; perte non relevée |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 hors plafond et plancher | 1,25 g/s ; 1,30 g/s au plateau : atteint |
| Arrêt | pression à l'arrêt, à 0,5 s, remontée ; gouttes | 7,00 bar ; 7,08 bar à la fin de la purge ; remontée à 7,81 bar ; **0,7 g** : un peu sous 0,8 à 1,4 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,3 à 21,2 g ; cellule à ±0,3 g de la pesée | 19,7 g, 20,4 g : atteint ; égale à la pesée selon David |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 15 et 20 s | 17,3 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C ; durée sur le groupe rapprochée | +1,42 °C après 527 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 30/11 et des 29/11 | **bon** |

**Décision** (David). **Philos au chiffre 27 gardé**, **consigne à
90 °C** (92 °C depuis le 17/11). Le reste ne change pas : pré-infusion de
6 s sans fin sur le poids, **cible débit 1,30 g/s**, anticipation de
0,5 g, 7,5 g, coupelle renversée puis WDT, cible 20 g. La cible de
1,20 g/s attend l'infusion suivante, pour que le goût juge chaque
changement seul. La tasse n'est plus pesée à la cuisine : le poids est
celui de la cellule du bac.

*Repère de David : la recette du torréfacteur.* 18 g, 40 g en tasse
(ratio 2,22), panier de 58 mm, 22 à 26 s d'infusion totale, première
goutte après 5 s. Ramenée à 7,5 g, en supposant qu'elle compte depuis le
bouton : **16,7 g en tasse**, en 17 à 21 s de la goutte à la fin, soit
**≈ 0,8 à 1,0 g/s** (estimé). Aujourd'hui : 20,4 g (ratio 2,72) en
15,7 s de la goutte à l'arrêt, à 1,25 g/s depuis 8 bar. Nous tirons
**plus long en ratio et plus vite** que le torréfacteur. Ses 5 s jusqu'à
la goutte ne se comparent pas aux nôtres (14,95 s depuis la pompe) : notre
remplissage commence par remplir 34 à 45 ml de circuit, que son groupe
garde plein entre deux cafés. La galette du torréfacteur est aussi plus
épaisse (0,68 g/cm² dans 58 mm, contre 0,57 g/cm² dans le LM1 de 41 mm).

*Attendus estimés.* À 90 °C, l'eau est ≈ 3 % plus visqueuse qu'à 92 °C :
la résistance monterait de ≈ 3 %, bien moins que la dispersion du Philos.
L'hydraulique reste celle d'aujourd'hui : **résistance de 4,5 à
9 bar·s/g** au chiffre 27 (5,98 aujourd'hui, 7,26 et 9,72 avant le
nettoyage). Thermique : NTC vers 90 °C au départ, tasse de +0,1 à
+4,6 °C sur la consigne de 90 °C, selon la durée sur le groupe (+0,43 °C
après 483 s, +1,42 °C après 527 s, +2,4 à +2,7 °C après ≈ 1 040 s). Le
goût ne sépare pas la consigne de la dispersion de la galette ; à
résistance proche d'aujourd'hui (5 à 7 bar·s/g), il se lit contre
celui-ci.

**Prochaine infusion** : ViCafé, Philos 27, 7,5 g en panier (grains et
poids sortis notés), coupelle renversée puis WDT, **consigne 90 °C**,
pré-infusion de 6 s sans fin sur le poids, cible débit 1,30 g/s,
anticipation de 0,5 g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.20, **consigne 90 °C**, pré-infusion 6 s à 50 % sans fin sur le poids, cible débit 1,30 g/s, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains et poids sortis notés ; ramenés à 7,5 g |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | rinçage avant le guide ou non, noté ; retour à la consigne et durée sur le groupe |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 18 ml |
| Montée | 8 bar vers +4 à +5 s ; pic sous 9,5 bar |
| Consigne | au plafond au-dessus de ≈ 6,9 bar·s/g ; plus bas et temps au plancher notés |
| Résistance | **4,5 à 9 bar·s/g** |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 g/s hors plafond et plancher |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,6 à 1,4 g selon le débit et la pression à l'arrêt |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,2 à 21,2 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 15 et 20 s après le début de l'infusion |
| Chauffe | tasse entre +0,1 et +4,6 °C sur 90 °C ; durée sur le groupe rapprochée de l'écart en tasse |
| Mesures | TDS si possible |
| Tasse | goût au regard du 30/11 à 14 h 04 (bon, à 92 °C) |

### 1er décembre, 9 h 38 — `261201-094308`

**Contexte.** Écran et sensors 0.5.20, **consigne 90 °C** (92 °C hier),
pré-infusion de 6 s à 50 % sans fin sur le poids, anticipation de 0,5 g,
cible débit 1,30 g/s, plafond de 9,0 bar, remplissage à 100 % fini à
0,8 bar, cible 20 g. ViCafé, Philos au chiffre 27, troisième café après
le nettoyage du moulin. **7,8 g de grains, 7,7 g sortis** (0,1 g retenus,
0,3 g les deux fois précédentes), **0,2 g retirés** : 7,5 g dans le
panier. Moulure versée de la coupelle dans le panier
(transvasement), puis WDT. **Un bloc de mouture d'assez grande taille**
dans le panier, qui se cassait facilement à la cuillère. Infusion guidée.
Pas de TDS. Boîtier de l'écran à 31,9 °C et 37,5 %.

**Observé par David.** **Café north star** : aucune amertume, légère
acidité, très bon équilibre. David ne comprend pas la variance de la
résistance et ne change rien aux prochaines infusions pour la mesurer.
Piste de David : du channelling, si le moulin fait des petits blocs que
le WDT ne casse pas tous.

**Routine** : guide ouvert à 84,84 °C ; rinçage de 5,0 s, 28,1 ml,
32,4 g, pression maximale 0,30 bar. **Retour à la consigne en 541,1 s,
minimum de 77,2 °C** (346,5 s et 79,8 °C hier à 14 h 04, 75,2 s le 30/11
au matin). Porte-filtre en place **643,1 s** après la consigne ;
préparation de 172,1 s. Tasse de 125,1 g. Balance jamais perdue.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,16 → 0,24 bar |
| Remplissage | 8,02 s | 6,32 s, sur la pression | 34,5 ml (5,46 ml/s) | 0,24 → 0,88 bar |
| Pré-infusion | 14,34 s | 6,10 s, à l'échéance | 10,4 ml (1,71 ml/s) | 0,88 → 1,75 bar |
| Infusion | 20,44 s | 20,60 s | 29,3 ml | 1,75 → 8,74 bar (9,20 max) |

- **Départ** : entre −0,11 et +0,04 g de la capture jusqu'à l'infusion.
- **Pré-infusion à l'échéance**, 10,4 ml, fin à 1,75 bar (1,77 hier).
  Durée à faible débit : 6,32 + 6,10 = **12,42 s**, **44,9 ml** avant la
  rampe (12,21 s et 43,8 ml hier).
- **Première goutte (0,3 g) à 23,64 s, à 5,59 bar**, 53,0 ml, **+3,20 s**
  après le début de l'infusion (+2,74 s hier). Marge de remplissage :
  **18,5 ml** (15,7 ml hier).
- **Montée** : **8 bar à 24,36 s (+3,92 s)**, 1,0 g en tasse ; pic à
  **9,20 bar** à 25,79 s.
- **Régulation** : rampe 3,2 s, pression 0,6 s, **débit 14,9 s**. Passage
  au débit à +3,92 s, à 8,15 bar. **Consigne minimale de 8,76 bar** : la
  consigne reste au plafond, 9,0 bar jusque vers 34 s, puis descend à
  8,78 bar à l'arrêt.
- **Résistance de 7,77 bar·s/g** (même valeur ramenée à 7,5 g) de 26,46 à
  40,98 s, **à 8,91 ± 0,09 bar** : 1,15 g/s, 1,16 ml/s au Digmesa, pompe
  à 64 à 69 %, 2 516 tr/min, glissement de 3,03 ml/s.
- **Tenue de la galette** (fenêtres de 2 s, mesure ajoutée au script le
  1er décembre) : maximum de **9,47 bar·s/g** à 27,52 s, en première
  fenêtre ; **6,86 bar·s/g** en dernière fenêtre ; **perte de 28 %**. À
  pression constante, la perte se voit dans le débit : 1,04 g/s vers 28 s,
  1,21 g/s vers 40 s (`cup_flow_g_s`).
- **Temps à ≥ 8 bar : 16,68 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 16,68 s, 1,11 g/s** en tasse, 1,13 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (41,04 s), pour un arrêt demandé à
  19,5 g. **20,6 g en poids final**, **1,1 g de gouttes** à un arrêt à
  8,74 bar et ≈ 1,2 g/s.
- **Ratio 2,75** au script (20,6 / 7,5).
- **Après l'arrêt** : 7,84 bar à 0,5 s, minimum de 6,59 bar à 0,73 s,
  puis **remontée à 7,82 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **01/12 9 h 38, Philos 27, 90 °C** | 3,9 s | 8,4 s | 12,9 s | **19,6 s** |
  | 30/11 14 h 04, Philos 27, 92 °C | 3,6 s | 7,2 s | 11,2 s | 17,3 s |
  | 30/11 7 h 58, Philos 28, après nettoyage | 3,6 s | 6,2 s | 9,1 s | 13,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,09 °C au départ, +1,10 °C pendant le
remplissage, **+0,86 °C pendant la pré-infusion** (−1,97 °C hier) ;
92,42 °C au début de l'infusion, 90,47 à 93,83 °C pompe en marche,
90,72 °C à l'arrêt. **Tasse : 92,87 °C, +2,87 °C sur la consigne de
90 °C** (93,42 °C hier sur 92 °C : la tasse ne perd que 0,55 °C pour une
consigne plus basse de 2 °C).

**Lecture.**

- *Résistance, mesuré ; variance.* 7,77 bar·s/g, +30 % sur hier
  (5,98), même chiffre, même préparation, même café. Au chiffre 27, quatre
  infusions : 7,26, 9,72, 5,98, 7,77, moyenne 7,68, écart-type 1,55
  (**20 %**) ; au chiffre 28, six infusions : moyenne 5,21, écart-type
  1,30 (**25 %**). L'écart entre deux crans voisins (≈ 2,5 bar·s/g) est
  à peine plus grand que l'écart-type à un cran donné : un cran ne se
  juge pas sur une infusion.
- *Résistance et pression, estimé.* La résistance est mesurée à la
  pression que la consigne impose : 8,91 bar aujourd'hui, 7,75 bar hier,
  5,86 bar le 30/11 au matin. Une galette se compacte davantage sous une
  pression plus haute, et sa résistance monte avec la pression. Avec la
  cible débit, une galette un peu moins résistante fait baisser la
  consigne, et sa résistance mesurée baisse encore : la régulation
  **amplifie** l'écart entre deux galettes. La part de cet effet n'est
  pas mesurée (hypothèse non testée) ; une résistance relevée à pression
  égale, par exemple sur les premières secondes après 8 bar où toutes les
  infusions sont vers 8 à 9 bar, la séparerait. Le script ne la donne
  pas.
- *Blocs et channelling, hypothèse non testée.* Un bloc de mouture laissé
  dans la galette fait une zone plus dense à côté de zones plus lâches ;
  l'eau passe par les zones lâches. L'effet attendu irait plutôt vers une
  résistance **plus basse** et une galette qui s'ouvre en cours
  d'infusion (perte de ≈ 25 % le 30/11 au matin). Aujourd'hui, le bloc a
  été vu et cassé, et la résistance est haute : cela ne contredit pas la
  piste. Pour la tester sans rien changer, il suffit de noter à chaque
  infusion les blocs vus et le soin du WDT, et de les rapprocher de la
  résistance.
- *Rétention du moulin, mesuré.* 0,1 g retenus aujourd'hui, 0,3 g les
  deux fois précédentes : la rétention bouge encore après le nettoyage,
  comme prévu au 30/11. Les 7,5 g en panier restent égaux.
- *Régulation, mesuré.* Au-dessus du seuil de ≈ 6,9 bar·s/g, comme prévu :
  consigne au plafond, débit de 1,15 g/s au plateau, sous la cible.
- *Chauffe, mesuré.* +2,87 °C après 643 s sur le groupe : +0,43 °C après
  483 s, +1,42 °C après 527 s, +2,4 à +2,7 °C après ≈ 1 040 s. Le point
  d'aujourd'hui est au-dessus de ceux de ≈ 1 040 s : la durée sur le
  groupe n'explique pas tout. Le guide s'ouvre aujourd'hui à 84,84 °C,
  avec un long retour à la consigne (541 s, minimum 77,2 °C) ; un groupe
  encore en train de chauffer pendant l'attente est une piste (hypothèse
  non testée). La hausse de 0,86 °C en pré-infusion (−1,97 °C hier) n'est
  pas expliquée.
- *Goût, observé.* North star, à 7,77 bar·s/g, 1,11 g/s depuis 8 bar,
  18 g à 19,6 s, ratio 2,75, tasse à 92,87 °C. Hier, bon, à 5,98 bar·s/g,
  1,25 g/s et 93,42 °C. La north star du 20/11 était à 6,20 bar·s/g et
  18 g à 16,2 s. Rien ne sépare ici la consigne de 90 °C de la galette
  plus résistante.
- *Pression après l'arrêt, mesuré.* Onzième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 30/11 à 14 h 04 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains et poids sortis notés ; ramenés à 7,5 g | 27 ; 7,8 g de grains, 7,7 g sortis, 0,2 g retirés : 7,5 g |
| Préparation | coupelle renversée, puis WDT ; tassage de niveau | transvasement puis WDT ; **un bloc vu et cassé** |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,75 |
| Routine | rinçage avant le guide ou non ; retour à la consigne et durée sur le groupe | non signalé ; **retour en 541,1 s** (min. 77,2 °C) ; 643,1 s sur le groupe |
| Départ | ±0,3 g | −0,11 à +0,04 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,88 bar, 5,46 ml/s : atteint |
| Pré-infusion | 6 s, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g | 6,10 s, 10,4 ml, 1,75 bar, ≤ 0,04 g : atteint |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge de 15 à 18 ml | +3,20 s : atteint ; **marge de 18,5 ml** : juste au-dessus |
| Montée | 8 bar vers +4 à +5 s ; pic sous 9,5 bar | **+3,92 s** : juste avant ; 9,20 bar : atteint |
| Consigne | au plafond au-dessus de ≈ 6,9 bar·s/g | au plafond, 8,76 bar au plus bas : atteint |
| Résistance | 4,5 à 9 bar·s/g | **7,77 bar·s/g** : atteint |
| Débit | 1,0 à 1,45 g/s depuis 8 bar ; 1,30 ± 0,1 hors plafond et plancher | 1,11 g/s : atteint ; au plafond, 1,15 g/s |
| Arrêt | pression à l'arrêt et remontée ; gouttes de 0,6 à 1,4 g | 8,74 bar ; 7,84 bar à 0,5 s ; remontée à 7,82 bar ; 1,1 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,2 à 21,2 g au final | 19,5 g, 20,6 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 15 et 20 s | 19,6 s : atteint |
| Chauffe | tasse entre +0,1 et +4,6 °C sur 90 °C | +2,87 °C après 643 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 30/11 à 14 h 04 | **north star** : aucune amertume, légère acidité, très bon équilibre |

**Décision** (David). **Rien ne change**, sur plusieurs infusions, pour
mesurer la variance de la résistance : ViCafé, Philos 27, 7,5 g,
transvasement puis WDT, consigne 90 °C, pré-infusion de 6 s sans fin sur
le poids, cible débit 1,30 g/s, anticipation de 0,5 g, cible 20 g.

**Remarque de David.** Pour lui, la stabilité de la galette a contribué
au goût : une résistance qui tient jusqu'au bout. Une résistance qui
baisse en cours d'infusion serait un signe de channelling, même invisible,
parce que la régulation au débit le masque en partie. À suivre : la
résistance maximale et le temps passé au-dessus de 8 bar, comme
indicateurs de la qualité de la galette. Les deux mesures sont ajoutées
au script et à la [méthode](methode-infusion.md#télécharger-et-analyser-une-capture).

*Tenue de la galette, mesuré sur les infusions depuis la north star*
(même script, `--dose-g 7.5`) :

| Infusion | Résistance au plateau | Maximum → fin (2 s) | Perte | Pression du plateau | Temps à ≥ 8 bar / depuis 8 bar | Goût |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| 20/11 7 h 47, Philos 32 | 6,20 | 7,05 → 5,26 | 25 % | 8,81 bar | 12,28 / 12,28 s | **north star** |
| 27/11 14 h 41, Philos 28 | 4,98 | 5,48 → 4,54 | 17 % | 8,80 bar | 10,24 / 10,24 s | très bon |
| 28/11 8 h 02, Philos 28 | 7,26 | 9,84 → 6,23 | 37 % | 8,59 bar | 14,70 / 16,04 s | bon, peu d'acidité |
| 28/11 14 h 51, Philos 28 | 5,59 | 7,15 → 4,65 | 35 % | 7,55 bar | 5,55 / 13,41 s | bon, peu d'acidité |
| 29/11 10 h 22, Philos 28 | 5,49 | 6,58 → 4,91 | 25 % | 7,47 bar | 5,90 / 13,07 s | bon, légèrement acide |
| 29/11 13 h 19, Philos 28 | 4,62 | 5,93 → 4,13 | 30 % | 6,51 bar | 3,75 / 12,20 s | un peu d'amertume |
| 30/11 7 h 58, Philos 28 | 3,31 | 3,59 → 3,16 | 12 % | 5,86 bar | 0,90 / 9,18 s | un peu amer |
| 30/11 14 h 04, Philos 27 | 5,98 | 7,11 → 5,33 | 25 % | 7,75 bar | 6,31 / 14,35 s | bon |
| **01/12 9 h 38, Philos 27** | **7,77** | 9,47 → 6,86 | **28 %** | 8,91 bar | **16,68 / 16,68 s** | **north star** |

- *Perte, mesuré.* Toutes les galettes perdent de la résistance, de 12 à
  37 %, et celle d'aujourd'hui autant que les autres (28 %) : **la
  résistance n'a pas tenu jusqu'au bout**. La pression est restée au
  plafond, et la perte est passée dans le débit, de 1,04 à 1,21 g/s. Les
  deux north stars perdent 25 et 28 %, dans la moyenne ; la perte ne les
  distingue pas. La plus faible perte (12 %) est celle de la galette la
  moins résistante dès le départ, un café un peu amer.
- *Ce qui distingue les deux north stars, mesuré sur deux infusions.* Le
  **temps à ≥ 8 bar égal à toute la durée depuis 8 bar** (12,28 et
  16,68 s) et la pression du plateau la plus haute (8,81 et 8,91 bar).
  Les deux cafés amers ont passé moins de 4 s à ≥ 8 bar. Le 27/11 à
  14 h 41, très bon, est aussi resté à ≥ 8 bar du début à la fin ; le
  28/11 à 8 h 02, bon, presque. Deux north stars ne suffisent pas à
  l'établir, mais l'indicateur de David qui sépare le mieux les goûts est
  le temps à ≥ 8 bar, pas la perte.
- *Perte normale et channelling, estimé.* Une partie de la perte est
  attendue sans channelling : la galette se vide de ses solubles et ses
  fines migrent. Le channelling se lirait comme une perte **au-delà** de
  la plage habituelle de 25 à 30 %, ou une chute brusque d'une fenêtre à
  l'autre. Les 35 et 37 % du 28/11 en seraient les candidats.
- *Limite de la mesure, estimé.* La première fenêtre commence 2 s après
  8 bar ; le poids en tasse peut encore y retarder sur la pression, ce qui
  gonflerait le maximum. Au Digmesa, qui ne dépend pas de ce retard, le
  30/11 à 7 h 58 perdait aussi ≈ 25 % : la perte n'est pas qu'un effet
  de ce retard.

**Décision révisée** (David, même jour). **Cible débit désactivée** :
retour à la régulation à la pression seule, plafond de 9 bar, comme la
north star du 20/11. Le reste ne change pas, et la série pour mesurer la
variance continue. À pression égale, les résistances des infusions
suivantes se comparent sans l'effet de la régulation, qui amplifiait les
écarts. Pour David, la cible débit ne rend pas meilleur un café foncé ;
son rôle se rejouera avec un café clair ou les turbo shots.

*Attendus estimés.* Au chiffre 27, moyenne de 7,7 bar·s/g et écart-type
de 1,6 sur quatre infusions : **5 à 10,5 bar·s/g** à deux écarts-types.
Pression au plateau vers 8,8 à 8,9 bar sur toute l'infusion, donc débit
de **0,85 à 1,75 g/s** selon la galette (8,85 / résistance), en hausse en
cours d'infusion de la perte de la galette (12 à 37 % jusqu'ici). 18 g
entre 14 et 24 s. Gouttes de 0,9 à 1,6 g à ≈ 8,8 bar, selon le débit à
l'arrêt. Tasse de +0,4 à +3 °C sur 90 °C selon la durée sur le groupe et
le retour à la consigne.

**Prochaine infusion** : ViCafé, Philos 27, 7,5 g en panier (grains et
poids sortis notés), transvasement puis WDT, consigne 90 °C, pré-infusion
de 6 s sans fin sur le poids, **sans cible débit**, plafond de 9 bar,
anticipation de 0,5 g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.20, consigne 90 °C, pré-infusion 6 s à 50 % sans fin sur le poids, **sans cible débit**, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27, réglages inchangés ensuite pour mesurer la variance) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier |
| Préparation | transvasement puis WDT ; **blocs vus notés** |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 19 ml |
| Montée | 8 bar vers +3,5 à +5 s ; pic sous 9,5 bar |
| Régulation | pression seule ; aucune durée au débit |
| Résistance | **5 à 10,5 bar·s/g**, à 8,8 à 8,9 bar |
| Tenue | maximum, fin et perte notés (12 à 37 % jusqu'ici) ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | **0,85 à 1,75 g/s** depuis 8 bar, selon la résistance ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g selon le débit à l'arrêt |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion |
| Chauffe | tasse entre +0,4 et +3 °C sur 90 °C |
| Mesures | TDS si possible |
| Tasse | goût au regard du 01/12 à 9 h 38 (north star) |

### 1er décembre, 15 h 06 — `261201-150907`

**Contexte.** Écran et sensors 0.5.20, consigne 90 °C, pré-infusion de
6 s à 50 % sans fin sur le poids, **sans cible débit** (1,30 g/s ce
matin) : régulation à la pression seule, plafond de 9,0 bar ;
anticipation de 0,5 g, remplissage à 100 % fini à 0,8 bar, cible 20 g.
ViCafé, Philos au chiffre 27, **7,5 g de mouture**, transvasement puis
WDT, aucun bloc signalé. Infusion guidée. Pas de TDS. Boîtier de l'écran
à 34,0 °C et 33,1 %. Deuxième infusion de la série qui mesure la variance
du tassage et du moulin.

**Observé par David.** **Un peu moins plaisant que ce matin, mais
agréable. Légère acidité.**

**Routine** : guide ouvert à **81,88 °C** (84,84 °C ce matin) ; rinçage
de 5,0 s, 28,1 ml, 32,0 g, pression maximale 0,27 bar. **Retour à la
consigne en 213,1 s, minimum de 79,6 °C** (541,1 s et 77,2 °C ce matin).
Porte-filtre en place **771,6 s** après la consigne ; préparation de
235,7 s. Tasse de 115,9 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,16 → 0,25 bar |
| Remplissage | 8,02 s | 7,22 s, sur la pression | 39,8 ml (5,51 ml/s) | 0,25 → 0,93 bar |
| Pré-infusion | 15,24 s | 5,92 s, à l'échéance | 10,0 ml (1,70 ml/s) | 0,93 → **1,49 bar** |
| Infusion | 21,16 s | 18,64 s | 27,3 ml | 1,49 → 8,88 bar (9,10 max) |

- **Départ** : entre −0,05 et +0,07 g de la capture jusqu'à l'infusion.
- **Pré-infusion à l'échéance**, 10,0 ml, fin à **1,49 bar** (1,75 ce
  matin). Durée à faible débit : 7,22 + 5,92 = **13,14 s**, **49,8 ml**
  avant la rampe (12,42 s et 44,9 ml ce matin) : le remplissage dure
  0,9 s de plus.
- **Première goutte (0,3 g) à 24,04 s, à 6,37 bar**, 57,0 ml, **+2,88 s**
  après le début de l'infusion (+3,20 s ce matin). Marge de remplissage :
  **17,2 ml** (18,5 ml ce matin).
- **Montée** : **8 bar à 24,49 s (+3,33 s)**, 0,6 g en tasse ; pic à
  **9,10 bar** à 25,86 s.
- **Régulation** : rampe 2,8 s, **pression 13,4 s**, aucune durée au
  débit.
- **Résistance de 6,88 bar·s/g** (même valeur ramenée à 7,5 g) de 26,62 à
  39,68 s, **à 8,84 ± 0,04 bar** : 1,28 g/s, 1,29 ml/s au Digmesa, pompe
  à 64 à 72 %, 2 616 tr/min, glissement de 3,07 ml/s.
- **Tenue de la galette** : maximum de **8,68 bar·s/g** à 27,69 s, en
  première fenêtre ; **6,20 bar·s/g** en dernière fenêtre ; **perte de
  29 %**. Pression tenue à 8,8 bar : la perte passe tout entière dans le
  débit, **1,03 g/s vers 27,7 s, 1,22 vers 30 s, 1,43 vers 36 s, 1,51 vers
  38,6 s** (`cup_flow_series` du script, fenêtre de 2 s ; 1,04 → 1,21 g/s
  ce matin).
- **Temps à ≥ 8 bar : 15,30 s**, toute la durée depuis 8 bar (15,31 s).
- **Depuis 8 bar : 15,31 s, 1,24 g/s** en tasse, 1,23 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (39,80 s), pour un arrêt demandé à
  19,5 g. **20,8 g en poids final**, **1,3 g de gouttes** à un arrêt à
  8,89 bar et ≈ 1,5 g/s.
- **Ratio 2,77** au script (20,8 / 7,5).
- **Après l'arrêt** : 8,08 bar à 0,34 s, 7,42 bar à 0,47 s, minimum de
  6,32 bar à 0,59 s, puis **remontée à 7,59 bar** en fin de capture,
  pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **01/12 15 h 06, Philos 27, pression seule** | 4,0 s | 8,0 s | 12,2 s | **17,7 s** |
  | 01/12 9 h 38, Philos 27, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 30/11 14 h 04, Philos 27, 92 °C | 3,6 s | 7,2 s | 11,2 s | 17,3 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 89,99 °C au départ, +1,03 °C pendant le
remplissage, **−1,76 °C pendant la pré-infusion** (+0,86 °C ce matin,
−1,97 °C le 30/11 à 14 h 04) ; 89,71 °C au début de l'infusion, 89,71 à
92,80 °C pompe en marche, 91,29 °C à l'arrêt. **Tasse : 92,31 °C,
+2,31 °C sur la consigne de 90 °C** (+2,87 °C ce matin).

**Lecture.**

- *Résistance à pression égale, mesuré.* 6,88 bar·s/g à 8,84 bar, contre
  7,77 bar·s/g à 8,91 bar ce matin : **−11 %**, même chiffre, même café,
  même préparation, et cette fois à la même pression. C'est le premier
  écart entre deux galettes que l'effet de la régulation au débit ne
  touche pas. Au chiffre 27, cinq infusions : 7,26, 9,72, 5,98, 7,77,
  6,88, moyenne **7,52**, écart-type **1,39 (19 %)**. Seule celle de
  5,98 bar·s/g (30/11 à 14 h 04) a été mesurée sous le plafond, à
  7,75 bar ; les quatre autres sont à 8,84 à 8,91 bar (7,26 à 8,86 bar,
  9,72 à 8,87 bar, au script) : **moyenne de 7,91, écart-type de 1,26
  (16 %)** à pression égale. La régulation au débit n'explique donc qu'une
  petite part de la variance ; l'essentiel vient de la galette.
- *Tenue, mesuré.* Perte de 29 %, dans la plage habituelle de 25 à 30 %,
  sans chute brusque d'une fenêtre à l'autre : rien n'y signale du
  channelling. À pression constante, le débit monte de **47 %** (1,03 →
  1,51 g/s) ; ce matin, la consigne descendait de 9,0 à 8,78 bar en fin
  d'infusion, ce qui retenait en partie cette hausse.
- *Temps à ≥ 8 bar, mesuré sur une infusion.* Égal à toute la durée
  depuis 8 bar, comme les deux north stars, pour un café « agréable » mais
  un peu en dessous de ce matin. L'indicateur ne suffit donc pas à faire
  une north star ; il reste vrai que les deux cafés amers étaient sous
  4 s.
- *Goût, observé ; causes non séparées.* Par rapport à ce matin : galette
  moins résistante (6,88 contre 7,77), débit plus haut (1,24 contre
  1,11 g/s depuis 8 bar), 18 g à 17,7 s au lieu de 19,6 s, ratio 2,77
  contre 2,75, tasse à +2,31 °C au lieu de +2,87 °C. La north star du
  20/11 était à 6,20 bar·s/g et 18 g à 16,2 s : la résistance seule ne
  classe pas les trois cafés. La différence de goût est faible et peut
  aussi venir de la tasse du matin et de celle de l'après-midi (hypothèse
  non testée).
- *Cible débit désactivée, estimé.* Le débit passe 1,30 g/s vers 33 s ;
  avec la cible, la consigne aurait quitté le plafond pour les ≈ 7
  dernières secondes, comme ce matin en plus faible (9,0 → 8,78 bar). La
  pression seule a donc changé la fin de l'infusion, pas le début : la
  première moitié, à la même pression que ce matin, montre déjà la
  galette moins résistante (8,68 contre 9,47 bar·s/g en première
  fenêtre).
- *Pré-infusion et remplissage, mesuré.* Fin de pré-infusion à 1,49 bar,
  remplissage plus long (7,22 s, 39,8 ml) : comme le 30/11, une galette
  moins résistante laisse le remplissage durer plus longtemps.
- *Chauffe, mesuré.* +2,31 °C après 772 s sur le groupe : entre +1,42 °C
  (527 s) et +2,4 à +2,7 °C (≈ 1 040 s) ; le point de ce matin (+2,87 °C
  après 643 s) reste au-dessus de cette tendance. La baisse de 1,76 °C
  pendant la pré-infusion ressemble à celle du 30/11 à 14 h 04
  (−1,97 °C) ; les deux sont des infusions de l'après-midi, la hausse de
  ce matin non. Pas d'explication mesurée.
- *Rétention du moulin.* Poids des grains non donné : rétention non
  relevée.
- *Pression après l'arrêt, mesuré.* Douzième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 01/12 à 9 h 38 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier | 27 ; 7,5 g de mouture ; grains non notés |
| Préparation | transvasement puis WDT ; blocs vus notés | inchangée ; aucun bloc signalé |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,77 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe | 81,88 °C ; retour en 213,1 s (min. 79,6 °C) ; 771,6 s sur le groupe |
| Départ | ±0,3 g | −0,05 à +0,07 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,93 bar, 5,51 ml/s : atteint |
| Pré-infusion | 6 s, 10 à 12 ml, fin vers 1,5 à 1,9 bar ; poids ≤ 0,5 g | 5,92 s, 10,0 ml, **1,49 bar** : juste sous la plage ; 0,07 g au plus |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge de 15 à 19 ml | +2,88 s, 17,2 ml : atteint |
| Montée | 8 bar vers +3,5 à +5 s ; pic sous 9,5 bar | **+3,33 s** : juste avant ; 9,10 bar : atteint |
| Régulation | pression seule ; aucune durée au débit | rampe 2,8 s, pression 13,4 s : atteint |
| Résistance | 5 à 10,5 bar·s/g, à 8,8 à 8,9 bar | **6,88 bar·s/g à 8,84 bar** : atteint |
| Tenue | maximum, fin et perte ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 8,68 → 6,20, **29 %** ; 15,30 / 15,31 s : atteint |
| Débit | 0,85 à 1,75 g/s depuis 8 bar ; hausse notée | 1,24 g/s : atteint ; **1,03 → 1,51 g/s** |
| Arrêt | pression à l'arrêt et remontée ; gouttes de 0,9 à 1,6 g | 8,89 bar ; minimum de 6,32 bar à 0,59 s ; remontée à 7,59 bar ; 1,3 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,8 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 14 et 24 s | 17,7 s : atteint |
| Chauffe | tasse entre +0,4 et +3 °C sur 90 °C | +2,31 °C après 772 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 01/12 à 9 h 38 (north star) | un peu moins plaisant, agréable, légère acidité |

**Décision** (David). **La série continue sans rien changer** : ViCafé,
Philos 27, 7,5 g, transvasement puis WDT, consigne 90 °C, pré-infusion de
6 s sans fin sur le poids, sans cible débit, plafond de 9 bar,
anticipation de 0,5 g, cible 20 g.

**Remarque de David.** Le WDT est bon, il peut difficilement faire mieux.
Le tassage est manuel : la force varie peut-être d'une infusion à
l'autre. Piste non mesurée ; rien dans la capture ne la sépare du moulin.

*Attendus estimés.* À pression égale (8,84 à 8,91 bar), quatre infusions
au chiffre 27 : moyenne de 7,91 bar·s/g, écart-type de 1,26 : **5,4 à
10,4 bar·s/g** à deux écarts-types. Débit de **0,85 à 1,65 g/s** depuis
8 bar (8,85 / résistance), en hausse en cours d'infusion de la perte de
la galette (25 à 30 % les deux dernières fois). Le reste comme au 01/12 à
9 h 38.

**Prochaine infusion** : ViCafé, Philos 27, 7,5 g en panier (grains et
poids sortis notés), transvasement puis WDT, consigne 90 °C, pré-infusion
de 6 s sans fin sur le poids, sans cible débit, plafond de 9 bar,
anticipation de 0,5 g.

| Point | Attendu (prochaine infusion, écran et sensors 0.5.20, consigne 90 °C, pré-infusion 6 s à 50 % sans fin sur le poids, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27, réglages inchangés pour mesurer la variance) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier |
| Préparation | transvasement puis WDT ; blocs vus notés |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,4 à 1,9 bar ; poids ≤ 0,5 g |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 19 ml |
| Montée | 8 bar vers +3 à +5 s ; pic sous 9,5 bar |
| Régulation | pression seule ; aucune durée au débit |
| Résistance | **5,4 à 10,4 bar·s/g**, à 8,8 à 8,9 bar |
| Tenue | maximum, fin et perte notés (12 à 37 % jusqu'ici) ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | **0,85 à 1,65 g/s** depuis 8 bar ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g selon le débit à l'arrêt |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion |
| Chauffe | tasse entre +0,4 et +3 °C sur 90 °C |
| Mesures | TDS si possible |
| Tasse | goût au regard du 01/12 à 9 h 38 (north star) et de 15 h 06 (agréable) |

### 2 décembre, 13 h 39 — `261202-134046`

**Contexte.** **Première infusion avec la pompe MPB015**, écran et sensors
**0.5.21** (0.5.20 et MPB003 hier). Pourcentages ramenés au même débit en
sortie libre : remplissage à **40 %** (100 %), pré-infusion de 6 s à
**25 %** (50 %) sans fin sur le poids, plafond de l'infusion à **60 %**
(100 %). Le reste inchangé : consigne 90 °C, sans cible débit, plafond de
9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27, **7,5 g de
mouture**, transvasement puis WDT. Infusion guidée. Pas de TDS. Boîtier
de l'écran à 34,7 °C et 33,4 %. La machine a été ouverte pour les essais
de la pompe et remontée juste avant ; la base de la cellule a été
démontée, puis vérifiée (100 g posés, 100 g lus). Essais de la matinée
dans [pompe-engrenage.md](pompe-engrenage.md#mpb015-dans-la-machine--plan-dessai-firmware-0521).

**Observé par David.** **20,8 g sur la balance de cuisine**, comme la
balance de la machine. **Le remplissage et la pré-infusion n'ont pas fait
sortir la première goutte** ; la pression a ensuite bien été tenue.

**Routine** : guide ouvert à **89,22 °C** (81,88 °C hier à 15 h 06) ;
rinçage de 5,0 s, 27,7 ml, 21,0 g, pression maximale 0,33 bar. **Retour à
la consigne en 0,0 s**, minimum de 83,6 °C pendant l'attente. Porte-filtre
en place **266,4 s** après la consigne ; préparation de 149,2 s. Tasse de
125,1 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,43 → 0,48 bar |
| Remplissage | 8,01 s | 6,27 s, sur la pression | 27,3 ml (4,36 ml/s) | 0,48 → 0,85 bar |
| Pré-infusion | 14,28 s | 6,11 s, à l'échéance | 12,4 ml (2,04 ml/s) | 0,85 → **1,78 bar** |
| Infusion | 20,38 s | 16,86 s | 32,5 ml | 1,78 → 8,97 bar (9,25 max) |

- **Départ** : entre −0,05 et +0,03 g de la capture jusqu'à l'infusion.
- **Remplissage plus lent et plus court** : 4,36 ml/s au lieu de 5,51,
  fin sur la pression à 0,85 bar après **27,3 ml** (39,8 ml hier).
- **Pré-infusion à l'échéance**, 12,4 ml (10,0 hier), fin à **1,78 bar**
  (1,49 hier). Durée à faible débit : 6,27 + 6,11 = **12,38 s**,
  **39,7 ml** avant la rampe (13,14 s et 49,8 ml hier).
- **Première goutte (0,3 g) à 22,52 s, à 3,04 bar**, 45,4 ml, **+2,14 s**
  après le début de l'infusion (+2,88 s hier). Marge de remplissage :
  **18,1 ml** (17,2 ml hier).
- **Montée** : **8 bar à 24,46 s (+4,08 s)**, 2,1 g en tasse (0,6 g
  hier) ; pic à **9,25 bar** à 26,41 s.
- **Régulation** : rampe 3,4 s, **pression 11,9 s**, aucune durée au
  débit.
- **Résistance de 6,45 bar·s/g** (même valeur ramenée à 7,5 g) de 26,61 à
  37,08 s, **à 9,02 ± 0,05 bar** : 1,40 g/s, 1,50 ml/s au Digmesa, pompe
  à **46 à 47 %**, 1 184 tr/min, 7,09 ml/s refoulés, **glissement de
  5,59 ml/s**. Avec la MPB003, le plateau restait sous la consigne
  (8,84 bar hier, pompe à 64 à 72 %).
- **Tenue de la galette** : maximum de **6,88 bar·s/g** à 27,67 s, en
  première fenêtre ; **6,10 bar·s/g** en dernière fenêtre ; **perte de
  11 %**, la plus faible de la série (12 à 37 % jusqu'ici). À 9,02 bar,
  le débit passe de ≈ 1,31 à ≈ 1,48 g/s (pression / résistance de
  fenêtre), **+13 %** (+47 % hier).
- **Temps à ≥ 8 bar : 12,78 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 12,78 s, 1,36 g/s** en tasse, 1,51 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (37,24 s), pour un arrêt demandé à
  19,5 g. **20,9 g en poids final** (20,8 g à la balance de cuisine),
  **1,4 g de gouttes**.
- **Ratio 2,79** au script (20,9 / 7,5).
- **Après l'arrêt** : 7,32 bar à 0,64 s, minimum de 6,81 bar à 1,13 s,
  puis **remontée à 8,02 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **02/12 13 h 39, MPB015, Philos 27, pression seule** | 3,2 s | 6,5 s | 10,2 s | **15,9 s** |
  | 01/12 15 h 06, Philos 27, pression seule | 4,0 s | 8,0 s | 12,2 s | 17,7 s |
  | 01/12 9 h 38, Philos 27, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,05 °C au départ, **+2,50 °C pendant le
remplissage** (+1,03 °C hier), +0,42 °C pendant la pré-infusion
(−1,76 °C hier) ; 93,01 °C au début de l'infusion, 90,10 à 93,23 °C
pompe en marche, 90,11 °C à l'arrêt. **Tasse : 92,07 °C, +2,07 °C sur la
consigne de 90 °C** (+2,31 °C hier). Minimum pendant l'écoulement :
90,10 °C ; minimum total de 87,80 °C dans les 10 s après l'arrêt, 88,05 °C
en fin de capture. Énergie, commande / SSR : précharge 8,32 / 8,28 kJ,
remplissage 6,77 / 6,92 kJ, pré-infusion 4,55 / 4,95 kJ, infusion 1,62 /
1,67 kJ.

**Lecture.**

- *Pompe, mesuré.* La MPB015 tient **9,02 ± 0,05 bar à 46 à 47 %**, pour
  ≈ 48 % prévus ; pic à 9,25 bar, sous les 9,5 bar attendus. Le glissement
  de 5,59 ml/s à 9 bar est celui du banc et des essais du matin (5,3 à
  5,5). La MPB003 plafonnait sous la consigne ; la pression du plateau
  passe de 8,84 à 9,02 bar (+2 %), trop peu pour changer la comparaison
  des résistances.
- *Première goutte, mesuré.* Elle arrive **+2,14 s après le début de
  l'infusion**, à 3,04 bar, comme dans toute la série (+2,88 et +3,20 s
  hier) : avec une pré-infusion de 6 s à faible débit, la goutte n'est
  jamais sortie avant la rampe. La marge de remplissage (18,1 ml) est dans
  la plage habituelle.
- *Remplissage plus court, mesuré ; cause non mesurée.* 39,7 ml avant la
  rampe au lieu de 49,8 ml, pour la même marge jusqu'à la goutte. Le
  remplissage s'arrête bien sur la pression (0,80 bar à 14,02 s, 10 s au
  plus), après 27,3 ml au lieu de 39,8 ml : le plus petit volume de la
  série (33,3 à 52,2 ml avec la MPB003). **La pression de départ est plus
  haute** : ≈ 0,40 bar pendant les 15 premiers ml, contre 0,25 à 0,38 bar
  avec la MPB003 (0,27 hier), à débit plus faible. Il ne reste que
  ≈ 0,45 bar à monter jusqu'au seuil, contre 0,66 bar hier ; la pression
  se met à monter après ≈ 15 ml au lieu de ≈ 26 ml. Cause de ce départ à
  0,4 bar non mesurée : zéro du capteur à chaud, ou chaudière fermée qui
  garde 0,43 à 0,48 bar pendant la précharge (0,25 hier).
- *Résistance, mesuré.* 6,45 bar·s/g, dans la plage de la série (5,4 à
  10,4), sous la moyenne de 7,91 à pression égale. Une infusion ne sépare
  pas la pompe de la variance de la galette.
- *Tenue, mesuré ; cause non séparée.* Perte de **11 %**, la plus faible
  relevée, et +13 % de débit seulement en cours d'infusion. Trois choses
  ont changé à la fois : la pompe, la pré-infusion plus chargée (12,4 ml,
  1,78 bar) et la galette du jour. Rien ne les sépare sur une infusion.
- *Arrivée, mesuré.* 18 g à 15,9 s, la plus rapide de la série et proche
  de la north star du 20/11 (16,2 s), avec un débit plus régulier.
- *Chauffe, mesuré.* +2,07 °C en tasse après 266 s sur le groupe. La
  hausse de 2,50 °C pendant le remplissage vient probablement des 12,5 ml
  d'eau froide en moins à la même précharge (estimé).
- *Rétention du moulin.* Poids des grains non donné : rétention non
  relevée.
- *Pression après l'arrêt, mesuré.* Treizième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 01/12 à 15 h 06 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier | 27 ; 7,5 g de mouture ; grains non notés |
| Préparation | transvasement puis WDT ; blocs vus notés | inchangée ; aucun bloc signalé |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,79 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,22 °C ; retour en 0,0 s (min. 83,6 °C) ; 266,4 s sur le groupe |
| Départ | ±0,3 g | −0,05 à +0,03 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar, ≈ 5,4 à 5,7 ml/s | 0,85 bar, **4,36 ml/s** : débit sous la plage, attendu de la MPB003 |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,4 à 1,9 bar ; poids ≤ 0,5 g | 6,11 s, **12,4 ml**, 1,78 bar : volume juste au-dessus ; 0,03 g au plus |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge de 15 à 19 ml | +2,14 s, 18,1 ml : atteint |
| Montée | 8 bar vers +3 à +5 s ; pic sous 9,5 bar | +4,08 s ; 9,25 bar : atteint |
| Régulation | pression seule ; aucune durée au débit | rampe 3,4 s, pression 11,9 s : atteint |
| Résistance | 5,4 à 10,4 bar·s/g, à 8,8 à 8,9 bar | **6,45 bar·s/g à 9,02 bar** : atteint, pression un peu au-dessus |
| Tenue | maximum, fin et perte notés (12 à 37 %) ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 6,88 → 6,10, **11 %** : sous la plage ; 12,78 / 12,78 s : atteint |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse notée | 1,36 g/s : atteint ; ≈ 1,31 → 1,48 g/s |
| Arrêt | pression à l'arrêt et remontée ; gouttes de 0,9 à 1,6 g | 8,97 bar ; minimum de 6,81 bar à 1,13 s ; remontée à 8,02 bar ; 1,4 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,9 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé ; 20,8 g à la balance de cuisine |
| Arrivée | 18 g entre 14 et 24 s | 15,9 s : atteint |
| Chauffe | tasse entre +0,4 et +3 °C sur 90 °C | +2,07 °C après 266 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 01/12 à 9 h 38 (north star) et de 15 h 06 | non bue : David ne boit pas la première infusion après un changement de pompe |

**Décision** (David). **Deuxième infusion sans rien changer**, celle-là goûtée.

### 2 décembre, 14 h 00 — `261202-140218`

**Contexte.** Réglages de 13 h 39 inchangés : MPB015, écran et sensors
0.5.21, remplissage à 40 %, pré-infusion de 6 s à 25 % sans fin sur le
poids, plafond de 60 %, consigne 90 °C, sans cible débit, plafond de
9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27, 7,5 g,
transvasement puis WDT. Infusion guidée. Pas de TDS. Boîtier de l'écran à
37,0 °C et 32,8 %.

**Observé par David.** **Café très bon.** Première goutte pendant
l'infusion. **Galette plus dégradée qu'à 13 h 39**, à l'œil, porte-filtre
retiré.

**Routine** : guide ouvert à **89,56 °C** ; rinçage de 5,1 s, 29,7 ml,
25,7 g, pression maximale 0,26 bar. **Retour à la consigne en 0,0 s**,
minimum de 84,0 °C pendant l'attente. Porte-filtre en place **129,5 s**
après la consigne ; préparation de 179,0 s. Tasse de 125,4 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,12 s | — | 0,48 → 0,54 bar |
| Remplissage | 8,12 s | 6,20 s, sur la pression | 27,3 ml (4,40 ml/s) | 0,54 → 0,85 bar |
| Pré-infusion | 14,32 s | 6,07 s, à l'échéance | 12,4 ml (2,05 ml/s) | 0,85 → **1,80 bar** |
| Infusion | 20,39 s | 17,37 s | 30,9 ml | 1,80 → 8,98 bar (9,35 max) |

- **Départ** : entre −0,03 et +0,10 g de la capture jusqu'à l'infusion.
- **Fin réelle du remplissage** : 0,85 bar, passage en pré-infusion à
  14,32 s (0,85 bar à 14,28 s à 13 h 39).
- **Remplissage identique à 13 h 39** : 27,3 ml, pression à ≈ 0,40 bar
  pendant les 11 premiers ml, puis montée jusqu'au seuil. Le départ à
  0,4 bar se répète ; précharge à 0,48 → 0,54 bar.
- **Pré-infusion à l'échéance**, 12,4 ml, fin à 1,80 bar. Durée à faible
  débit : **12,27 s, 39,7 ml** avant la rampe.
- **Première goutte (0,3 g) à 22,58 s, à 3,38 bar**, 45,4 ml, **+2,19 s**
  après le début de l'infusion. Marge de remplissage : **18,1 ml**.
- **Montée** : **8 bar à 24,29 s (+3,89 s)**, 2,0 g en tasse ; pic à
  **9,35 bar** à 25,65 s.
- **Régulation** : rampe 3,4 s, **pression 12,4 s**, aucune durée au
  débit.
- **Résistance de 6,78 bar·s/g** (même valeur ramenée à 7,5 g) de 26,41 à
  37,64 s, **à 9,03 ± 0,06 bar** : 1,33 g/s, 1,36 ml/s au Digmesa, pompe
  à 45 à 46 %, 1 167 tr/min, 6,94 ml/s refoulés, glissement de 5,58 ml/s.
- **Tenue de la galette** : **7,17 bar·s/g** en première fenêtre, maximum
  de **7,22 bar·s/g à 31,37 s**, au milieu du plateau, **6,63 bar·s/g** en
  dernière fenêtre ; **perte de 8 %**. À 9,03 bar, le débit passe de
  ≈ 1,26 à ≈ 1,36 g/s (pression / résistance de fenêtre), **+8 %**.
- **Temps à ≥ 8 bar : 13,47 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 13,47 s, 1,30 g/s** en tasse, 1,40 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (37,76 s). **20,8 g en poids final**,
  **1,3 g de gouttes**.
- **Ratio 2,77** au script (20,8 / 7,5).
- **Après l'arrêt** : minimum de 6,74 bar à 0,69 s, puis **remontée à
  7,32 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **02/12 14 h 00, MPB015** | 3,0 s | 6,6 s | 10,5 s | **16,4 s** |
  | 02/12 13 h 39, MPB015 | 3,2 s | 6,5 s | 10,2 s | 15,9 s |
  | 01/12 15 h 06, MPB003 | 4,0 s | 8,0 s | 12,2 s | 17,7 s |
  | 01/12 9 h 38, MPB003, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,14 °C au départ, +2,03 °C pendant le remplissage,
+0,54 °C pendant la pré-infusion ; 92,70 °C au début de l'infusion, 90,13
à **94,58 °C** pompe en marche, 90,74 °C à l'arrêt. **Tasse : 93,04 °C,
+3,04 °C sur la consigne de 90 °C** (+2,07 °C à 13 h 39). Minimum pendant
l'écoulement : 90,13 °C ; minimum total de 87,91 °C en fin de capture,
10 s après l'arrêt. Énergie, commande / SSR : précharge 8,45 / 8,29 kJ,
remplissage 6,70 / 6,64 kJ, pré-infusion 4,53 / 4,24 kJ, **infusion 0 /
0 kJ** (1,62 / 1,67 kJ à 13 h 39) : la NTC est restée au-dessus de la
consigne pendant toute l'infusion.

**Lecture.**

- *Répétabilité, mesuré.* Deux infusions de suite à la MPB015 : même
  remplissage (27,3 ml), même pré-infusion (12,4 ml, 1,78 et 1,80 bar),
  même goutte (+2,1 et +2,2 s, 45,4 ml), même plateau (9,02 et 9,03 bar à
  45 à 47 %), résistances de 6,45 et 6,78 bar·s/g (+5 %), pertes de 11 et
  8 %. Avec la MPB003, au chiffre 27, l'écart-type de la résistance était
  de 16 % ; deux infusions ne suffisent pas à dire si la dispersion baisse.
- *Tenue, mesuré.* La résistance monte jusqu'au milieu du plateau avant
  de baisser : la galette ne s'ouvre qu'en fin d'infusion, et peu (8 %).
  Avec la MPB003, le maximum tombait en première fenêtre, et la perte
  allait de 12 à 37 %. **David voit pourtant la galette plus dégradée**
  qu'à 13 h 39 : l'aspect après l'infusion ne suit pas la perte mesurée,
  ici sur deux infusions.
- *Départ du remplissage à 0,4 bar, mesuré deux fois.* Durable avec la
  MPB015 ; la cause reste à mesurer (zéro du capteur à chaud, ou pression
  gardée par la chaudière fermée).
- *Pic à 9,35 bar, mesuré.* 0,1 bar au-dessus de 13 h 39, sous les
  9,5 bar attendus. L'OPV ouvre vers 9,4 bar (essai du matin) : la marge
  n'est que de 0,05 bar à ce pic.
- *Chauffe, mesuré ; cause non séparée.* **+3,04 °C**, juste au-dessus de
  la plage attendue (+0,4 à +3 °C), après **129,5 s** seulement sur le
  groupe. Avec la MPB003, la tasse était plus chaude quand le porte-filtre
  restait plus longtemps ; ici, c'est l'inverse (+2,07 °C après 266 s).
  La NTC monte à 94,58 °C pompe en marche (93,23 °C à 13 h 39). La
  précharge de 8 s à 90 % a été réglée pour ≈ 45 à 50 ml d'eau froide
  avant la rampe ; la MPB015 n'en fait entrer que 39,7 ml : l'excès de
  précharge chauffe davantage (estimé, non simulé).
- *Goût, observé.* **Très bon**, avec une galette d'aspect plus dégradé ;
  18 g à 16,4 s, comme la north star du 20/11 (16,2 s).
- *Pression après l'arrêt, mesuré.* Quatorzième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 01/12 à 15 h 06,
reconduit à 13 h 39 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier | 27 ; 7,5 g ; grains non notés |
| Préparation | transvasement puis WDT ; blocs vus notés | inchangée ; aucun bloc signalé |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,77 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,56 °C ; retour en 0,0 s (min. 84,0 °C) ; 129,5 s sur le groupe |
| Départ | ±0,3 g | −0,03 à +0,10 g : atteint |
| Remplissage | fin sur la pression vers 0,9 bar | 0,85 bar, 4,40 ml/s, 27,3 ml : comme à 13 h 39 |
| Pré-infusion | 6 s à l'échéance, 10 à 12 ml, fin vers 1,4 à 1,9 bar ; poids ≤ 0,5 g | 6,07 s, 12,4 ml, 1,80 bar ; 0,10 g au plus : atteint |
| Mouillage | goutte entre la fin de pré-infusion et +3,5 s ; marge de 15 à 19 ml | +2,19 s, 18,1 ml : atteint |
| Montée | 8 bar vers +3 à +5 s ; pic sous 9,5 bar | +3,89 s ; 9,35 bar : atteint |
| Régulation | pression seule ; aucune durée au débit | rampe 3,4 s, pression 12,4 s : atteint |
| Résistance | 5,4 à 10,4 bar·s/g | 6,78 bar·s/g à 9,03 bar : atteint |
| Tenue | maximum, fin et perte notés ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 7,22 au milieu, → 6,63, **8 %** ; 13,47 / 13,47 s : atteint |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse notée | 1,30 g/s : atteint ; ≈ 1,26 → 1,36 g/s |
| Arrêt | pression à l'arrêt et remontée ; gouttes de 0,9 à 1,6 g | 8,98 bar ; minimum de 6,74 bar à 0,69 s ; remontée à 7,32 bar ; 1,3 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,8 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 14 et 24 s | 16,4 s : atteint |
| Chauffe | tasse entre +0,4 et +3 °C sur 90 °C | **+3,04 °C** après 130 s : juste au-dessus |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard des north stars | **très bon** ; galette plus dégradée à l'œil |

**Décision** (David). **Rien ne change** : MPB015, 0.5.21, ViCafé,
Philos 27, 7,5 g, transvasement puis WDT, consigne 90 °C, remplissage à
40 % fini à 0,8 bar, pré-infusion de 6 s à 25 % sans fin sur le poids,
plafond de 60 %, sans cible débit, plafond de 9 bar, anticipation de
0,5 g, cible 20 g.

**Remarque de David.** Prolonger le remplissage viserait une première
goutte pendant la pré-infusion ; c'est le goût qui tranchera, et la
tasse de 14 h 00 est très bonne sans elle. Le levier, si besoin : le seuil
de fin du remplissage (`filling.pressure_bar`, ≈ 0,95 bar pour ≈ 30 à
32 ml, estimé sur les deux courbes de la MPB015), sans firmware.

*Attendus estimés.* Les deux infusions à la MPB015 donnent les plages
hydrauliques ; la résistance garde la plage de la série au chiffre 27 avec
la MPB003, deux infusions ne suffisant pas à la resserrer.

**Prochaine infusion** : réglages inchangés.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 0.5.21, remplissage 40 % à 0,8 bar, pré-infusion 6 s à 25 %, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier |
| Préparation | transvasement puis WDT ; blocs vus notés |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,85 bar, 4,3 à 4,5 ml/s, **25 à 35 ml** ; pression d'écoulement ≈ 0,4 bar notée |
| Pré-infusion | 6 s à l'échéance, 11 à 14 ml, fin vers 1,6 à 2,0 bar ; poids ≤ 0,5 g |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 20 ml |
| Montée | 8 bar vers +3,5 à +4,5 s ; **pic sous 9,4 bar** (ouverture de l'OPV) |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 44 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar |
| Tenue | maximum, instant, fin et perte notés (8 et 11 % à la MPB015, 12 à 37 % avant) ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; énergie pendant l'infusion notée (0 et 1,6 kJ) ; durée sur le groupe notée |
| Mesures | TDS si possible |
| Tasse | goût au regard de 14 h 00 (très bon) ; aspect de la galette noté |

### 3 décembre, 8 h 27 — `261203-083007`

**Contexte.** Troisième infusion à la MPB015, deuxième goûtée ; **première
en écran et sensors 1.0.0** (0.5.21 hier). Le passage à 1.0.0 ne change
que le contrôle de version de la chauffe entre l'écran et la carte
sensors ; rien dans la régulation ni dans les phases. Réglages
inchangés : remplissage à 40 % fini à 0,8 bar, pré-infusion de 6 s à 25 %
sans fin sur le poids, plafond de 60 %, consigne 90 °C, sans cible débit,
plafond de 9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27,
**7,5 g de mouture**, transvasement puis WDT. Infusion guidée, la première
du matin. Pas de TDS. Boîtier de l'écran à 36,2 °C et 27,0 %.

**Observé par David.** **Moins bonne que la première infusion à la
MPB015** : jet moins « onctueux », galette plus dégradée, goût un peu plus
« channelisé », **acidité et amertume en même temps**. **Électricité
statique forte** : 7,85 g de grains au moulin, **7,4 g sortis** d'abord,
7,8 g après le « dose finisher » du Philos ; au transvasement, une bonne
part de la mouture est restée collée au fond du dosing cup, et la mouture
s'agglomère : le WDT compte davantage. Humidité : salon à 43 % (point de
rosée 8,7 °C), extérieur à 91 % (point de rosée 3,4 °C). Le RDT réduirait
la statique ; David s'en méfie, de peur qu'une mouture humide colle aux
parois du moulin et l'encrasse.

**Routine** : guide ouvert à **88,57 °C** ; rinçage de 5,0 s, 29,7 ml,
27,9 g, pression maximale 0,26 bar. **Retour à la consigne en 42,2 s**,
minimum de 84,6 °C pendant l'attente. Porte-filtre en place **807,0 s**
après la consigne ; préparation de 183,1 s. Tasse de 117,9 g (125,4 g
hier).

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,46 → 0,55 bar |
| Remplissage | 8,01 s | 6,39 s, sur la pression | 28,1 ml (4,40 ml/s) | 0,55 → 0,88 bar |
| Pré-infusion | 14,40 s | 6,07 s, à l'échéance | 12,0 ml (1,98 ml/s) | 0,88 → **1,77 bar** |
| Infusion | 20,47 s | 18,99 s | 28,5 ml | 1,77 → 8,89 bar (9,41 max) |

- **Départ** : entre −0,03 et +0,08 g de la capture jusqu'à l'infusion.
- **Fin réelle du remplissage** : premier paquet à 0,83 bar à 14,20 s,
  passage en pré-infusion à 14,40 s à **0,88 bar** (0,85 bar hier).
- **Remplissage comme hier** : 28,1 ml, pression d'écoulement de 0,38 à
  0,40 bar pendant les 12 premiers ml, puis montée jusqu'au seuil.
- **Pré-infusion à l'échéance**, 12,0 ml, fin à 1,77 bar. Durée à faible
  débit : **12,46 s, 40,1 ml** avant la rampe (12,27 s et 39,7 ml hier à
  14 h 00).
- **Première goutte (0,3 g) à 22,70 s, à 3,82 bar**, 46,2 ml, **+2,23 s**
  après le début de l'infusion. Marge de remplissage : **18,1 ml**, la même
  que les deux infusions d'hier.
- **Montée** : **8 bar à 23,77 s (+3,31 s)**, 1,1 g en tasse (2,0 g hier) ;
  pic à **9,41 bar** à 25,11 s.
- **Régulation** : rampe 2,5 s, **pression 15,4 s**, aucune durée au
  débit.
- **Résistance de 7,42 bar·s/g** (même valeur ramenée à 7,5 g) de 25,78 à
  39,26 s, **à 8,99 ± 0,07 bar** : 1,21 g/s, 1,22 ml/s au Digmesa, pompe
  à **42 à 45 %**, 1 124 tr/min, 6,74 ml/s refoulés, glissement de
  5,52 ml/s.
- **Tenue de la galette** : maximum de **9,14 bar·s/g à 26,80 s**, en
  première fenêtre ; **6,79 bar·s/g** en dernière fenêtre ; **perte de
  26 %** (11 et 8 % hier). À 8,99 bar, le débit passe de ≈ 0,98 à
  ≈ 1,32 g/s (pression / résistance de fenêtre), **+35 %** (+13 et +8 %
  hier).
- **Temps à ≥ 8 bar : 15,68 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 15,68 s, 1,17 g/s** en tasse, 1,20 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (39,45 s). **20,6 g en poids final**,
  **1,1 g de gouttes**.
- **Ratio 2,74** au script (20,6 / 7,5).
- **Après l'arrêt** : 8,89 bar à l'arrêt, minimum de 6,61 bar à 0,75 s,
  puis **remontée à 7,70 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **03/12 8 h 27, MPB015** | 3,2 s | 7,7 s | 11,6 s | **18,0 s** |
  | 02/12 14 h 00, MPB015 | 3,0 s | 6,6 s | 10,5 s | 16,4 s |
  | 02/12 13 h 39, MPB015 | 3,2 s | 6,5 s | 10,2 s | 15,9 s |
  | 01/12 9 h 38, MPB003, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,07 °C au départ, +2,38 °C pendant le remplissage,
+0,32 °C pendant la pré-infusion ; 92,88 °C au début de l'infusion, 90,20
à 93,88 °C pompe en marche (minimum au début du remplissage), 91,80 °C à
l'arrêt, minimum de la phase d'infusion. **Tasse : 93,24 °C, +3,24 °C sur
la consigne de 90 °C** (+3,04 °C hier à 14 h 00). Minimum total de
89,27 °C en fin de capture, 10 s après l'arrêt. Énergie, commande / SSR :
précharge 8,44 / 8,56 kJ, remplissage 6,90 / 6,84 kJ, pré-infusion 4,52 /
4,88 kJ, infusion 0,73 / 0,72 kJ (0 / 0 kJ hier à 14 h 00, 1,62 / 1,67 kJ
à 13 h 39).

**Lecture.**

- *Mouillage, mesuré.* Remplissage, pré-infusion et première goutte se
  répètent à la MPB015 sur trois infusions : 27,3 à 28,1 ml, 12,0 à
  12,4 ml, goutte à +2,1 à +2,2 s et 45,4 à 46,2 ml, marge de 18,1 ml les
  trois fois. L'écart d'aujourd'hui naît après la goutte.
- *Galette, mesuré.* La galette résiste plus au départ (9,14 bar·s/g en
  première fenêtre, contre 6,88 et 7,17 hier), puis s'ouvre de 26 %. Le
  débit part plus bas (5 g à 7,7 s au lieu de 6,5 à 6,6 s) et finit plus
  haut. La montée plus rapide (+3,31 s) et le pic à 9,41 bar, au niveau de
  l'ouverture de l'OPV (≈ 9,4 bar), suivent cette résistance de départ, et
  la pompe tient le plateau plus bas (42 à 45 %). Réglages et firmware de
  régulation inchangés : l'écart vient de la galette du jour (mouture,
  distribution, tassage), sans mesure pour dire lequel.
- *Comparaison avec la north star du 01/12 à 9 h 38, mesuré.* Le plateau
  d'aujourd'hui en est presque le double : 7,42 et 7,77 bar·s/g, 9,14 →
  6,79 et 9,47 → 6,86 en fenêtres, pertes de 26 et 28 %, 15,68 et
  16,68 s à ≥ 8 bar, tasse à +3,24 et +2,87 °C après 807 et 643 s sur le
  groupe. David y notait déjà une « légère acidité ». Deux différences :
  la pompe, et 18 g à 18,0 s au lieu de 19,6 s (cible débit à 1,30 g/s
  ce jour-là, jamais atteinte). La tenue ne sépare donc pas ces deux
  tasses.
- *Goût « channelisé », observé ; cause estimée.* Acidité et amertume
  ensemble, jet moins onctueux et galette plus dégradée vont avec la
  perte de 26 % mesurée : une part croissante de l'eau passe par un chemin
  plus facile, le café qu'il traverse s'extrait trop (amertume), le reste
  trop peu (acidité). Cause probable, non mesurée : une mouture agglomérée
  par la statique et mal répartie au panier. Sans TDS, rien ne chiffre
  l'extraction.
- *Dispersion de la résistance, mesuré.* 6,45, 6,78 et 7,42 bar·s/g sur
  trois infusions à la MPB015 : moyenne de 6,88, ±7 % autour ; pertes de
  11, 8 et 26 %. La faible perte d'hier n'était donc pas un effet de la
  pompe à elle seule.
- *Chauffe, mesuré.* +3,24 °C après **807 s** sur le groupe, dans la plage
  attendue (+2 à +3,5 °C) ; 0,73 kJ pendant l'infusion. Sur les trois
  infusions à la MPB015, la tasse ne suit pas la durée sur le groupe
  (+2,07 °C après 266 s, +3,04 °C après 130 s, +3,24 °C après 807 s).
- *Rétention du moulin, mesuré.* 7,85 g de grains, 7,4 g sortis sans le
  dose finisher (0,45 g retenus, 6 %), 7,8 g avec (0,05 g retenus) ; une
  part laissée ensuite au fond du dosing cup.
- *Pression après l'arrêt, mesuré.* Quinzième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 02/12 à 14 h 00 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis et retrait notés ; 7,5 g en panier | 27 ; 7,85 g de grains, **7,4 g sortis**, 7,8 g après le dose finisher ; 7,5 g en panier |
| Préparation | transvasement puis WDT ; blocs vus notés | inchangée ; **mouture agglomérée par la statique**, une part collée au dosing cup |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,74 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,57 °C ; retour en 42,2 s (min. 84,6 °C) ; **807,0 s** sur le groupe |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | −0,03 à +0,08 g : atteint |
| Remplissage | fin sur la pression vers 0,85 bar, 4,3 à 4,5 ml/s, 25 à 35 ml ; pression d'écoulement ≈ 0,4 bar notée | 0,88 bar, 4,40 ml/s, 28,1 ml ; 0,38 à 0,40 bar : atteint |
| Pré-infusion | 6 s à l'échéance, 11 à 14 ml, fin vers 1,6 à 2,0 bar ; poids ≤ 0,5 g | 6,07 s, 12,0 ml, 1,77 bar ; 0,08 g au plus : atteint |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 20 ml | +2,23 s, 18,1 ml : atteint |
| Montée | 8 bar vers +3,5 à +4,5 s ; pic sous 9,4 bar | **+3,31 s** : plus rapide ; **9,41 bar** : au seuil de l'OPV, non atteint |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 44 à 48 % ; glissement de 5,4 à 5,8 ml/s | 8,99 ± 0,07 bar ; pompe à **42 à 45 %** : un peu sous la plage ; 5,52 ml/s : atteint |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar | 7,42 bar·s/g à 8,99 bar : atteint |
| Tenue | maximum, instant, fin et perte notés (8 et 11 % à la MPB015, 12 à 37 % avant) ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 9,14 à 26,80 s (première fenêtre) → 6,79, **26 %** ; 15,68 / 15,68 s : atteint |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée | 1,17 g/s : atteint ; ≈ 0,98 → 1,32 g/s (+35 %) |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g | 8,89 bar ; minimum de 6,61 bar à 0,75 s ; remontée à 7,70 bar ; 1,1 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,6 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion | 18,0 s : atteint |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; énergie pendant l'infusion notée (0 et 1,6 kJ) ; durée sur le groupe notée | +3,24 °C ; 0,73 kJ ; 807 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard de 14 h 00 (très bon) ; aspect de la galette noté | **moins bonne : acidité et amertume ensemble**, jet moins onctueux ; galette plus dégradée |

**Décision** (David). **Rien ne change** : MPB015, 1.0.0, ViCafé,
Philos 27, 7,5 g, consigne 90 °C, remplissage à 40 % fini à 0,8 bar,
pré-infusion de 6 s à 25 % sans fin sur le poids, plafond de 60 %, sans
cible débit, plafond de 9 bar, anticipation de 0,5 g, cible 20 g.
**WDT soigné** contre l'agglomération ; pas de RDT pour l'instant.

*Attendus estimés.* Les plages hydrauliques sont celles des trois
infusions à la MPB015. Si le WDT soigné répartit mieux la mouture, la
résistance devrait tenir mieux : perte vers 8 à 15 %, comme hier, et
maximum plus tard dans le plateau ; une perte de 20 % ou plus avec un WDT
soigné dirait que la répartition au panier n'explique pas tout.

**Prochaine infusion** : réglages inchangés, WDT soigné.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.0.0, remplissage 40 % à 0,8 bar, pré-infusion 6 s à 25 %, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis (avant et après le dose finisher) notés ; 7,5 g en panier |
| Préparation | transvasement puis **WDT soigné** ; mouture restée au dosing cup et agglomérats notés ; humidité du salon si donnée |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion |
| Remplissage | fin sur la pression vers 0,85 à 0,9 bar, 4,3 à 4,5 ml/s, 25 à 35 ml ; pression d'écoulement ≈ 0,4 bar |
| Pré-infusion | 6 s à l'échéance, 11 à 14 ml, fin vers 1,6 à 2,0 bar ; poids ≤ 0,5 g |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 20 ml |
| Montée | 8 bar vers +3 à +4,5 s ; pic sous 9,4 bar (9,25 à 9,41 bar jusqu'ici) |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 42 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar (6,45 à 7,42 à la MPB015) |
| Tenue | maximum, instant, fin et perte notés ; **perte de 8 à 15 % si le WDT répartit mieux** (8, 11 et 26 % à la MPB015) ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; énergie pendant l'infusion et durée sur le groupe notées |
| Mesures | TDS si possible |
| Tasse | goût au regard du 02/12 à 14 h 00 (très bon) et d'aujourd'hui (channelisé) ; jet et aspect de la galette notés |

### 3 décembre, 13 h 38 — `261203-134705`

**Contexte.** Quatrième infusion à la MPB015, deuxième en écran et sensors
1.0.0. Réglages inchangés depuis 8 h 27 : remplissage à 40 % fini à
0,8 bar, pré-infusion de 6 s à 25 % sans fin sur le poids, plafond de
60 %, consigne 90 °C, sans cible débit, plafond de 9,0 bar, anticipation
de 0,5 g, cible 20 g. ViCafé, Philos 27, **7,5 g de mouture**,
transvasement puis **WDT soigné**. Infusion guidée. Pas de TDS. Boîtier de
l'écran à 32,0 °C et 35,7 % (36,2 °C et 27,0 % à 8 h 27).

**Observé par David.** **Légèrement amère.** **7,8 g sortis** avec le dose
finisher, ramenés à 7,5 g. **Électricité statique** : la mouture colle au
fond du dosing cup ; pour David, le RDT va vite devenir nécessaire.

**Routine** : guide ouvert à **88,53 °C** ; rinçage de 5,0 s, 30,1 ml,
29,6 g, pression maximale 0,45 bar (0,26 bar ce matin). **Retour à la
consigne en 119,2 s**, minimum de **80,5 °C** pendant l'attente (42,2 s et
84,6 °C ce matin). Porte-filtre en place **485,6 s** après la consigne ;
préparation de 261,9 s. Tasse de 125,5 g.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,00 s | — | 0,49 → 0,56 bar |
| Remplissage | 8,00 s | 6,51 s, sur la pression | 29,3 ml (4,51 ml/s) | 0,56 → 0,88 bar |
| Pré-infusion | 14,51 s | 6,08 s, à l'échéance | 11,6 ml (1,92 ml/s) | 0,88 → **2,06 bar** |
| Infusion | 20,59 s | 19,60 s | 28,1 ml | 2,06 → 9,00 bar (**9,49 max**) |

- **Départ** : entre −0,02 et +0,07 g de la capture jusqu'à l'infusion.
- **Fin réelle du remplissage** : premier paquet à 0,83 bar à 14,33 s,
  passage en pré-infusion à 14,51 s à 0,88 bar (comme ce matin).
- **Remplissage** : 29,3 ml (27,3 à 28,1 ml aux trois précédentes),
  pression d'écoulement de 0,35 à 0,40 bar pendant les 14 premiers ml,
  puis montée jusqu'au seuil.
- **Pré-infusion à l'échéance**, 11,6 ml, fin à **2,06 bar** (1,77 à
  1,80 bar aux précédentes). Durée à faible débit : **12,59 s, 41,0 ml**
  avant la rampe.
- **Première goutte (0,3 g) à 22,33 s, à 3,37 bar**, 45,0 ml, **+1,74 s**
  après le début de l'infusion. Marge de remplissage : **15,7 ml** (18,1 ml
  aux trois précédentes : le remplissage a pris 1,2 ml de plus, la goutte
  arrive au même volume amont).
- **Montée** : **8 bar à 23,85 s (+3,26 s)**, 1,4 g en tasse ; pic à
  **9,49 bar** à 25,16 s.
- **Régulation** : rampe 2,3 s, **pression 15,1 s**, aucune durée au
  débit.
- **Résistance de 7,78 bar·s/g** (même valeur ramenée à 7,5 g) de 25,92 à
  40,00 s, **à 9,00 ± 0,07 bar** : 1,16 g/s, 1,14 ml/s au Digmesa, pompe
  à **41 à 44 %**, 1 101 tr/min, 6,58 ml/s refoulés, glissement de
  5,44 ml/s.
- **Tenue de la galette** : **8,86 bar·s/g** en première fenêtre, maximum
  de **9,05 bar·s/g à 27,05 s**, au début du plateau, **7,24 bar·s/g** en
  dernière fenêtre ; **perte de 20 %** (26 % ce matin, 8 et 11 % hier). À
  9,00 bar, le débit passe de ≈ 0,99 à ≈ 1,24 g/s (pression / résistance
  de fenêtre), **+25 %**.
- **Temps à ≥ 8 bar : 16,34 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 16,34 s, 1,12 g/s** en tasse, 1,16 ml/s en amont.
- **19,7 g à l'arrêt de la pompe** (40,19 s). **20,8 g en poids final**,
  **1,1 g de gouttes**.
- **Ratio 2,77** au script (20,8 / 7,5).
- **Après l'arrêt** : 9,00 bar à l'arrêt, minimum de 6,38 bar à 0,64 s,
  puis **remontée à 7,33 bar** en fin de capture, pompe arrêtée.
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **03/12 13 h 38, MPB015** | 2,8 s | 7,2 s | 11,7 s | **18,2 s** |
  | 03/12 8 h 27, MPB015 | 3,2 s | 7,7 s | 11,6 s | 18,0 s |
  | 02/12 14 h 00, MPB015 | 3,0 s | 6,6 s | 10,5 s | 16,4 s |
  | 02/12 13 h 39, MPB015 | 3,2 s | 6,5 s | 10,2 s | 15,9 s |
  | 01/12 9 h 38, MPB003, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,12 °C au départ, +1,88 °C pendant le remplissage,
**−0,73 °C pendant la pré-infusion** (+0,32 et +0,54 °C aux précédentes) ;
**91,23 °C au début de l'infusion** (92,70 et 92,88 °C aux deux
précédentes), 90,09 à 93,14 °C pompe en marche (maximum à 26,54 s), 90,66 °C
à l'arrêt. **Tasse : 92,36 °C, +2,36 °C sur la consigne de 90 °C**
(+3,24 °C ce matin, +3,04 °C hier à 14 h 00). Minimum total de 88,45 °C en
fin de capture, 10 s après l'arrêt. Énergie, commande / SSR : précharge
8,49 / 8,49 kJ, remplissage 7,03 / 7,06 kJ, **pré-infusion 4,51 /
3,93 kJ**, infusion 0,74 / 0,86 kJ.

**Lecture.**

- *Mouillage, mesuré.* Quatrième répétition : goutte à 45,0 ml d'amont
  (45,4 à 46,2 ml avant), à +1,7 s. Le remplissage un peu plus long
  (29,3 ml, 4,51 ml/s) déplace la marge, pas la goutte.
- *Galette, mesuré.* Deuxième galette de la journée qui **résiste fort au
  départ** (8,86 en première fenêtre ; 9,14 ce matin, 6,88 et 7,17 hier)
  puis s'ouvre : perte de 20 %, entre ce matin (26 %) et hier (8 et 11 %).
  La résistance moyenne, **7,78 bar·s/g**, est la plus haute des quatre
  infusions à la MPB015 (6,45, 6,78, 7,42), et le débit depuis 8 bar le
  plus bas (1,12 g/s). La pré-infusion finie à 2,06 bar va dans le même
  sens : la galette freine déjà avant la rampe.
- *Attendu du WDT soigné, mesuré.* La perte tombe **sur le seuil** posé ce
  matin (8 à 15 % si le WDT répartit mieux, 20 % ou plus s'il n'explique
  pas tout) : elle baisse de 26 à 20 % sans revenir au niveau d'hier. Une
  seule infusion ne sépare pas la part du WDT de celle de la statique,
  présente aux deux infusions du jour et non signalée hier (estimé).
- *Pic à 9,49 bar, mesuré.* Au-dessus de l'ouverture de l'OPV
  (≈ 9,4 bar), après 9,41 bar ce matin. Les deux pics hauts suivent les
  deux galettes les plus résistantes au départ : la rampe arrive plus vite
  à 9 bar et dépasse davantage (estimé). Rien dans la capture ne dit si
  l'OPV a ouvert.
- *Amertume, observé ; cause estimée.* « Légèrement amère », sans
  l'acidité de ce matin. La tasse est plus froide (+2,36 °C contre +3,24
  et +3,04 °C) : la chauffe n'explique pas l'amertume. Restent le débit
  plus lent sur une galette plus résistante (18 g à 18,2 s, 16,4 s pour la
  tasse très bonne d'hier) et la part d'eau qui passe par les chemins
  ouverts en fin d'infusion (+25 % de débit). Sans TDS, rien ne chiffre
  l'extraction.
- *Chauffe, mesuré ; cause non séparée.* NTC en baisse pendant la
  pré-infusion pour la première fois à la MPB015 (−0,73 °C), et SSR sous
  la commande (3,93 contre 4,51 kJ) ; l'infusion démarre 1,5 °C plus bas
  qu'aux deux précédentes. Attente longue avant la consigne (119,2 s,
  minimum de 80,5 °C), puis 485,6 s sur le groupe. Sur quatre infusions à
  la MPB015, la tasse ne suit toujours pas la durée sur le groupe.
- *Statique, observé.* Deuxième infusion du jour avec de la mouture
  collée au dosing cup. Le levier que David cite, le RDT, réduit la
  statique au prix d'un risque d'encrassement du moulin qu'il redoutait ce
  matin ; non essayé.
- *Pression après l'arrêt, mesuré.* Seizième remontée de suite.

Bilan de cette infusion par rapport à l'attendu du 03/12 à 8 h 27 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis (avant et après le dose finisher) notés ; 7,5 g en panier | 27 ; **7,8 g après le dose finisher** ; grains et poids avant non notés ; 7,5 g en panier |
| Préparation | transvasement puis WDT soigné ; mouture restée au dosing cup et agglomérats notés ; humidité du salon si donnée | WDT soigné ; **mouture collée au fond du dosing cup** ; humidité non donnée |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,77 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,53 °C ; retour en **119,2 s** (min. 80,5 °C) ; 485,6 s sur le groupe |
| Départ | ±0,3 g au début de la capture et jusqu'à l'infusion | −0,02 à +0,07 g : atteint |
| Remplissage | fin sur la pression vers 0,85 à 0,9 bar, 4,3 à 4,5 ml/s, 25 à 35 ml ; pression d'écoulement ≈ 0,4 bar | 0,88 bar, **4,51 ml/s**, 29,3 ml ; 0,35 à 0,40 bar : atteint, débit au bord |
| Pré-infusion | 6 s à l'échéance, 11 à 14 ml, fin vers 1,6 à 2,0 bar ; poids ≤ 0,5 g | 6,08 s, 11,6 ml, **2,06 bar** ; 0,07 g au plus : pression juste au-dessus |
| Mouillage | première goutte (0,3 g) entre la fin de la pré-infusion et +3,5 s ; marge de 15 à 20 ml | +1,74 s, 15,7 ml : atteint |
| Montée | 8 bar vers +3 à +4,5 s ; pic sous 9,4 bar | +3,26 s : atteint ; **9,49 bar** : non atteint |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 42 à 48 % ; glissement de 5,4 à 5,8 ml/s | 9,00 ± 0,07 bar ; pompe à **41 à 44 %** ; 5,44 ml/s : atteint, pompe au bord bas |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar | 7,78 bar·s/g à 9,00 bar : atteint |
| Tenue | maximum, instant, fin et perte notés ; perte de 8 à 15 % si le WDT répartit mieux ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 9,05 à 27,05 s (début du plateau) → 7,24, **20 %** : sur le seuil, non atteint ; 16,34 / 16,34 s |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée | 1,12 g/s : atteint ; ≈ 0,99 → 1,24 g/s (+25 %) |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g | 9,00 bar ; minimum de 6,38 bar à 0,64 s ; remontée à 7,33 bar ; 1,1 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,7 g, 20,8 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 14 et 24 s après le début de l'infusion | 18,2 s : atteint |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; énergie pendant l'infusion et durée sur le groupe notées | +2,36 °C ; 0,74 / 0,86 kJ ; 485,6 s : atteint |
| Mesures | TDS si possible | pas de TDS |
| Tasse | goût au regard du 02/12 à 14 h 00 (très bon) et du 03/12 à 8 h 27 (channelisé) ; jet et aspect de la galette notés | **légèrement amère**, sans l'acidité du matin ; jet et galette non signalés |
