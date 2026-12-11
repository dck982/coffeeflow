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

Profil actif **« Dark Chocolate »** (`profiles/dark-chocolate.json` @ `f0a8d87`) depuis le 10/12 à 9 h 48, avec **précharge de 8 s**, sans puck screen le 10/12 à 9 h 48 et à 14 h 07, avec à partir de l'infusion suivante ; « Classic LM1 » (`profiles/classic-lm1.json` @ `f31e856`, ratio 1:2, soit 15 g) chargé le 9/12 mais jamais infusé (tasse trop courte) ; « Adaptive LM1 » (`profiles/adaptive-lm1.json` @ `519c881`) le 9/12 à 15 h 11, puis @ `42da617` (Fill fini sur 2 bar, Dripping pompe arrêtée) en réserve ; « Dark Chocolate » (`profiles/dark-chocolate.json` @ `f0a8d87`) du 8/12 à 14 h 17 au 9/12 à 8 h 41, à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 à 9 h 46 et à 14 h 17 ; précharge de 7 s le 9/12 à 15 h 11, 5 s le 9/12 à 8 h 41 ; « single espresso » avec déclin (`profiles/single-espresso.json` @ `f0e6956`) le 8/12 à 10 h 55 ; « single espresso » sans déclin avant. **ViCafé neuf** à partir de l'infusion qui suit le 25 novembre à 9 h 07 (Cozy Chocolate du 15 au 25 novembre,
ViCafé du 29 octobre au 11 novembre), panier LM1 41 mm, **porte-filtre
sans fond**. Dernière configuration sauvegardée : `configs/261210-092823.json`
(schéma 15, précharge de 8 s ; `configs/261209-154123.json`, précharge de 5 s, avant ; `configs/261209-095037.json`, précharge de 7 s, avant ; `configs/261202-104419.json`, schéma 14, `configs/261201-102721.json` et `configs/261129-133741.json` avant) ; les changements suivants sont lus dans les captures. Le profil
« turbo shot » et ses essais sont dans [turboshot.md](turboshot.md).
L'historique des réglages avant le 4 novembre est dans
`git show 7c17133:docs/journal-infusions.md`.

| Réglage | Valeur | Depuis |
| --- | --- | --- |
| Firmware | **écran et sensors 1.2.2** (nom du profil dans l'infusion guidée) le 11/12 à 10 h 20 ; écran et sensors 1.2.1 (boucle de débit du Digmesa de 1.1.1, plus le mode vapeur) à partir de l'infusion qui suit le 6/12 à 13 h 16 ; écran et sensors 1.1.0 (moteur de phases, profil `profiles/single-espresso.json`) le 6/12 à 13 h 16 ; écran et sensors 1.0.0 le 2/12 après 14 h 00 (machine terminée ; l'écran accepte une majeure 1) ; écran et sensors 0.5.21 le 2/12 (consigne de la MPB015) ; écran et sensors 0.5.20 le 30/11 à 7 h 58 (poids de la cellule moyenné sur ses quatre dernières conversions) ; écran et sensors 0.5.19 le 28/11 à 8 h 02 (pile de l'écran, `DESK_WITHOUT_SENSORS`) ; écran 0.5.18 et sensors 0.5.17 depuis le 27/11 à 10 h 22, sensors laissé en 0.5.17 (0.5.18 corrige surtout la pile de l'écran) (départ du guide sur une balance stable à zéro, goutte de pré-infusion comptée depuis la pré-infusion) ; à 15 h 01 le 26/11, écran 0.5.16 et sensors 0.5.17, l'écran 0.5.17 flashé étant revenu à 0.5.16 | 26 novembre, 14 h 03 pour 0.5.16 (écran 0.5.15 et sensors 0.5.14 le 25 novembre à 14 h 12, écran 0.5.14 le 25 novembre à 9 h 07, 0.5.8 le 17 novembre à 14 h 30 ; écran 0.5.4 et sensors 0.5.3 le 14 novembre, écran 0.4.28 au 11 novembre) |
| Pompe | **à engrenage MPB015** (0,36 ml/tour, 100 % = 2 500 tr/min), fuite interne ≈ 5,5 ml/s à 9 bar, plateau de 9 bar vers 46 à 47 % pour ≈ 1,5 ml/s ; aspiration plafonnée vers 7,4 ml/s, d'où 50 % au plus à basse pression. MPB003 du 14/11 au 1/12 (fuite ≈ 3,2 ml/s à 9 bar, plateau vers 66 à 71 %). Digmesa à 2 490 imp/L. Voir [pompe-engrenage.md](pompe-engrenage.md) | 2 décembre (MPB003 depuis le 14 novembre, vibratoire OLAB avant) |
| Balance | **cellule du bac** (NAU7802, 1 kg), voir [tray-with-scale.md](tray-with-scale.md) ; Acaia Lunar avant | 26 novembre, 14 h 03 |
| Dose | **7,5 g**, mouture **pesée de nouveau** à partir de l'infusion qui suit le 10/12 à 14 h 07, pour deux ou trois infusions ; non pesée depuis le soufflet du moulin (poids moulu ≈ poids des grains ; date d'arrêt non notée), donc au moins le 10/12 à 14 h 07 ; pesée à chaque infusion avant | 30 octobre ; pesée depuis le 2 novembre |
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 27** à partir de l'infusion qui suit le 30/11 à 7 h 58 (28 depuis le 27/11 à 14 h 41, moulin nettoyé avant le 30/11 à 7 h 58 et avant le 6/12 à 9 h 28 ; 27 le 26/11 à 15 h 01 et le 27/11 à 10 h 22, 26 le 26/11 à 14 h 03, 32 par erreur à 14 h 12, 28 le 25/11 à 9 h 07, 30 et 32 avant) ; ViCafé depuis le 25/11 à 14 h 12, Cozy Chocolate avant. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | **8 s à 90 %** depuis le 10/12 à 9 h 48 (5 s réglées après le 9/12 à 15 h 11, jamais infusées) ; 7 s le 9/12 à 15 h 11 ; 5 s le 9/12 à 8 h 41 ; 8 s à 90 % avant | 4 octobre (8 s) |
| Consigne | **90 °C** à partir de l'infusion qui suit le 30/11 à 14 h 04 | 30 novembre (92 °C du 17 novembre ; 90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | **Dark Chocolate : 4 ml/s au Digmesa limités à 3 bar, fin à 1 g en tasse (10 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 4,5 ml/s, fin à 0,8 bar (10 s au plus), le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 40 % (MPB015), fin à 0,8 bar (10 s au plus) | 2 décembre (100 % avec la MPB003 depuis le 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | **Dark Chocolate : aucune, montée à la pression, 8,8 bar sans rampe, limitée à 5 ml/s, finie à 8 g en tasse (30 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 2,8 ml/s limités à 2,75 bar, 6 s, puis montée de 2,8 à 9 ml/s en 2,5 s limitée à 9 bar, finie à 8 bar, le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 25 % (MPB015, 50 % avec la MPB003 jusqu'au 1/12), **6 s**, fin au temps, sans fin sur le poids | 6 s à partir de l'infusion qui suit le 4/12 à 14 h 15 (désactivée, mode « aucun », à 14 h 15 ; 8 s du 3/12 à 13 h 38 au 4/12 à 9 h 43 ; 6 s depuis l'infusion qui suit le 29/11 à 13 h 19 ; fin à 4 s ou au premier poids en tasse depuis le 5 octobre, 7 h 59) |
| Infusion | **Dark Chocolate : de 8,8 à 5,5 bar en 6 s, linéaire, limitée à 3 ml/s, arrêt à 20 g (30 s au plus), anticipation 0,5 g**, depuis le 10/12 à 9 h 48, et de l'infusion qui suit le 8/12 à 10 h 55 au 9/12 à 8 h 41, comme le 7/12 ; Classic LM1 (1,2 → 1,1 g/s en tasse, ratio 1:2, 15 g) chargé le 9/12, jamais infusé ; Adaptive LM1 (Extraction au débit d'entrée, 20 g) le 9/12 à 15 h 11 ; single espresso avec déclin : plateau à 9 bar limité à 9 ml/s jusqu'à 8 g, puis déclin linéaire de 9 à 5,5 bar en 6 s, limité à 9 ml/s, arrêt à 20 g (30 s au plus par phase), le 8/12 à 10 h 55 ; single espresso : 9 bar limités à 9 ml/s, arrêt à 20 g (60 s au plus), anticipation 0,5 g, plafond de pompe global 60 %, le 6/12 à 13 h 16 ; avant, pompe jusqu'à 60 % (MPB015, 100 % avec la MPB003 jusqu'au 1/12), cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **0,5 g** avant la cible à partir de l'infusion qui suit le 29/11 à 13 h 19 (1,0 g depuis le 4 novembre après 9 h 44, 1,5 g du 31 octobre) ; **sans cible débit** à partir de l'infusion qui suit le 01/12 à 9 h 38 (1,30 g/s depuis l'infusion qui suit le 27/11 à 14 h 41 ; aucune du 24/11 à 14 h 18 au 27/11 à 14 h 41) | cible depuis le 1er novembre, 13 h 31 |
| Purge | pompe à **50 %** (MPB015), 10 s au plus (lu dans `configs/261202-104419.json`) | 2 décembre (100 % avec la MPB003) ; 15 s depuis la configuration du 25/11 ; 100 % et 30 s dans celle du 20/11 ; 80 % et 10 s au plus du 24 octobre, 10 h 22 |
| Puck screen | **posé** à partir de l'infusion qui suit le 11/12 à 10 h 20, pour juger son effet face aux deux « excellent » sans lui ; **aucun** le 10/12 à 9 h 48, à 14 h 07 et le 11/12 à 10 h 20 (prévu, non posé) ; posé le 9/12 à 15 h 11 ; **aucun** du 6/12 à 13 h 16 (oublié, puis laissé de côté) ; avant, **58 mm** posé sur la galette, **trous espacés face à la douche, mesh face au café** depuis le 5/12 à 10 h 24 (l'inverse le 4/12 à 14 h 15) | 4 décembre, 14 h 15 |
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
| **21/11 10 h 28**, écran 0.5.11, **cible débit 1,25 g/s** en cascade, consigne de 8,2 à 3,3 bar, 3,67 bar·s/g (pression imposée, non comparable), un peu acide, bon | 7,00 s, 39,8 ml, 0,87 bar, 5,68 ml/s | 4,08 s, 8,4 ml, échéance | 55,8 ml | 4,0 s | 12,3 s, 1,39 g/s, 1,25 ml/s | 20,7 g | 94,51 °C |
| **22/11 9 h 26**, **pression seule**, tassage pas idéal, channelling, 4,58 bar·s/g, légère amertume | 6,68 s, 37,3 ml, 0,91 bar, 5,59 ml/s | 4,02 s, 7,6 ml, échéance | 49,0 ml | 5,7 s | 6,7 s, 2,07 g/s, 2,04 ml/s | 21,9 g | 91,86 °C |
| 22/11 13 h 33, tassage soigné, 3,99 bar·s/g, trop rapide, extraction 20,9 % | 6,62 s, 37,3 ml, 0,93 bar, 5,65 ml/s | 4,13 s, 7,2 ml, échéance | 45,4 ml | 6,4 s | 4,5 s, 2,29 g/s, 2,50 ml/s | 21,5 g | 93,57 °C |
| **22/11 13 h 47**, **chiffre 30**, 5,98 bar·s/g, extraction 22,4 %, un peu acide | 6,32 s, 35,3 ml, 0,94 bar, 5,59 ml/s | 4,13 s, 7,6 ml, échéance | 47,0 ml | 4,2 s | 11,6 s, 1,47 g/s, 1,52 ml/s | 21,0 g | 92,76 °C |
| 23/11 9 h 08, chiffre 30, 7,2 g, 4,09 bar·s/g, channelling, un peu amer | 5,21 s, 28,1 ml, 0,88 bar, 5,40 ml/s | 4,12 s, 8,0 ml, échéance | 37,8 ml | 5,9 s | 5,4 s, 2,22 g/s, 2,31 ml/s | 21,7 g | 93,27 °C |
| 23/11 12 h 59, chiffre 30, 7,6 g, 5,45 bar·s/g, channelling, clairement amer, extraction 21,4 % | 6,09 s, 34,1 ml, 0,92 bar, 5,60 ml/s | 3,73 s, 7,2 ml, goutte | 43,8 ml | 4,8 s | 9,2 s, 1,65 g/s, 1,70 ml/s | 21,3 g | 92,13 °C |
| **24/11 14 h 18**, écran 0.5.13, **cible débit 1,40 g/s**, consigne de 7,1 à 4,4 bar, extraction 21,1 %, un peu amer | 8,83 s, 49,0 ml, 0,95 bar, 5,55 ml/s | 3,95 s, 7,2 ml, goutte | 58,2 ml | jamais (7,09 bar max) | — (18 g à 14,5 s) | 20,7 g | 93,90 °C |
| **25/11 9 h 07**, écran 0.5.14, pression seule, **chiffre 28**, 3,63 bar·s/g, gros channelling, fade | 7,11 s, 38,6 ml, 0,90 bar, 5,42 ml/s | 3,16 s, 6,4 ml, goutte | 46,2 ml | 7,4 s | 3,5 s, 2,35 g/s, 2,42 ml/s | 21,6 g | 91,69 °C |
| **25/11 14 h 12**, **ViCafé**, **chiffre 32 par erreur**, 7,2 g, ≈ 1 bar·s/g, galette en soupe, amer | 8,17 s, 45,0 ml, 0,85 bar, 5,50 ml/s | 4,04 s, 7,6 ml, échéance | 54,6 ml | jamais (3,97 bar max) | — (18 g à 8,4 s) | 23,0 g | 95,48 °C |
| **26/11 14 h 03**, écran 0.5.16, **cellule du bac**, **chiffre 26**, 10,36 bar·s/g, plus acide | 8,30 s, 45,8 ml, 0,89 bar, 5,51 ml/s | **sautée** (bruit de la cellule) | 49,4 ml | 5,4 s | 22,4 s, 0,93 g/s, 0,79 ml/s | 20,9 g à l'arrêt (final faussé) | 92,37 °C |
| **26/11 15 h 01**, **chiffre 27**, 7,3 g, 7,46 bar·s/g, bon | 9,31 s, 52,2 ml, 0,93 bar, 5,61 ml/s | 3,92 s, 6,8 ml, échéance | 68,7 ml | 3,8 s | 15,8 s, 1,17 g/s, 1,24 ml/s | 20,6 g | 94,27 °C |
| 27/11 10 h 22, écran 0.5.18, chiffre 27, 9,72 bar·s/g, acide, extraction 21,4 % | 7,92 s, 44,6 ml, 0,89 bar, 5,63 ml/s | 4,11 s, 7,6 ml, échéance | 63,1 ml | 3,7 s | 21,5 s, 0,89 g/s, 0,91 ml/s | 20,7 g | 95,15 °C |
| **27/11 14 h 41**, **chiffre 28**, 4,98 bar·s/g, très bon | 9,01 s, 50,6 ml, 0,87 bar, 5,62 ml/s | 4,03 s, 7,2 ml, échéance | 63,1 ml | 3,9 s | 10,2 s, 1,69 g/s, 1,72 ml/s | 20,7 g | 96,11 °C |
| **28/11 8 h 02**, écran 0.5.19, **cible débit 1,30 g/s**, coupelle tapotée, 7,26 bar·s/g, bon | 6,68 s, 36,5 ml, 0,94 bar, 5,47 ml/s | 4,10 s, 7,6 ml, échéance | 51,8 ml | 3,9 s | 16,0 s, 1,13 g/s, 1,18 ml/s | 20,0 g | 93,66 °C |
| 28/11 14 h 51, coupelle tapotée, retrait à la cuillère, 5,59 bar·s/g, bon | 7,50 s, 42,2 ml, 0,90 bar, 5,62 ml/s | 3,95 s, 6,8 ml, échéance | 58,6 ml | 4,4 s | 13,4 s, 1,31 g/s, 1,32 ml/s | 19,8 g | 93,32 °C |
| **29/11 10 h 22**, **coupelle renversée**, 5,49 bar·s/g, légèrement acide | 6,14 s, 33,3 ml, 0,93 bar, 5,43 ml/s | 4,13 s, 7,6 ml, échéance | 49,4 ml | 4,3 s | 13,1 s, 1,33 g/s, 1,32 ml/s | 19,9 g | 92,43 °C |
| 29/11 13 h 19, coupelle renversée, 4,62 bar·s/g, un peu d'amertume | 7,41 s, 41,0 ml, 0,88 bar, 5,53 ml/s | 2,48 s, 5,6 ml, goutte (bruit de la cellule) | 59,0 ml | 5,6 s | 12,2 s, 1,38 g/s, 1,38 ml/s | 20,0 g | 94,68 °C |
| **30/11 7 h 58**, écran 0.5.20, **pré-infusion de 6 s**, anticipation 0,5 g, moulin nettoyé, 3,31 bar·s/g, un peu amer | 8,09 s, 45,0 ml, 0,86 bar, 5,56 ml/s | 6,02 s, 11,2 ml, échéance | 63,1 ml | 5,3 s | 9,2 s, 1,77 g/s, 1,71 ml/s | 21,0 g | 94,38 °C |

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
| Remplissage de Dark Chocolate fini au débit | après Adaptive LM1 | Le remplissage de Dark Chocolate (4 ml/s limités à 3 bar) finit à 10 s : la limite de 3 bar n'est jamais atteinte (2,0 à 3,1 bar en fin, débit constant à 3,8–4,0 ml/s), et la galette n'est serrée que par la montée, pendant laquelle tombe la goutte. Une fin au temps laisse la galette plus ou moins serrée selon sa résistance (2,05 bar le 9/12 à 8 h 41, la plus basse et la plus amère). Piste : tenir 3 bar après le remplissage et finir sur la saturation de la galette (débit Digmesa ≤ 1,5 à 2 ml/s, 15 s au plus), comme la phase Compressing d'Adaptive, sans remplissage plus rapide. Raison (David) : remplir doucement, puis serrer la galette avant la montée, pour qu'elle tienne au lieu d'être brassée par une eau qui la noie. Adaptive LM1 mesure d'abord le temps pour atteindre 3 bar et la durée de la compression |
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
pour celles du 18 novembre à 14 h 42 au 20 novembre à 14 h 27, `git show 6d27cf2:docs/journal-infusions.md`
pour celles du 21 au 25 novembre à 14 h 12, `git show a11d6d7:docs/journal-infusions.md`
pour celles du 26 au 30 novembre à 7 h 58. Les chiffres de chaque infusion restent dans la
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

### Du 21 au 25 novembre — débit ou pression seule, galettes qui cèdent, arrivée du ViCafé

Philos, single espresso, porte-filtre sans fond, 7,2 à 7,6 g sortis du
moulin, cible 20 g, anticipation de 1,0 g, consigne 92 °C, MPB003 avec
remplissage à 100 %. Cozy Chocolate, puis ViCafé le 25 à 14 h 12. Écran
et sensors 0.5.11, puis 0.5.13 le 24, 0.5.14 et écran 0.5.15 le 25.

- Le 21, **cible débit 1,25 g/s** en cascade (0.5.11) : le débit est tenu
  (1,39 g/s), mais la consigne descend de 8,2 à 3,3 bar. La résistance au
  plateau (3,67 bar·s/g) suit alors la pression imposée et ne se compare
  pas à celles prises en pression seule. Un peu acide, bon.
- Le 22, **pression seule** pour départager la régulation et la galette :
  4,58 bar·s/g avec channelling (tassage pas idéal), puis **3,99 bar·s/g**
  avec un tassage soigné et sans channelling, 18 g à 10,5 s, extraction
  20,9 % : la faible résistance du 21 ne venait pas de la régulation. Au
  chiffre 32, quatre infusions donnent 6,20, 4,05, 4,58 et 3,99 bar·s/g.
  **Retour au chiffre 30** à 13 h 47 : 5,98 bar·s/g, 1,47 g/s, extraction
  22,4 %, un peu acide.
- Le 23, au 30 : 4,09 bar·s/g et channelling à 9 h 08 (7,2 g sortis pour
  7,45 g de grains), 5,45 bar·s/g, channelling et **café clairement amer**
  à 21,4 % à 12 h 59. David voit le channelling plus fréquent depuis le
  Philos et la consigne en débit. Décision : **cible débit 1,40 g/s**,
  celle de la north star.
- Le 24, écran et sensors 0.5.13, cible 1,40 g/s : débit tenu en baissant
  la pression de 7,1 à 4,4 bar ; la galette ne voit jamais le plateau.
  Extraction 21,1 % et tasse à +1,90 °C, les valeurs de la north star,
  mais un peu d'amertume. Hypothèse de David : à débit imposé, une galette
  qui faiblit fait baisser la consigne, qui la décompacte ; à pression
  imposée, cette boucle n'existe pas. D'où **0.5.14** : régulation au
  débit seulement après la goutte **et** 90 % du plafond, consigne jamais
  sous 2/3 du plafond. Zone de débit visée estimée à **1,1 à 1,2 g/s**
  (recette ViCafé ramenée au LM1 ; meilleurs cafés de la Profitec GO entre
  1,1 et 1,4 g/s).
- Le 25 à 9 h 07, pression seule, **chiffre 28** : galette qui cède dès le
  mouillage (goutte à +0,61 s, 3,63 bar·s/g, 2,35 g/s), gros channelling,
  fade et un peu amer. Le même défaut au 32, au 30 et au 28 écarte le
  cran ; restent l'âge des grains (Cozy Chocolate torréfié depuis 35 jours,
  goutte de plus en plus précoce depuis le 20/11), le transfert à
  l'envers et le rodage des meules (léger frottement aux premiers réglages
  au 32 et au 30, plus au 28).
- Le 25 à 14 h 12, **ViCafé neuf** (torréfié vers le 10/11), mais au
  **chiffre 32**, la bague tournée dans le mauvais sens, et 7,2 g sortis
  après le nettoyage du moulin : ≈ 1 bar·s/g, 3,8 g/s, pression jamais
  au-dessus de 4 bar, galette en soupe, amer. Le cran suffit à
  l'expliquer (≈ ×1,4 de résistance par chiffre, estimé) ; le test des
  grains reste à faire. Décision de David : **chiffre 26**, partir trop
  fin pour ouvrir ensuite.

### Du 26 au 30 novembre — cellule du bac, chiffres 26 à 28, cible débit 1,30 g/s

ViCafé, Philos, single espresso, porte-filtre sans fond, 7,3 à 7,6 g,
cible 20 g, consigne 92 °C, MPB003 avec remplissage à 100 %, pré-infusion
à 50 % de 4 s ou au premier poids. Pression seule à 9,0 bar jusqu'au
27 à 14 h 41, cible débit 1,30 g/s ensuite (plafond 9,0 bar, plancher
6 bar). Anticipation de 1,0 g, puis 0,5 g le 30. Écran et sensors 0.5.16
le 26 (sensors 0.5.17 à 15 h 01), écran 0.5.18 le 27, 0.5.19 le 28,
0.5.20 le 30.

- Le 26, **première infusion pesée par la cellule du bac** (NAU7802),
  l'Acaia n'est plus cherchée. Au **chiffre 26**, voulu trop fin :
  10,36 bar·s/g, plus acide, sans amertume ni channelling. Le seuil de
  goutte de +0,1 g est au niveau du bruit de la cellule pendant le
  remplissage : la pré-infusion est sautée. Une lecture parasite après
  l'arrêt (contact entre grilles probable) fausse le poids final. Au
  **chiffre 27** à 15 h 01, avec une nouvelle grille de tasse :
  7,46 bar·s/g, moins acide, bon ; tasse pesée à la cuisine à 20,3 g
  (+0,25 g sur la cellule).
- Le 27 à 10 h 22, au même chiffre 27 : **9,72 bar·s/g** (+30 % sur la
  veille), tasse acide, **extraction 21,4 %**. Pesée de cuisine à
  +0,08 g : **David considère la cellule validée**. Au **chiffre 28** à
  14 h 41 : **4,98 bar·s/g** (÷1,95 pour un chiffre), 18 g à 13,7 s,
  **très bon**. Sur ces trois points, une galette plus résistante donne
  une tasse plus acide. Après chaque arrêt, la pression remonte au-dessus
  de 6 bar dans le circuit fermé : vu à toutes les infusions de la
  période, rien de prioritaire.
- Le 28, **cible débit 1,30 g/s** (régulation après la goutte et
  8,1 bar), avec la **coupelle inclinée et tapotée** au lieu du transfert
  à l'envers : 7,26 bar·s/g à 8 h 02, 5,59 bar·s/g à 14 h 51 avec retrait
  de 0,3 g à la cuillère. Bon, peu d'acidité, assez équilibré. La galette
  cède d'environ 25 % pendant l'infusion et la consigne descend de 8,9 à
  6,3 bar pour tenir le débit. Les gouttes suivent la pression à
  l'arrêt : ≈ 1,4 g à 8,8 bar, 0,6 à 0,8 g sous 6,5 bar.
- Le 29, **coupelle renversée** (transfert à l'envers) puis WDT, retrait
  à la cuillère : 5,49 bar·s/g, légèrement acide, puis 4,62 bar·s/g à
  13 h 19, un peu plus d'amertume, galette qui cède de 35 % jusqu'au
  plancher de 6 bar. Le Philos varie de 30 à 43 % à préparation égale :
  les deux méthodes de transfert ne se départagent pas (−17 %). À 13 h 19,
  la pré-infusion s'arrête à 2,48 s sur le bruit de la cellule ; David la
  juge trop courte. Décision : **pré-infusion de 6 s, sans fin sur le
  poids**.
- Le 30 à 7 h 58, écran 0.5.20 (poids moyenné sur quatre conversions),
  pré-infusion de 6 s, **anticipation de 0,5 g**, premier café après
  backflush et nettoyage du moulin : **3,31 bar·s/g**, consigne au
  plancher en 3,8 s et débit jusqu'à 1,9 g/s, un peu amer, sans acidité.
  Sous ≈ 4,5 bar·s/g, le plancher de 6 bar ne tient pas 1,30 g/s.
  Décision : **chiffre 27**.
- Chauffe : la tasse va de +0,37 à +4,11 °C sur 92 °C. Sur trois
  infusions des 29 et 30, la tasse est d'autant plus chaude que le
  porte-filtre attend longtemps sur le groupe après la consigne (+0,43 °C
  après 483 s, +2,68 et +2,38 °C après 1 033 et 1 049 s) : piste, non
  établie.

## Entrées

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

**Décision** (David). **Pré-infusion portée à 8 s** (6 s avant), toujours
à 25 % et sans fin sur le poids ; remplissage laissé à 40 % fini à
0,8 bar. Rien d'autre ne change : MPB015, 1.0.0, ViCafé, Philos 27,
7,5 g, WDT soigné, consigne 90 °C, plafond de 60 %, sans cible débit,
plafond de 9 bar, anticipation de 0,5 g, cible 20 g.

*Attendus estimés.* Sur les trois dernières infusions, la fin de la
pré-infusion prend ≈ 1,6 à 1,9 ml/s et 0,2 à 0,25 bar/s, en
accélération. Deux secondes de plus ajoutent ≈ 3 à 4 ml et 0,4 à 0,7 bar :
pré-infusion de 14 à 17 ml, finie vers 2,2 à 2,8 bar, à 43 à 45 ml
d'amont. La goutte est venue à 45,0 à 46,2 ml : elle devrait tomber à la
fin de la pré-infusion ou dans la première seconde de l'infusion, peut-être
avant (la fin sur le poids est désactivée, la pré-infusion va quand même à
8 s). La phase à faible débit passe à ≈ 14,5 s et 43 à 45 ml, plus près des
45 à 50 ml pour lesquels la précharge a été réglée. La galette mouillée
plus longtemps sous faible pression devrait moins résister au départ ; un
maximum de résistance plus tard dans le plateau et une perte plus faible
le diraient, mais le WDT et la statique jouent aussi et rien ne les sépare
sur une infusion (estimé).

**Prochaine infusion** : pré-infusion de 8 s, le reste inchangé.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.0.0, remplissage 40 % à 0,8 bar, **pré-infusion 8 s à 25 %**, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis (avant et après le dose finisher) notés ; 7,5 g en panier |
| Préparation | transvasement puis WDT soigné ; mouture restée au dosing cup et agglomérats notés ; humidité du salon si donnée |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin sur la pression vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml ; pression d'écoulement ≈ 0,4 bar |
| Pré-infusion | **8 s à l'échéance, 14 à 17 ml, fin vers 2,2 à 2,8 bar** ; poids en fin de pré-infusion noté |
| Mouillage | première goutte (0,3 g) entre −1 s et +1,5 s autour du début de l'infusion, vers 45 ml d'amont ; marge de 12 à 18 ml |
| Montée | 8 bar vers +2,5 à +4 s ; pic sous 9,4 bar (9,35 à 9,49 bar à la MPB015) |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar (6,45 à 7,78 à la MPB015) |
| Tenue | maximum, instant, fin et perte notés (8, 11, 26 et 20 % à la MPB015) ; première fenêtre au regard des 8,86 et 9,14 bar·s/g du 3/12 ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 13 et 22 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; NTC au début de l'infusion, énergie pendant l'infusion et durée sur le groupe notées |
| Mesures | TDS si possible |
| Tasse | amertume au regard d'aujourd'hui (légèrement amère, 8 h 27 channelisé) et du 02/12 à 14 h 00 (très bon) ; jet et aspect de la galette notés |

### 4 décembre, 9 h 43 — `261204-094536`

**Contexte.** Cinquième infusion à la MPB015, troisième en écran et sensors
1.0.0. **Un seul réglage change** depuis 13 h 38 : **pré-infusion de 8 s**
(6 s avant), à 25 % et sans fin sur le poids. Remplissage à 40 % fini à
0,8 bar, plafond de 60 %, consigne 90 °C, sans cible débit, plafond de
9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27, WDT soigné.
Pas de TDS.

**Observé par David.** **Plus amère** (légèrement amère le 3/12 à
13 h 38). **Galette plus rapide.** **Dose incertaine** : la balance affiche
0,1 g, et la tare a été prise 0,1 g plus haut que le poids du porte-filtre.
En retirant de la mouture à la cuillère, David est descendu à 7,4 g, puis a
remis un peu pour afficher 7,5 g. Il pense être sur le bas de la fourchette
de 7,5 g. Le script est lancé avec `--dose-g 7,5`.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,37 → 0,47 bar |
| Remplissage | 8,01 s | 6,76 s | 30,1 ml (4,46 ml/s) | 0,47 → 0,88 bar |
| Pré-infusion | 14,77 s | 8,07 s, à l'échéance | 14,5 ml (1,79 ml/s) | 0,88 → **2,49 bar** |
| Infusion | 22,84 s | 11,68 s | 24,9 ml | 2,49 → 8,92 bar (**9,12 max**) |

- **Pré-infusion** : 14,5 ml, fin à 2,49 bar (2,06 bar à 6 s), **0,8 g en
  tasse** à la fin.
- **Première goutte (0,3 g) à 21,52 s, à 2,24 bar**, 43,4 ml d'amont,
  **−1,32 s** avant le début de l'infusion (+1,74 s à 6 s) : elle tombe
  pendant la pré-infusion, au volume des précédentes (43,4 ml pour 45,0 à
  46,2 ml).
- **Montée** : **8 bar à 26,31 s (+3,47 s)**, 4,8 g en tasse ; pic à
  **9,12 bar** à 29,29 s.
- **Régulation** : rampe 2,3 s, pression 7,9 s, aucune durée au débit.
- **Résistance de 4,95 bar·s/g** (même valeur ramenée à 7,5 g) de 28,34 à
  34,33 s, **à 9,02 ± 0,05 bar** : 1,82 g/s, 1,81 ml/s au Digmesa, pompe à
  **47 à 48 %**, 1 217 tr/min, 7,23 ml/s refoulés, glissement de 5,42 ml/s.
  C'est la valeur la plus basse à la MPB015 (6,45, 6,78, 7,42, 7,78).
- **Tenue de la galette** : **5,11 bar·s/g** en première fenêtre, maximum
  de **5,16 à 30,00 s**, **4,70** en dernière fenêtre ; **perte de 9 %**
  (20, 26, 8 et 11 % avant). Première fenêtre : 8,86 et 9,14 bar·s/g à 6 s.
- **Temps à ≥ 8 bar : 8,21 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 8,21 s, 1,82 g/s** en tasse, 1,86 ml/s en amont.
- **19,7 g à l'arrêt de la pompe** (34,52 s). **21,1 g en poids final**,
  **1,3 g de gouttes**.
- **Ratio 2,81** au script (21,1 / 7,5).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **04/12 9 h 43, MPB015, pré-infusion 8 s** | 0,1 s | 3,6 s | 6,3 s | **10,9 s** |
  | 03/12 13 h 38, MPB015, 6 s | 2,8 s | 7,2 s | 11,7 s | 18,2 s |
  | 03/12 8 h 27, MPB015, 6 s | 3,2 s | 7,7 s | 11,6 s | 18,0 s |
  | 02/12 14 h 00, MPB015, 6 s | 3,0 s | 6,6 s | 10,5 s | 16,4 s |
  | 02/12 13 h 39, MPB015, 6 s | 3,2 s | 6,5 s | 10,2 s | 15,9 s |
  | 01/12 9 h 38, MPB003, cible débit au plafond (north star) | 3,9 s | 8,4 s | 12,9 s | 19,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,07 °C au départ, +1,86 °C pendant le remplissage,
**+0,60 °C pendant la pré-infusion** (−0,73 °C à 6 s) ; **92,64 °C au début
de l'infusion** (91,23 °C à 13 h 38), 90,19 à 94,24 °C pompe en marche,
92,57 °C à l'arrêt. **Tasse : 93,37 °C, +3,37 °C sur la consigne de 90 °C**
(+2,36 °C à 13 h 38). Énergie, commande / SSR : précharge 8,50 / 8,43 kJ,
remplissage 7,30 / 7,29 kJ, **pré-infusion 5,49 / 5,42 kJ** (4,51 / 3,93
kJ à 6 s), infusion 0 / 0 kJ. Le rinçage, le retour à la consigne et la
durée sur le groupe ne sont pas relevés ici : le script ne donne que la
pression maximale au rinçage (0,27 bar) et la NTC à l'ouverture du guide
(89,73 °C).

**Lecture.**

- *Mouillage, mesuré.* La goutte arrive pendant la pré-infusion, à 43,4 ml
  d'amont, comme les quatre précédentes (45,0 à 46,2 ml) : le volume ne
  bouge pas, la pré-infusion plus longue la fait passer avant la rampe. La
  marge de remplissage est de 13,3 ml (43,4 − 30,1).
- *Galette plus ouverte, mesuré.* 4,95 bar·s/g contre 6,45 à 7,78 aux
  quatre infusions à 6 s, avec un débit depuis 8 bar de 1,82 g/s (1,12 à
  1,6) et 18 g en 10,9 s (16 à 18 s). La galette n'est plus résistante au
  départ (5,11 bar·s/g en première fenêtre, 8,86 et 9,14 avant) et ne perd
  que 9 %. Elle est plus ouverte dès le début, elle ne s'ouvre pas plus
  pendant l'infusion.
- *Pourquoi, deux candidats que rien ne sépare.*
  - **Pré-infusion plus longue** (2 s de plus, mesuré) : l'hypothèse de
    David est que la phase à basse pression (remplissage + pré-infusion :
    14,8 s et 44,6 ml avant la rampe, 12,6 s et 41,0 ml à 6 s) détruit la
    galette. Le sens est le bon : plus la phase est longue, plus la
    résistance au plateau tombe (7,78 → 4,95), mais une seule infusion à
    8 s ne la prouve pas.
  - **Dose** (estimé) : 0,2 g sur 7,5 g, c'est 2,7 %, soit ≈ 0,13 bar·s/g
    si la résistance suit la dose. L'écart est de 2,8 bar·s/g contre
    7,78. Le sens (moins de mouture, moins de résistance) est celui de
    l'écart, mais il faudrait un effet dix fois plus fort que la
    proportionnalité, non mesuré. La dose réelle est entre 7,4 et 7,7 g :
    la tare prise 0,1 g trop haut et l'arrondi à 0,1 g de la balance
    laissent le sens de l'erreur ouvert. À cran fixe, le journal relève
    déjà 4,7 à 7,6 bar·s/g (6/11).
- *Régulation au débit, estimé.* Rien à masquer ici : la galette tient
  (9 %). À 1,30 g/s sur 4,95 bar·s/g, la régulation ramènerait le plateau
  vers 6,4 bar et changerait deux choses à la fois. Pas réintroduite.
- *Amertume, observé ; cause estimée.* « Plus amère » que la veille, avec
  une tasse **plus chaude** (+3,37 °C contre +2,36 °C) et un débit plus
  rapide (18 g en 10,9 s). Une galette plus ouverte et une eau plus chaude
  vont tous deux dans le sens d'une sur-extraction ; la mouture n'a pas
  changé. Sans TDS, rien ne la chiffre, et le débit rapide devrait plutôt
  sous-extraire : la lecture est incertaine.
- *Pic à 9,12 bar, mesuré.* Sous l'ouverture de l'OPV (≈ 9,4 bar), contre
  9,49 et 9,41 bar quand la galette résistait plus au départ.
- *Pression après l'arrêt.* Non relevée.

Bilan de cette infusion par rapport à l'attendu du 03/12 à 13 h 38 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis notés ; 7,5 g en panier | 27 ; poids sortis non notés ; **7,5 g affichés, dose réelle 7,4 à 7,7 g** |
| Préparation | transvasement puis WDT soigné ; mouture restée au dosing cup et agglomérats notés | WDT soigné ; dosing cup non noté |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,81 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,73 °C ; retour et durée non relevés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage | non relevé, aucune anomalie signalée |
| Remplissage | fin sur la pression vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml | 0,88 bar, 4,46 ml/s, 30,1 ml : atteint |
| Pré-infusion | 8 s à l'échéance, 14 à 17 ml, fin vers 2,2 à 2,8 bar | 8,07 s, 14,5 ml, 2,49 bar : atteint ; **0,8 g** en fin de pré-infusion |
| Mouillage | première goutte entre −1 s et +1,5 s autour du début de l'infusion, vers 45 ml ; marge de 12 à 18 ml | **−1,32 s**, 43,4 ml, marge de 13,3 ml : goutte un peu avant la fenêtre |
| Montée | 8 bar vers +2,5 à +4 s ; pic sous 9,4 bar | +3,47 s ; 9,12 bar : atteint |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s | 9,02 ± 0,05 bar ; **47 à 48 %** ; 5,42 ml/s : atteint |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar (6,45 à 7,78 à la MPB015) | **4,95 bar·s/g** : sous la plage et la plus basse à la MPB015 |
| Tenue | maximum, instant, fin et perte notés (8, 11, 26 et 20 %) ; première fenêtre au regard de 8,86 et 9,14 | 5,16 à 30,00 s → 4,70, **9 %** ; première fenêtre 5,11 ; 8,21 / 8,21 s |
| Débit | 0,85 à 1,65 g/s depuis 8 bar | **1,82 g/s** : au-dessus |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g | 8,92 bar à l'arrêt ; remontée non relevée ; 1,3 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,7 g, 21,1 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 13 et 22 s après le début de l'infusion | **10,9 s** : plus tôt |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; NTC au début de l'infusion, énergie et durée sur le groupe notées | +3,37 °C ; 92,64 °C ; 0 / 0 kJ ; durée non relevée |
| Mesures | TDS si possible | pas de TDS |
| Tasse | amertume au regard d'hier (légèrement amère) et du 02/12 à 14 h 00 (très bon) ; jet et aspect notés | **plus amère** ; jet et galette non signalés |

**Décision** (David). **Pas de pré-infusion** : fin au temps et fin sur le poids
décochées (durée de 8 s laissée), la rampe part à la fin du remplissage. Pour David, une phase à basse pression
trop longue (remplissage + pré-infusion) détruit la galette de ce café et
réduit sa résistance ; l'essai sans pré-infusion est le test limite. Rien
d'autre ne change : MPB015, 1.0.0, ViCafé, Philos 27, 7,5 g, WDT soigné,
remplissage à 40 % fini à 0,8 bar, consigne 90 °C, plafond de 60 %, sans
cible débit, plafond de 9 bar, anticipation de 0,5 g, cible 20 g.

*Faisabilité, lue dans le code.* La machine saute la pré-infusion quand
le mode effectif est « aucun » (ou « temps » avec une durée de 0 ;
`machine.rs`, vers la ligne 754). David a choisi le mode « aucun », ce qui
revient au même que 0 s. Le passage direct du remplissage à
l'infusion n'a pas été observé sur une capture : rien ne dit que la rampe
démarre comme prévu.

*Attendus estimés.* Le remplissage ne change pas : fin vers 0,88 bar,
≈ 30 ml (25 à 35). La rampe, de 25 à 60 % par pas de 5 % en 2,5 s, arrive
sur une galette moins mouillée. La première goutte vient à 43 à 46 ml
d'amont, soit ≈ 13 à 16 ml après la fin du remplissage, dans les 2 à 4 s de
la rampe, à une pression plus haute qu'avant (3 à 5 bar plutôt que 2,2 à
3,4). 8 bar vers +2 à +4 s, pic de 9,3 à 9,7 bar possible (la rampe arrive
sur une galette plus sèche et plus résistante). Résistance de 6,5 à
9 bar·s/g si l'hypothèse de David tient (galette mieux préservée, plus
résistante) ; autour de 5 bar·s/g si la baisse du jour vient de la dose.
Une première fenêtre haute (≥ 8 bar·s/g) suivie d'une perte de 20 % ou plus
dirait que la galette résiste puis cède, comme à 6 s, sans gain. Les deux
causes de la baisse (pré-infusion, dose) restent mêlées tant que la dose
n'est pas contrôlée.

**Prochaine infusion** : pré-infusion à 0 s, le reste inchangé ; dose
contrôlée (tare vérifiée, poids de la mouture avant et après le dose
finisher notés).

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.0.0, remplissage 40 % à 0,8 bar, **sans pré-infusion (mode « aucun »)**, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis (avant et après le dose finisher) notés ; 7,5 g en panier, tare vérifiée |
| Préparation | transvasement puis WDT soigné ; mouture restée au dosing cup et agglomérats notés ; humidité du salon si donnée |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin sur la pression vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | **absente : passage du remplissage à l'infusion sans phase intermédiaire** ; à défaut, durée de la phase notée |
| Mouillage | première goutte (0,3 g) dans les 2 à 4 s après la fin du remplissage, vers 43 à 46 ml d'amont, à 3 à 5 bar ; marge de 13 à 16 ml |
| Montée | 8 bar vers +2 à +4 s après la fin du remplissage ; pic de 9,3 à 9,7 bar (9,12 à 9,49 bar à la MPB015) |
| Régulation | pression seule ; plateau à 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 5,4 à 10,4 bar·s/g, à 9,0 bar ; **6,5 à 9 si la pré-infusion était en cause**, ≈ 5 si c'est la dose (4,95 à 7,78 à la MPB015) |
| Tenue | maximum, instant, fin et perte notés (9, 20 et 26 % à la MPB015) ; première fenêtre au regard de 5,11 (8 s), 8,86 et 9,14 (6 s) bar·s/g ; temps à ≥ 8 bar égal à la durée depuis 8 bar |
| Débit | 0,85 à 1,65 g/s depuis 8 bar ; hausse en cours d'infusion notée |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Balance | ni accélération avant l'arrêt, ni chute après |
| Arrivée | 18 g entre 13 et 22 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; NTC au début de l'infusion, énergie pendant l'infusion et durée sur le groupe notées |
| Mesures | TDS si possible |
| Tasse | amertume au regard d'aujourd'hui (plus amère), d'hier (légèrement amère) et du 02/12 à 14 h 00 (très bon) ; jet et aspect de la galette notés |

### 4 décembre, 14 h 15 — `261204-141503`

**Contexte.** Sixième infusion à la MPB015, quatrième en écran et sensors
1.0.0. **Deux réglages changent** depuis 9 h 43 : **pas de pré-infusion**
(mode « aucun » ; 8 s avant) et **puck screen de 58 mm** posé sur la
galette (aucun avant en single espresso). Remplissage à 40 % fini à
0,8 bar, plafond de 60 %, consigne 90 °C, sans cible débit, plafond de
9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27. Pas de TDS.

**Observé par David.** **7,5 g de mouture**, à la précision habituelle de
±0,1 g. **Un peu amère.** Rien d'autre de signalé.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,54 → 0,61 bar |
| Remplissage | 8,03 s | 7,74 s | 34,9 ml (4,52 ml/s) | 0,61 → 0,90 bar |
| Pré-infusion | — | absente | — | — |
| Infusion | 15,76 s | 18,61 s | 34,1 ml | 0,90 → 8,92 bar (**9,53 max**) |

- **Pré-infusion absente, mesuré** : la capture passe du remplissage à
  l'infusion à 15,76 s, la pompe de 40 à 60 %. Le mode « aucun » fait ce
  qui était prévu.
- **Première goutte (0,3 g) à 17,96 s, +2,20 s** après le début de
  l'infusion, **à 5,68 bar**, **48,2 ml** d'amont (43,4 à 46,2 ml avant) ;
  marge de remplissage de 13,3 ml (48,2 − 34,9).
- **Montée** : 1 bar 0,12 s après le début de l'infusion, 2 bar à +1,2 s,
  **8 bar à 18,49 s (+2,73 s)**, 1,0 g en tasse ; pic à **9,53 bar** à
  19,66 s.
- **Régulation** : rampe 2,2 s, pression 14,7 s, aucune durée au débit.
- **Résistance de 7,60 bar·s/g** (même valeur ramenée à 7,5 g) de 20,54 à
  34,21 s, **à 9,01 ± 0,08 bar** : 1,19 g/s, 1,17 ml/s au Digmesa, pompe à
  **42 à 44 %**, 1 102 tr/min, 6,59 ml/s refoulés, glissement de 5,41 ml/s.
- **Tenue de la galette** : **8,91 bar·s/g** en première fenêtre, maximum
  de **9,09 à 21,71 s**, **7,00** en dernière fenêtre ; **perte de 23 %**.
- **Temps à ≥ 8 bar : 15,88 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 15,88 s, 1,17 g/s** en tasse, 1,19 ml/s en amont.
- **19,6 g à l'arrêt de la pompe** (34,37 s, 8,92 bar). **20,8 g en poids
  final**, **1,2 g de gouttes**.
- **Ratio 2,77** au script (20,8 / 7,5).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **04/12 14 h 15, MPB015, sans pré-infusion, puck screen** | 2,6 s | 6,6 s | 11,0 s | **17,5 s** |
  | 04/12 9 h 43, MPB015, pré-infusion 8 s | 0,1 s | 3,6 s | 6,3 s | 10,9 s |
  | 03/12 13 h 38, MPB015, 6 s | 2,8 s | 7,2 s | 11,7 s | 18,2 s |
  | 03/12 8 h 27, MPB015, 6 s | 3,2 s | 7,7 s | 11,6 s | 18,0 s |
  | 02/12 14 h 00, MPB015, 6 s | 3,0 s | 6,6 s | 10,5 s | 16,4 s |
  | 02/12 13 h 39, MPB015, 6 s | 3,2 s | 6,5 s | 10,2 s | 15,9 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

  Les arrivées comptent depuis le début de l'infusion : sans
  pré-infusion, elles incluent le mouillage que la pré-infusion faisait
  avant.

**Thermique.** NTC à 90,09 °C au départ, **+1,76 °C pendant le
remplissage**, **91,82 °C au début de l'infusion** (92,64 °C à 9 h 43,
91,23 °C le 3/12 à 13 h 38), 90,05 à 92,19 °C pompe en marche, 90,28 °C à
l'arrêt. **Tasse : 91,47 °C, +1,47 °C sur la consigne de 90 °C** (+3,37 °C
à 9 h 43, +2,36 °C le 3/12 à 13 h 38). Énergie, commande / SSR : précharge
8,51 / 8,34 kJ, remplissage 8,36 / 8,29 kJ, **infusion 1,52 / 2,00 kJ**
(0 / 0 kJ à 9 h 43, après 5,49 / 5,42 kJ de pré-infusion). Pression
maximale au rinçage 0,17 bar, NTC à l'ouverture du guide 88,05 °C ; retour
à la consigne et durée sur le groupe non relevés.

Le script donnait « — » pour la variation pendant le remplissage quand la
pré-infusion manque ; il prend maintenant le début de l'infusion comme fin
du remplissage (test ajouté).

**Lecture.**

- *Galette résistante puis qui cède, mesuré.* 7,60 bar·s/g, une première
  fenêtre à 8,91 et une perte de 23 % : c'est le motif des infusions à 6 s
  du 3/12 (7,42 et 7,78 bar·s/g, premières fenêtres de 9,14 et 8,86, pertes
  de 26 et 20 %). L'attendu posé à 9 h 43 le disait : « une première
  fenêtre haute suivie d'une perte de 20 % ou plus dirait que la galette
  résiste puis cède, comme à 6 s, sans gain ».
- *Sur la pré-infusion, mesuré.* Sans phase à basse pression (7,7 s et
  34,9 ml de remplissage avant la rampe, contre 12,6 s et 41,0 ml à 6 s et
  14,8 s et 44,6 ml à 8 s), la résistance revient dans la plage des
  infusions à 6 s (6,45 à 7,78) et ne la dépasse pas. La galette cède
  autant pendant l'infusion : la perte de 20 à 26 % ne vient pas de la
  pré-infusion. Le 4,95 bar·s/g de 9 h 43 reste isolé ; la dose incertaine
  de ce matin (7,4 à 7,7 g) l'explique mal (estimé, ≈ 0,13 bar·s/g), mais
  rien d'autre ne le sépare de la pré-infusion de 8 s.
- *Deux réglages changés, rien ne les sépare.* Le puck screen peut
  répartir l'eau autrement sur la galette et réduit l'espace libre au-dessus
  ; aucune mesure de cette capture ne distingue son effet de celui de la
  pré-infusion supprimée. Le retour à la plage de 6 s est cohérent avec
  « pas d'effet du puck screen », sans le prouver.
- *Mouillage, estimé.* La goutte arrive à 48,2 ml, 2 à 5 ml plus tard que
  les précédentes, sous 5,68 bar : la rampe comprime plus d'eau dans le
  circuit avant que la galette ne laisse passer. Le remplissage, 4,8 ml
  plus long qu'à 9 h 43 (34,9 contre 30,1 ml), garde la même marge de
  13,3 ml. Le puck screen, qui occupe de l'espace libre, irait plutôt dans
  le sens d'une goutte plus tôt.
- *Pic à 9,53 bar, mesuré.* Au-dessus de l'ouverture de l'OPV
  (≈ 9,4 bar) : la rampe arrive sur une galette sèche et résistante, comme
  prévu.
- *Chauffe, mesuré.* Sans pré-infusion, la chaudière ne reçoit pas les
  ≈ 5 kJ de cette phase et l'infusion part à 91,82 °C ; la tasse descend à
  +1,47 °C, sous la plage de +2 à +3,5 °C. L'infusion appelle 1,5 à 2,0 kJ.
- *Amertume, observé ; cause non établie.* « Un peu amère », comme le 3/12
  à 13 h 38 (légèrement amère), moins que ce matin. La tasse la plus froide
  de la série et un débit dans la plage (1,17 g/s) ne vont pas vers une
  sur-extraction thermique ; sans TDS, rien ne la chiffre.

Bilan de cette infusion par rapport à l'attendu du 04/12 à 9 h 43 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; grains, poids sortis (avant et après le dose finisher) notés ; 7,5 g en panier, tare vérifiée | 27 ; poids sortis non notés ; 7,5 g ± 0,1 g |
| Préparation | transvasement puis WDT soigné ; mouture restée au dosing cup et agglomérats notés ; humidité si donnée | rien de signalé ; **puck screen de 58 mm ajouté** |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,77 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,05 °C ; retour et durée non relevés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage | −0,0 g au début et à la fin du remplissage : atteint |
| Remplissage | fin vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml | 0,90 bar, 4,52 ml/s, 34,9 ml : atteint, en haut de plage |
| Pré-infusion | absente | absente : atteint |
| Mouillage | goutte dans les 2 à 4 s, vers 43 à 46 ml, à 3 à 5 bar ; marge de 13 à 16 ml | +2,20 s ; **48,2 ml** ; **5,68 bar** ; marge 13,3 ml : volume et pression un peu au-dessus |
| Montée | 8 bar vers +2 à +4 s ; pic de 9,3 à 9,7 bar | +2,73 s ; 9,53 bar : atteint |
| Régulation | pression seule ; 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s | 9,01 ± 0,08 bar ; 42 à 44 % ; 5,41 ml/s : atteint |
| Résistance | 6,5 à 9 si la pré-infusion était en cause, ≈ 5 si c'est la dose | **7,60 bar·s/g** : dans la plage « pré-infusion », mais au niveau des infusions à 6 s |
| Tenue | maximum, instant, fin et perte notés ; première fenêtre au regard de 5,11, 8,86 et 9,14 ; temps à ≥ 8 bar égal à la durée depuis 8 bar | 9,09 à 21,71 s → 7,00, **23 %** ; première fenêtre **8,91** ; 15,88 / 15,88 s |
| Débit | 0,85 à 1,65 g/s ; hausse en cours d'infusion notée | 1,17 g/s ; la perte de 23 % se lit en pression, débit tenu |
| Arrêt | pression à l'arrêt et remontée notées ; gouttes de 0,9 à 1,6 g | 8,92 bar ; remontée non relevée ; 1,2 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,6 g, 20,8 g : atteint |
| Balance | ni accélération avant l'arrêt, ni chute après | rien relevé |
| Arrivée | 18 g entre 13 et 22 s | 17,5 s : atteint |
| Chauffe | tasse entre +2 et +3,5 °C ; NTC au début de l'infusion, énergie et durée sur le groupe notées | **+1,47 °C : sous la plage** ; 91,82 °C ; 1,52 / 2,00 kJ ; durée non relevée |
| Mesures | TDS si possible | pas de TDS |
| Tasse | amertume au regard de ce matin (plus amère), d'hier (légèrement amère) et du 02/12 à 14 h 00 (très bon) ; jet et galette notés | **un peu amère** ; jet et galette non signalés |

**Décision** (David). **Pré-infusion réintroduite à 6 s**, à 25 %, fin au
temps, sans fin sur le poids, **puck screen gardé**. Rien d'autre ne
change : MPB015, 1.0.0, ViCafé, Philos 27, 7,5 g, remplissage à 40 % fini
à 0,8 bar, consigne 90 °C, plafond de 60 %, sans cible débit, plafond de
9 bar, anticipation de 0,5 g, cible 20 g. Face aux quatre infusions à 6 s
du 2 et du 3/12, un seul réglage diffère : le puck screen.

*Attendus estimés.* L'hydraulique avant la rampe reprend celle des
infusions à 6 s : pré-infusion à l'échéance, ≈ 11 ml, fin vers 2 à
2,5 bar ; première goutte vers 43 à 48 ml d'amont, entre −1 et +2 s du
début de l'infusion. Le pic retombe sous la soupape (9,1 à 9,5 bar). La
chauffe retrouve l'énergie de la pré-infusion : tasse entre +2 et +3,5 °C.
Ce qui dira l'effet du puck screen : la résistance et la perte. Dans la
plage des infusions à 6 s (6,45 à 7,78 bar·s/g, pertes de 8 à 26 %), aucun
effet lisible. Au-dessus de 7,8 bar·s/g avec une perte sous 15 %, le
puck screen tient la galette. Sous 6 bar·s/g, la galette part ouverte
comme à 9 h 43, et la pré-infusion redevient la suspecte.

**Prochaine infusion** : pré-infusion de 6 s à 25 %, puck screen, le reste
inchangé.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.0.0, remplissage 40 % à 0,8 bar, **pré-infusion 6 s à 25 %**, **puck screen 58 mm**, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; 7,5 g en panier ; poids sortis notés si donnés |
| Préparation | WDT et puck screen comme à 14 h 15 |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | 6 s à l'échéance, ≈ 9 à 13 ml, fin vers 2 à 2,5 bar |
| Mouillage | première goutte vers 43 à 48 ml d'amont, entre −1 et +2 s du début de l'infusion ; marge de 12 à 16 ml |
| Montée | 8 bar vers +2,5 à +4 s ; pic de 9,1 à 9,5 bar |
| Régulation | pression seule ; 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 6,45 à 7,78 bar·s/g si le puck screen ne change rien ; au-dessus de 7,8 s'il tient la galette ; sous 6 si la galette part ouverte |
| Tenue | première fenêtre au regard de 8,86 et 9,14 (6 s) et 8,91 (sans pré-infusion) ; perte au regard de 8 à 26 % (6 s) et 23 % ; sous 15 % si le puck screen tient la galette |
| Débit | 0,85 à 1,65 g/s depuis 8 bar |
| Arrêt | pression à l'arrêt ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Arrivée | 18 g entre 15 et 19 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,5 °C sur 90 °C ; NTC au début de l'infusion et énergie de la pré-infusion notées |
| Mesures | TDS si possible |
| Tasse | amertume au regard de 14 h 15 (un peu amère), 9 h 43 (plus amère) et du 02/12 à 14 h 00 (très bon) |

### 5 décembre, 10 h 24 — `261205-102553`

**Contexte.** Septième infusion à la MPB015, cinquième en écran et sensors
1.0.0. Profil lu dans la capture : **pré-infusion de 6 s** à 25 %, fin au
temps, sans fin sur le poids (aucune à 14 h 15), remplissage à 40 % fini à
0,8 bar, plafond de 60 %, consigne 90 °C, sans cible débit, plafond de
9,0 bar, anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27, **7,5 g de
mouture**. **Puck screen de 58 mm, retourné** : les trous espacés face à la
douche, le mesh face au café (l'inverse le 4/12 à 14 h 15). Pas de TDS.

**Observé par David.** **Très content du résultat en tasse.** Rien d'autre
de signalé. Il reprend le TDS à partir de la prochaine infusion.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,03 s | — | 0,59 → 0,66 bar |
| Remplissage | 8,03 s | 6,73 s | 30,1 ml (4,48 ml/s) | 0,66 → 0,93 bar |
| Pré-infusion | 14,76 s | 5,97 s, à l'échéance | 10,4 ml (1,75 ml/s) | 0,93 → **2,74 bar** |
| Infusion | 20,73 s | 18,30 s | 23,7 ml | 2,74 → 8,98 bar (**9,02 max**) |

- **Départ** : −0,1 g pendant la précharge, 0,0 g à la fin du remplissage.
- **Fin réelle du remplissage** : dernier échantillon à 0,84 bar, passage
  en pré-infusion à 0,93 bar.
- **Pré-infusion à l'échéance**, 10,4 ml, fin à **2,74 bar** (2,06 bar le
  3/12 à 13 h 38). 0,1 g en tasse au passage en infusion. Phase à faible
  débit : 12,70 s et 40,5 ml avant la rampe (12,59 s et 41,0 ml le 3/12 à
  13 h 38).
- **Première goutte (0,3 g) à 21,29 s, +0,56 s** après le début de
  l'infusion, **à 2,99 bar**, **41,0 ml** d'amont (43,4 à 46,2 ml aux
  infusions avec pré-infusion depuis le 2/12) ; marge de remplissage de
  **10,9 ml** (41,0 − 30,1).
- **Montée** : **8 bar à 23,75 s (+3,02 s)**, 2,3 g en tasse. **Pas de
  dépassement** : le maximum de 9,02 bar tombe à 31,09 s, en plein
  plateau (9,49 bar au 3/12 à 13 h 38, 9,53 bar le 4/12 à 14 h 15).
- **Régulation** : rampe 2,4 s, pression 14,2 s, aucune durée au débit.
- **Résistance de 7,81 bar·s/g** (même valeur ramenée à 7,5 g) de 25,86 à
  38,96 s, **à 8,97 ± 0,03 bar** : 1,15 g/s, 1,16 ml/s au Digmesa, pompe à
  **42 à 44 %**, 1 097 tr/min, 6,56 ml/s refoulés, glissement de 5,40 ml/s.
- **Tenue de la galette** : **8,07 bar·s/g** en première fenêtre, maximum
  de **8,39 à 27,15 s**, **7,20** en dernière fenêtre ; **perte de 14 %**.
  À 8,97 bar, le débit passe de ≈ 1,11 à ≈ 1,25 g/s (pression / résistance
  de fenêtre), **+12 %** (+25 % le 3/12 à 13 h 38).
- **Temps à ≥ 8 bar : 15,28 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 15,28 s, 1,13 g/s** en tasse, 1,18 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (39,02 s, 8,98 bar). **20,5 g en poids
  final**, **1,0 g de gouttes**.
- **Ratio 2,74** au script (20,5 / 7,5).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **05/12 10 h 24, MPB015, 6 s, puck screen retourné** | 1,6 s | 5,8 s | 10,3 s | **17,1 s** |
  | 04/12 14 h 15, MPB015, sans pré-infusion, puck screen | 2,6 s | 6,6 s | 11,0 s | 17,5 s |
  | 04/12 9 h 43, MPB015, pré-infusion 8 s | 0,1 s | 3,6 s | 6,3 s | 10,9 s |
  | 03/12 13 h 38, MPB015, 6 s | 2,8 s | 7,2 s | 11,7 s | 18,2 s |
  | 03/12 8 h 27, MPB015, 6 s | 3,2 s | 7,7 s | 11,6 s | 18,0 s |
  | 02/12 14 h 00, MPB015, 6 s | 3,0 s | 6,6 s | 10,5 s | 16,4 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,02 °C au départ, +2,41 °C pendant le remplissage,
−0,54 °C pendant la pré-infusion ; **91,86 °C au début de l'infusion**
(91,23 °C le 3/12 à 13 h 38, 92,70 et 92,88 °C aux deux précédentes à 6 s),
89,99 à **94,63 °C** pompe en marche, **92,79 °C à l'arrêt** (90,28 à
91,80 °C aux quatre précédentes). **Tasse : 93,78 °C, +3,78 °C sur la
consigne de 90 °C**, la plus chaude à la MPB015 (+1,47 à +3,37 °C). Énergie,
commande / SSR : précharge 8,52 / 8,46 kJ, remplissage 7,27 / 7,29 kJ,
**pré-infusion 4,19 / 3,87 kJ**, infusion 0,06 / 0 kJ.

**Routine** : guide ouvert à 89,41 °C ; rinçage de 5,0 s, 30,1 ml,
29,5 g, pression maximale 0,19 bar. **Retour à la consigne en 81,0 s**,
minimum de 82,1 °C. Porte-filtre en place **2 037,9 s** (34 min) après la
consigne ; préparation de 125,7 s. Tasse de 125,3 g.

**Lecture.**

- *Même résistance moyenne, galette moins dure au départ, mesuré.* Face au
  3/12 à 13 h 38, qui ne diffère que par le puck screen : résistance de
  7,81 contre 7,78 bar·s/g, 1,13 contre 1,12 g/s depuis 8 bar, pompe à 42 à
  44 % contre 41 à 44 %. L'écart est au début du plateau : première
  fenêtre de 8,07 contre 8,86 (9,14 le 3/12 à 8 h 27, 8,91 le 4/12 à
  14 h 15), maximum de 8,39 contre 9,05. La dernière fenêtre est la même
  (7,20 contre 7,24 ; 6,79 et 7,00). La perte tombe à 14 % parce que le
  maximum est plus bas, pas parce que la fin est plus haute : la galette
  finit aussi ouverte qu'avant, elle part moins fermée.
- *Seuil de l'attendu, mesuré.* « Au-dessus de 7,8 bar·s/g avec une perte
  sous 15 % » : 7,81 et 14 % le passent de justesse. Les 0,03 bar·s/g de
  plus qu'au 3/12 sont dans le bruit d'une infusion à l'autre ; ce qui
  change vraiment est la forme (départ plus bas, perte plus faible), pas le
  niveau.
- *Montée sans dépassement, estimé.* Une galette moins résistante à
  l'arrivée de la rampe (8,07 bar·s/g) laisse passer le débit de la rampe
  sans faire monter la pression au-delà de la consigne : 9,02 bar au plus,
  contre 9,49 à 9,53 bar quand la première fenêtre dépassait 8,8.
- *Mouillage plus tôt, estimé.* Goutte à 41,0 ml contre 43,4 à 46,2 ml, et
  pré-infusion finie plus haut (2,74 contre 2,06 bar à 13 h 38, pour le même
  volume d'amont) : le puck screen occupe une partie de l'espace libre
  au-dessus de la galette, qui se remplit et se met en pression plus tôt.
  Le volume du disque n'est pas mesuré ; quelques millilitres suffisent à
  expliquer l'écart.
- *Deux réglages changent depuis 14 h 15, un seul face aux infusions à
  6 s.* Face au 4/12 à 14 h 15, la pré-infusion revient et le puck screen
  est retourné. Face aux infusions à 6 s du 2 et du 3/12, seul le puck
  screen diffère, mais il est posé dans le sens du jour : rien ne sépare
  l'effet du disque de celui de son orientation, puisque le sens du 4/12
  n'a jamais été essayé avec une pré-infusion.
- *Chauffe, mesuré ; cause non établie.* +3,78 °C, au-dessus de la plage de
  +2 à +3,5 °C, avec une NTC qui monte de 91,86 à 94,63 °C pompe en marche
  sans chauffe pendant l'infusion (0 kJ), comme le 2/12 à 14 h 00
  (94,58 °C, +3,04 °C). L'énergie de la pré-infusion (3,87 kJ au SSR) est
  dans la plage des infusions à 6 s (3,93 à 4,88 kJ). Les 34 min de
  porte-filtre en place après la consigne agissent sur le groupe et le
  porte-filtre, que la NTC ne voit pas ; ce n'est pas une explication de
  la NTC.
- *Goût, observé.* « Très content », le meilleur retour depuis le 2/12 à
  14 h 00 (« très bon »), avec la perte la plus faible des infusions à 6 s
  après celles du 2/12 (8 et 11 %). La tasse la plus chaude de la série
  n'a pas rendu le café amer, alors que +3,37 °C à 9 h 43 allait avec
  « plus amère » sur une galette ouverte (4,95 bar·s/g). Sans TDS, rien ne
  chiffre l'extraction.

Bilan de cette infusion par rapport à l'attendu du 04/12 à 14 h 15 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; 7,5 g en panier ; poids sortis notés si donnés | 27 ; 7,5 g ; poids sortis non donnés |
| Préparation | WDT et puck screen comme à 14 h 15 | **puck screen retourné** (trous espacés vers la douche, mesh vers le café) |
| Dose | 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,74 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,41 °C ; retour en 81,0 s ; porte-filtre en place 2 037,9 s, préparation 125,7 s |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage | −0,1 à 0,0 g : atteint |
| Remplissage | fin vers 0,85 à 0,9 bar, 4,3 à 4,6 ml/s, 25 à 35 ml | 0,93 bar au passage (0,84 bar avant), 4,48 ml/s, 30,1 ml : atteint |
| Pré-infusion | 6 s à l'échéance, ≈ 9 à 13 ml, fin vers 2 à 2,5 bar | 5,97 s, 10,4 ml ; **2,74 bar** : pression au-dessus |
| Mouillage | goutte vers 43 à 48 ml, entre −1 et +2 s du début de l'infusion ; marge de 12 à 16 ml | +0,56 s ; **41,0 ml** ; marge **10,9 ml** : plus tôt en volume |
| Montée | 8 bar vers +2,5 à +4 s ; pic de 9,1 à 9,5 bar | +3,02 s ; **9,02 bar, sans dépassement** : pic sous la plage |
| Régulation | pression seule ; 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s | 8,97 ± 0,03 bar ; 42 à 44 % ; 5,40 ml/s : atteint |
| Résistance | 6,45 à 7,78 si le puck screen ne change rien ; au-dessus de 7,8 s'il tient la galette ; sous 6 si la galette part ouverte | **7,81 bar·s/g** : au seuil, au niveau du 3/12 à 13 h 38 |
| Tenue | première fenêtre au regard de 8,86, 9,14 et 8,91 ; perte au regard de 8 à 26 % et 23 % ; sous 15 % si le puck screen tient la galette | première fenêtre **8,07** ; 8,39 à 27,15 s → 7,20 ; **perte de 14 %** ; 15,28 / 15,28 s |
| Débit | 0,85 à 1,65 g/s depuis 8 bar | 1,13 g/s : atteint |
| Arrêt | pression à l'arrêt ; gouttes de 0,9 à 1,6 g | 8,98 bar ; 1,0 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,5 g : atteint |
| Arrivée | 18 g entre 15 et 19 s | 17,1 s : atteint |
| Chauffe | tasse entre +2 et +3,5 °C ; NTC au début de l'infusion et énergie de la pré-infusion notées | **+3,78 °C : au-dessus** ; 91,86 °C ; 4,19 / 3,87 kJ |
| Mesures | TDS si possible | pas de TDS ; repris à la prochaine infusion |
| Tasse | amertume au regard de 14 h 15 (un peu amère), 9 h 43 (plus amère) et du 02/12 à 14 h 00 (très bon) | **très content** |

**Décision** (David). **Rien ne change** : MPB015, 1.0.0, ViCafé, Philos 27,
7,5 g, puck screen dans le sens du jour (trous espacés vers la douche, mesh
vers le café), remplissage à 40 % fini à 0,8 bar, pré-infusion de 6 s à
25 %, consigne 90 °C, plafond de 60 %, sans cible débit, plafond de 9 bar,
anticipation de 0,5 g, cible 20 g. **TDS mesuré** après l'infusion.

*Attendus estimés.* La même infusion dit si la forme du jour se
reproduit : première fenêtre vers 8 bar·s/g (8,86 à 9,14 sans puck
screen), perte sous 15 %, montée sans dépassement de la soupape, goutte
vers 41 ml. Une première fenêtre revenue vers 9 avec un pic au-dessus de
9,4 bar et une perte de 20 % ou plus dirait que le départ moins fermé du
jour tenait à la variabilité de la galette, pas au puck screen. Le TDS
donne un premier chiffre d'extraction sur ce réglage ; les extractions
du Philos vont de 20,9 à 22,4 % (19 au 24/11).

**Prochaine infusion** : identique, avec TDS.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.0.0, remplissage 40 % à 0,8 bar, pré-infusion 6 s à 25 %, puck screen 58 mm trous vers la douche, plafond 60 %, consigne 90 °C, sans cible débit, plafond 9,0 bar, anticipation 0,5 g, ViCafé, Philos 27) |
| --- | --- |
| Moulin | chiffre 27 ; 7,5 g en panier ; poids sortis notés si donnés |
| Préparation | WDT et puck screen comme à 10 h 24 |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin vers 0,85 à 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | 6 s à l'échéance, ≈ 9 à 13 ml, fin vers 2 à 2,8 bar |
| Mouillage | première goutte vers 40 à 46 ml d'amont, entre −1 et +2 s du début de l'infusion ; marge de 10 à 16 ml |
| Montée | 8 bar vers +2,5 à +4 s ; pic sous 9,4 bar si le départ reste peu fermé |
| Régulation | pression seule ; 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s |
| Résistance | 6,45 à 7,9 bar·s/g (7,81 aujourd'hui) |
| Tenue | première fenêtre vers 8 (8,07 aujourd'hui ; 8,86 et 9,14 sans puck screen) ; perte sous 15 % (14 % aujourd'hui ; 20 et 26 % au 3/12) |
| Débit | 0,85 à 1,65 g/s depuis 8 bar |
| Arrêt | pression à l'arrêt ; gouttes de 0,9 à 1,6 g |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final |
| Arrivée | 18 g entre 15 et 19 s après le début de l'infusion |
| Chauffe | tasse entre +2 et +3,8 °C sur 90 °C ; NTC au début de l'infusion, maximum pompe en marche et énergie de la pré-infusion notés |
| Mesures | **TDS et extraction** (`coffeetool tds --capture`, `--dose-g` si la dose diffère) |
| Tasse | au regard d'aujourd'hui (très content) et du 02/12 à 14 h 00 (très bon) |

### 6 décembre, 9 h 28 — `261206-093350`

**Contexte.** Huitième infusion à la MPB015, sixième en écran et sensors
1.0.0. Profil lu dans la capture, inchangé : pré-infusion de 6 s à 25 %,
fin au temps, sans fin sur le poids, remplissage à 40 % fini à 0,8 bar,
plafond de 60 %, consigne 90 °C, sans cible débit, plafond de 9,0 bar,
anticipation de 0,5 g, cible 20 g. ViCafé, Philos 27. **Moulin nettoyé
avant cette infusion** : **7,85 g de grains, 7,4 g de mouture sortis**,
0,45 g retenus (0,3 g au premier café après le nettoyage du 30/11) ;
David n'a pas pu en extraire plus. Puck screen dans le sens du 5/12 (trous
espacés vers la douche, mesh vers le café). **Pas de TDS** : tasse bue
avant. Humidité donnée par David : salon 46 %, point de rosée 10,1 °C ;
extérieur 91 %, point de rosée 1,6 °C. Boîtier de l'écran à 35,6 °C et
31,8 %.

**Observé par David.** **Au goût, dans la catégorie « north star ».**
Tout bu. Rien d'autre de signalé. À la lecture, deux remarques : la
galette a **peu perdu de résistance** au fil de l'infusion, peut-être la
clé du goût ; et l'infusion a démarré avec **déjà pas mal de gouttes en
tasse**, une pré-infusion qui a eu le temps d'imbiber complètement la
galette.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,53 → 0,60 bar |
| Remplissage | 8,01 s | 6,97 s | 31,7 ml (4,55 ml/s) | 0,60 → 0,89 bar |
| Pré-infusion | 14,98 s | 6,15 s, à l'échéance | 10,8 ml (1,76 ml/s) | 0,89 → **2,94 bar** |
| Infusion | 21,13 s | **12,13 s** | 22,1 ml | 2,94 → 8,98 bar (9,05 max) |

- **Départ** : 0,0 g au début de la capture et à la fin du remplissage.
- **Fin réelle du remplissage** : dernier échantillon à 0,85 bar, passage
  en pré-infusion à 0,89 bar.
- **Pré-infusion à l'échéance**, 10,8 ml, fin à **2,94 bar** (2,74 bar le
  5/12, 2,06 bar le 3/12 à 13 h 38). **0,9 g en tasse au passage en
  infusion** (0,1 g le 5/12). Phase à faible débit : 13,12 s et 42,5 ml
  avant la rampe (12,70 s et 40,5 ml le 5/12).
- **Première goutte (0,3 g) à 20,27 s, −0,87 s** avant le début de
  l'infusion, **à 2,70 bar**, **41,8 ml** d'amont (41,0 ml le 5/12) ;
  marge de remplissage de **10,1 ml** (41,8 − 31,7).
- **Montée** : **8 bar à 24,15 s (+3,01 s)**, **4,5 g en tasse** (2,3 g le
  5/12). Maximum de **9,05 bar à 27,24 s**, sans dépassement.
- **Régulation** : rampe 2,1 s, pression 9,6 s, aucune durée au débit.
- **Résistance de 5,38 bar·s/g** (≈ 5,45 ramenée à 7,5 g) de 26,22 à
  33,21 s, **à 8,97 ± 0,04 bar** : **1,67 g/s**, 1,67 ml/s au Digmesa,
  pompe à **45 à 47 %**, 1 180 tr/min, 7,05 ml/s refoulés, glissement de
  5,38 ml/s. **−31 %** sur le 5/12 (7,81).
- **Tenue de la galette** : **5,64 bar·s/g** en première fenêtre, maximum
  de **5,71 à 27,46 s**, **5,12** en dernière fenêtre ; **perte de 10 %**.
  À 8,97 bar, le débit passe de ≈ 1,59 à ≈ 1,75 g/s (pression / résistance
  de fenêtre), **+10 %** (+12 % le 5/12).
- **Temps à ≥ 8 bar : 9,12 s**, toute la durée depuis 8 bar.
- **Depuis 8 bar : 9,12 s, 1,64 g/s** en tasse, 1,67 ml/s en amont.
- **19,5 g à l'arrêt de la pompe** (33,27 s, 8,98 bar). **20,9 g en poids
  final**, **1,4 g de gouttes**.
- **Ratio 2,83** au script (20,9 / 7,4).
- Arrivée en tasse, depuis le début de l'infusion :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **06/12 9 h 28, MPB015, 6 s, puck screen, moulin nettoyé, 7,4 g** | 0,0 s | 3,4 s | 6,5 s | **11,3 s** |
  | 05/12 10 h 24, MPB015, 6 s, puck screen retourné | 1,6 s | 5,8 s | 10,3 s | 17,1 s |
  | 04/12 14 h 15, MPB015, sans pré-infusion, puck screen | 2,6 s | 6,6 s | 11,0 s | 17,5 s |
  | 04/12 9 h 43, MPB015, pré-infusion 8 s | 0,1 s | 3,6 s | 6,3 s | 10,9 s |
  | 03/12 13 h 38, MPB015, 6 s | 2,8 s | 7,2 s | 11,7 s | 18,2 s |
  | 30/11 7 h 58, Philos 28, après nettoyage | 3,6 s | 6,2 s | 9,1 s | 13,6 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 89,98 °C au départ, +1,94 °C pendant le remplissage,
−1,27 °C pendant la pré-infusion ; **90,72 °C au début de l'infusion**
(91,86 °C le 5/12), 90,04 à **93,80 °C** pompe en marche, 92,86 °C à
l'arrêt. **Tasse : 92,93 °C, +2,93 °C sur la consigne de 90 °C** (+3,78 °C
le 5/12). Énergie, commande / SSR : précharge 8,10 / 8,09 kJ, remplissage
7,53 / 7,84 kJ, **pré-infusion 4,47 / 4,44 kJ**, infusion 0,04 / 0 kJ.

**Routine** : guide ouvert à 88,30 °C ; rinçage de 5,1 s, 30,5 ml,
30,8 g, pression maximale 0,19 bar. **Retour à la consigne en 51,7 s**,
minimum de 83,1 °C. Porte-filtre en place **340,6 s** après la consigne
(2 037,9 s le 5/12) ; préparation de 167,4 s. Tasse de 125,1 g. **Balance
perdue 4,0 s au cumul** entre l'ouverture du guide et « démarrer », la
première fois depuis le 2/12 ; poids à 0,0 g au départ, sans effet sur
l'infusion.

**Lecture.**

- *Galette nettement plus ouverte, mesuré ; cause probable le moulin
  nettoyé, non séparée.* 5,38 bar·s/g contre 7,81 la veille, 18 g en
  11,3 s au lieu de 17,1 s, infusion de 12,13 s au lieu de 18,30 s. La
  dose n'explique presque rien : ramenée à 7,5 g, la résistance vaut
  ≈ 5,45, soit −30 % au lieu de −31 %. Restent le moulin nettoyé, 0,45 g
  retenus, et la dispersion du Philos à préparation égale (30 à 43 %).
  Le seul autre premier café après nettoyage, le 30/11 à 7 h 58, était
  aussi le plus ouvert de sa série au chiffre 28 (3,31 bar·s/g, −28 %).
  Deux fois sur deux, le premier café après nettoyage part ouvert : c'est
  cohérent avec un moulin propre qui moud autrement tant qu'il n'a pas
  repris sa rétention, mais deux points ne l'établissent pas.
- *Même hydraulique que le 4/12 à 9 h 43, goût opposé, mesuré.* Goutte
  avant l'infusion, 18 g en 11,3 s contre 10,9 s, résistance de 5,38
  contre 4,95, perte de 10 % contre 9 %, tasse à +2,93 contre +3,37 °C.
  Le 4/12 à 9 h 43 était « plus amer » ; aujourd'hui « north star ». Ce
  qui diffère : pré-infusion de 6 s au lieu de 8 s, puck screen,
  moulin nettoyé, 7,4 g au lieu de 7,5 g. Rien dans la capture ne dit
  lequel compte pour le goût.
- *Le goût ne suit pas la résistance, mesuré.* Les trois tasses « north
  star » vont de 5,38 (aujourd'hui) à 6,20 (20/11) et 7,77 bar·s/g
  (1/12), avec des pertes de 10, 25 et 28 % ; le « très content » du 5/12
  est à 7,81 et 14 %. Sur ces points, ni la résistance ni la perte ne
  séparent les bonnes tasses des autres. Sans TDS, l'extraction
  d'aujourd'hui n'est pas chiffrée.
- *Perte et mouillage complet, les deux pistes de David, mesuré sur les
  infusions goûtées à la MPB015* (toutes en pression seule à 9 bar ;
  goutte depuis le début de l'infusion, négative si elle tombe pendant la
  pré-infusion) :

  | Infusion | Pré-infusion | Goutte | 1 g en tasse | Résistance | Perte | Goût |
  | --- | --- | ---: | ---: | ---: | ---: | --- |
  | 02/12 14 h 00 | 6 s | +2,19 s | 2,95 s | 6,78 | 8 % | très bon |
  | 03/12 8 h 27 | 6 s | +2,23 s | 3,19 s | 7,42 | 26 % | moins bonne, acide et amère |
  | 03/12 13 h 38 | 6 s | +1,74 s | 2,81 s | 7,78 | 20 % | légèrement amère |
  | 04/12 9 h 43 | 8 s | **−1,32 s** | 0,08 s | 4,95 | 9 % | **plus amère** |
  | 04/12 14 h 15 | aucune, puck screen | +2,20 s | 2,60 s | 7,60 | 23 % | un peu amère |
  | 05/12 10 h 24 | 6 s, puck screen | +0,56 s | 1,64 s | 7,81 | 14 % | très content |
  | **06/12 9 h 28** | 6 s, puck screen | **−0,87 s** | 0,00 s | 5,38 | **10 %** | **north star** |

  *Perte* : les trois infusions à 20 % ou plus sont toutes moins bonnes ;
  sur les quatre à 14 % ou moins, trois sont les meilleures de la série.
  L'exception est le 4/12 à 9 h 43, 9 % et « plus amère », à la dose
  incertaine (mouture retirée puis remise à la cuillère) et la plus
  ouverte (4,95). La piste tient sur six infusions sur sept. Les deux
  north stars de la MPB003 perdaient 25 et 28 %, mais sous une autre
  régulation et une autre pompe : elles ne se comparent pas directement.
  *Mouillage* : les trois infusions où la goutte tombe avant ou juste
  après le début de l'infusion perdent toutes peu (9, 14 et 10 %) ; les
  quatre où elle tombe vers +2 s perdent de 8 à 26 %. Le 4/12 à 9 h 43,
  sans puck screen, perd aussi peu que les deux avec : le mouillage
  complet, plus que le disque, irait avec la faible perte. Le goût, lui,
  ne suit pas le mouillage seul (4/12 à 9 h 43). Hypothèse non testée :
  une galette imbibée avant la montée à 9 bar gonfle en entier et se
  creuse moins de chemins, d'où une perte plus faible. Sept infusions ne
  l'établissent pas : le mouillage précoce coïncide aussi avec une
  pré-infusion finie plus haut (2,49 à 2,94 bar contre 1,77 à 2,06).
- *Mouillage et montée, mesuré.* Une galette moins résistante laisse
  passer la pré-infusion : goutte avant la rampe, 0,9 g en tasse au début
  de l'infusion, 4,5 g à 8 bar. La pression de fin de pré-infusion monte
  pourtant à 2,94 bar (2,74 le 5/12) : la goutte en volume est la même
  (41,8 contre 41,0 ml), ce qui va avec le puck screen qui occupe
  l'espace au-dessus de la galette (estimé au 5/12), pas avec la mouture.
- *Régulation, mesuré.* Pompe à 45 à 47 % pour tenir 9 bar sur un débit
  de 1,67 ml/s, contre 42 à 44 % à 1,16 ml/s le 5/12 : le glissement reste
  à 5,38 ml/s, la pompe ne fait que fournir le débit de plus.
- *Chauffe, mesuré ; cause non établie.* +2,93 °C après 341 s sur le
  groupe, contre +3,78 °C après 2 038 s la veille. Même NTC au départ
  (89,98 contre 90,02 °C), mais le remplissage la monte moins (+1,94
  contre +2,41 °C) et la pré-infusion la baisse plus (−1,27 contre
  −0,54 °C), avec plus d'énergie au SSR (4,44 contre 3,87 kJ) : la NTC
  arrive à l'infusion plus basse d'un degré (90,72 contre 91,86 °C).
  L'infusion, plus courte de 6 s, laisse aussi moins de temps à la
  montée pompe en marche (93,80 contre 94,63 °C au maximum).

Bilan de cette infusion par rapport à l'attendu du 05/12 à 10 h 24 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Moulin | chiffre 27 ; 7,5 g en panier ; poids sortis notés si donnés | 27 ; **7,85 g de grains, 7,4 g sortis** après nettoyage du moulin |
| Préparation | WDT et puck screen comme à 10 h 24 | puck screen comme à 10 h 24 ; rien d'autre de signalé |
| Dose | 7,5 g ; ratio = poids final / dose | **7,4 g** ; ratio 2,83 |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,30 °C ; retour en 51,7 s ; porte-filtre en place 340,6 s, préparation 167,4 s ; balance perdue 4,0 s |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage | 0,0 g : atteint |
| Remplissage | fin vers 0,85 à 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml | 0,89 bar au passage (0,85 avant), 4,55 ml/s, 31,7 ml : atteint |
| Pré-infusion | 6 s à l'échéance, ≈ 9 à 13 ml, fin vers 2 à 2,8 bar | 6,15 s, 10,8 ml ; **2,94 bar** : pression au-dessus |
| Mouillage | première goutte vers 40 à 46 ml d'amont, entre −1 et +2 s du début de l'infusion ; marge de 10 à 16 ml | 41,8 ml ; −0,87 s ; marge 10,1 ml : atteint, en bas de plage |
| Montée | 8 bar vers +2,5 à +4 s ; pic sous 9,4 bar si le départ reste peu fermé | +3,01 s ; 9,05 bar : atteint |
| Régulation | pression seule ; 9,0 ± 0,1 bar, pompe à 41 à 48 % ; glissement de 5,4 à 5,8 ml/s | 8,97 ± 0,04 bar ; 45 à 47 % ; 5,38 ml/s : atteint |
| Résistance | 6,45 à 7,9 bar·s/g (7,81 aujourd'hui) | **5,38 bar·s/g : sous la plage** |
| Tenue | première fenêtre vers 8 ; perte sous 15 % | première fenêtre **5,64** ; 5,71 à 27,46 s → 5,12 ; **perte de 10 %** ; 9,12 / 9,12 s |
| Débit | 0,85 à 1,65 g/s depuis 8 bar | 1,64 g/s : atteint, en haut de plage |
| Arrêt | pression à l'arrêt ; gouttes de 0,9 à 1,6 g | 8,98 bar ; 1,4 g : atteint |
| Rendement | 19,5 à 19,8 g à l'arrêt ; 20,4 à 21,4 g au final | 19,5 g, 20,9 g : atteint |
| Arrivée | 18 g entre 15 et 19 s après le début de l'infusion | **11,3 s : plus tôt** |
| Chauffe | tasse entre +2 et +3,8 °C sur 90 °C ; NTC au début de l'infusion, maximum pompe en marche et énergie de la pré-infusion notés | +2,93 °C : atteint ; 90,72 °C ; 93,80 °C ; 4,47 / 4,44 kJ |
| Mesures | TDS et extraction | **pas de TDS** (tasse bue) |
| Tasse | au regard du 5/12 (très content) et du 02/12 à 14 h 00 (très bon) | **« north star »** |

**Décision** (David). **Fin de la série** en réglages plats. La prochaine
infusion se fera avec le **moteur de phases** décrit dans
[profils.md](profils.md), une fois implémenté et flashé, avec
`profiles/single-espresso.json` chargé par `coffeetool profile load`
(remplissage à 4,5 ml/s fini à 0,8 bar ; pré-infusion de 6 s à 2,8 ml/s
limitée à 2,75 bar ; montée en débit vers 9 ml/s limitée à 9 bar, finie à
8 bar ; infusion à 9 bar jusqu'à 20 g ; 90 °C, anticipation de 0,5 g).
Côté galette, rien ne change : MPB015, ViCafé, Philos 27, **7,5 g**, puck
screen dans le sens du 5/12. TDS si possible.

*Attendus estimés.* Les points de la machine suivent les plages du
niveau 1 de [profils.md](profils.md#validation) ; un point hors plage se
corrige d'abord dans le profil. La comparaison avec cette série est moins
directe : la pré-infusion passe d'un pourcentage fixe (1,76 ml/s en
moyenne aujourd'hui, débit qui baisse quand la pression monte) à un débit
tenu de 2,8 ml/s. Au même rapport volume–pression qu'aujourd'hui
(2,75 bar atteints après 10,4 ml de pré-infusion), 2,8 ml/s y arrivent en
≈ 3,7 s ; la phase se finit ensuite à 2,75 bar sous la limite, soit
≈ 2 s de plus sous pression qu'aujourd'hui (estimé). La limite de
2,75 bar n'aurait presque rien retiré aujourd'hui : la pression ne l'a
dépassée que les 0,5 dernière seconde (2,94 bar à la fin). Pour les deux
pistes de David, la goutte devrait donc tomber pendant la pré-infusion,
au moins aussi tôt qu'aujourd'hui, et la perte se lire au regard de la
série : 8 à 14 % pour les bonnes tasses, 20 à 26 % pour les moins bonnes.
La résistance du moulin revenu à sa rétention se lit au regard de 6,45 à
7,81 bar·s/g (5,38 aujourd'hui, moulin nettoyé).

**Prochaine infusion** : moteur de phases, `profiles/single-espresso.json`.

| Point | Attendu (prochaine infusion, MPB015, moteur de phases, `profiles/single-espresso.json` au commit à noter, puck screen 58 mm trous vers la douche, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | fichier et commit notés ; `profile diff` sans écart avec la machine ; version de l'écran notée |
| Moulin | chiffre 27 ; 7,5 g en panier ; grains et poids sortis notés si donnés (rétention après le nettoyage du 6/12) |
| Préparation | WDT et puck screen comme le 5/12 |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin entre 0,8 et 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | 6 s à l'échéance, 9 à 13 ml, fin entre 2 et 2,8 bar ; instant où la limite de 2,75 bar prend la main noté |
| Mouillage | première goutte pendant la pré-infusion (−0,87 s et 41,8 ml aujourd'hui) ; poids en tasse au début de l'infusion noté (0,9 g aujourd'hui) |
| Montée | 8 bar entre +2,5 et +4 s après la fin de la pré-infusion ; pic sous 9,5 bar |
| Régulation | 9,0 ± 0,1 bar, pompe entre 41 et 48 % |
| Résistance | au regard de 6,45 à 7,81 bar·s/g (série du 2 au 5/12) et de 5,38 aujourd'hui |
| Tenue | perte au regard de 8 à 14 % (bonnes tasses) et 20 à 26 % (moins bonnes) |
| Arrêt | 19,5 à 19,8 g à l'arrêt, 20,4 à 21,4 g au final ; gouttes de 0,9 à 1,6 g |
| Arrivée | 18 g entre 15 et 19 s après le début de l'infusion (11,3 s aujourd'hui, galette ouverte) |
| Chauffe | tasse entre +2 et +3,8 °C sur 90 °C ; NTC au début de l'infusion et énergie de la pré-infusion notées |
| Mesures | TDS et extraction si possible |
| Tasse | au regard d'aujourd'hui (north star) et du 5/12 (très content) |

### 6 décembre, 13 h 16 — `261206-131824`

**Contexte.** Première infusion avec le **moteur de phases** : écran et
sensors **1.1.0**, profil `profiles/single-espresso.json` @ `d44c9c7`. Le
profil de l'en-tête de la capture est identique au fichier. `profile diff`
n'a pas pu être lancé à l'analyse (machine injoignable). Profil :
remplissage à 4,5 ml/s fini à 0,8 bar (10 s au plus) ; pré-infusion de 6 s
à 2,8 ml/s limitée à 2,75 bar ; montée en débit de 2,8 à 9 ml/s en 2,5 s,
limitée à 9 bar, finie à 8 bar ; infusion à 9 bar limitée à 9 ml/s jusqu'à
20 g ; 90 °C, anticipation de 0,5 g ; précharge de 8 s. MPB015, ViCafé,
Philos 27, **7,5 g de mouture**, **sans puck screen** (oublié, signalé par
David après coup ; posé du 4/12 à 14 h 15 au 6/12 à 9 h 28). Deuxième
café après le nettoyage du moulin du 6/12. **TDS 7,54 %** (indice 1,34640,
prisme 23,7 °C, échantillon 25,1 °C), **extraction 20,9 %** (7,54 % ×
20,8 g / 7,5 g).

**Observé par David.** **Très bonne infusion au goût, très satisfait.**
« Il semble que le profil ait fonctionné. » Rien d'autre de signalé.

**Définitions avec la capture v4.** Pour les captures v4, « début de
l'infusion » est le début de la phase `brew` (24,06 s), et non plus la fin
de la pré-infusion comme dans les entrées précédentes : la montée (phase
`ramp`, 3,24 s) est maintenant une phase à part. Le script donne aussi les
temps **depuis la fin de la pré-infusion** (20,82 s), comparables aux
entrées précédentes. Il cherche le seuil de 8 bar, la pression maximale et
le temps à ≥ 8 bar dès la montée, et borne le Δ NTC de la pré-infusion à sa
fin. C'est ce qui est repris ici.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,09 s | — | 0,44 → 0,49 bar |
| Remplissage | 8,09 s | 6,71 s | 29,7 ml (4,43 ml/s) | 0,49 → 0,85 bar |
| Pré-infusion | 14,80 s | 6,02 s, à l'échéance | **13,3 ml (2,20 ml/s)** | 0,85 → **2,28 bar** |
| Montée | 20,82 s | 3,24 s, à 8 bar | 10,0 ml (3,10 ml/s) | 2,28 → 8,37 bar |
| Infusion | 24,06 s | 11,87 s, au poids (anticipation) | 17,3 ml (1,45 ml/s) | 8,37 → 9,00 bar (9,04 max) |

- **Départ** : 0,0 g au début de la capture, −0,1 g sur la précharge, 0,0 g
  à la fin du remplissage.
- **Remplissage** : commande à **40 % dès le départ**, 39 à 40 % ensuite.
  Débit Digmesa entre 4,4 et 4,8 ml/s (4,79 ml/s au plus, à 9,49 s). Fin
  sur `pressure >= 0.8` : 0,81 puis 0,82 bar, passage à 0,85 bar. Phase de
  6,71 s, 29,7 ml (31,7 ml à 9 h 28).
- **Pré-infusion** : commande à **19 %** au premier échantillon (au lieu
  de ≈ 25 %), parce que le Digmesa lit encore 4,37 ml/s, le débit du
  remplissage. Elle remonte à 26 % en 1,3 s, puis à **29 %** en fin de
  phase. **Le débit ne rejoint pas la consigne** : 2,1 à 2,25 ml/s à partir
  de 16,8 s pour 2,8 ml/s demandés, 2,20 ml/s en moyenne (1,76 ml/s à 25 %
  fixes à 9 h 28). `pressure_limit` prend la main **à 2,00 bar** (20,06 s,
  +5,26 s dans la phase ; un seul échantillon avant, à 1,74 bar, à
  19,36 s). La commande reste alors à 29 %. Fin à l'échéance à **2,28 bar**
  (2,94 bar à 9 h 28), **sans dépasser la limite**. Volume de **13,3 ml**
  (10,8 ml à 9 h 28), 0,0 g en tasse à la fin (0,9 g à 9 h 28). Volume
  d'amont à la fin de la pré-infusion : 43,0 ml (42,5 ml à 9 h 28).
- **Première goutte (0,3 g) à 21,55 s**, **+0,74 s dans la montée**
  (−2,50 s avant la phase infusion), **à 2,85 bar**, **45,0 ml** d'amont
  (41,8 ml à 9 h 28, 41,0 ml le 5/12). Marge de remplissage de **15,3 ml**
  (45,0 − 29,7). La table des repères donne 21,27 s et 43,8 ml : elle ne lit
  pas le poids de la même façon. Le journal suit le bloc « mesures du
  journal ».
- **Montée** : la consigne de débit part de 2,8 ml/s. La commande monte
  de 30 % à **52 % au plus**, sans jamais atteindre le plafond de 60 %. Dès
  0,3 g en tasse (21,27 s), la mesure de débit passe à la tasse
  (`cup_flow`, 1,61 s au total). `pressure_limit` prend la main à
  **5,47 bar** (22,69 s), et la commande redescend de 52 à 46–47 %.
  **8 bar à 23,94 s, +3,12 s** après la fin de la pré-infusion (+3,01 s à
  9 h 28, +3,02 s le 5/12), **2,9 g en tasse**. Phase finie à 8,37 bar
  (+3,24 s), sur deux mesures au-dessus de 8 bar.
- **Infusion** : **8,98 ± 0,03 bar**, pompe à **44 à 46 %**, pic de
  **9,04 bar à 28,16 s**. Régulation au script : pression 9,4 s, débit en
  tasse 1,2 s. Ces 11 échantillons `cup_flow` ont un débit en tasse de 1,1
  à 1,75 g/s et la même commande que leurs voisins : la limite de 9 ml/s
  n'agit pas.
- **Résistance de 6,33 bar·s/g** (même valeur ramenée à 7,5 g), de 26,07 à
  35,74 s, à 8,98 ± 0,03 bar : 1,42 g/s, 1,45 ml/s au Digmesa, 1 145 tr/min,
  6,83 ml/s refoulés, glissement de 5,38 ml/s.
- **Tenue de la galette** : **6,67 bar·s/g** en première fenêtre, maximum
  de **6,81 à 27,95 s**, **6,08** en dernière fenêtre ; **perte de 11 %**.
  À 8,98 bar, le débit passe de ≈ 1,35 à ≈ 1,48 g/s, **+10 %**.
- **Depuis 8 bar** : **11,99 s, 1,40 g/s** en tasse, 1,47 ml/s en amont ;
  11,99 s à ≥ 8 bar. De la fin de la pré-infusion à l'arrêt, ancienne durée
  de la phase « infusion » : **15,11 s** (12,13 s à 9 h 28, 18,30 s le
  5/12).
- **19,6 g à l'arrêt de la pompe** (35,93 s, `weight >= 20 (anticipation)`).
  **20,8 g en poids final**, **1,1 g de gouttes**. **Ratio 2,77.**
- Arrivée en tasse, depuis la fin de la pré-infusion (depuis la phase
  infusion : −1,62, 1,64, 5,32 et 10,87 s) :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **06/12 13 h 16, moteur de phases 1.1.0** | 1,6 s | 4,9 s | 8,6 s | **14,1 s** |
  | 06/12 9 h 28, moulin nettoyé, 7,4 g | 0,0 s | 3,4 s | 6,5 s | 11,3 s |
  | 05/12 10 h 24, puck screen retourné | 1,6 s | 5,8 s | 10,3 s | 17,1 s |
  | 03/12 13 h 38, 6 s | 2,8 s | 7,2 s | 11,7 s | 18,2 s |
  | 20/11 7 h 47, Philos 32 (north star) | 3,7 s | 7,0 s | 10,8 s | 16,2 s |

**Thermique.** NTC à 90,06 °C au départ, +1,94 °C pendant le remplissage,
−0,26 °C pendant la pré-infusion, **91,76 °C à la fin de la pré-infusion**
(90,72 °C à 9 h 28, 91,86 °C le 5/12), +0,73 °C pendant la montée,
92,48 °C au début de la phase infusion. Pompe en marche,
90,07 à **92,85 °C** (93,80 et 94,63 °C aux deux précédentes) ; 91,27 °C à
l'arrêt (92,86 et 92,79 °C). **Tasse : 92,21 °C, +2,21 °C sur la consigne de
90 °C** (+2,93 et +3,78 °C). Énergie, commande / SSR : précharge 8,41 /
8,20 kJ, remplissage 7,25 / 7,21 kJ, **pré-infusion 4,70 / 4,33 kJ**,
montée 0,07 / 0,06 kJ, infusion 0 / 0 kJ.

**Routine** : guide ouvert à 87,56 °C ; rinçage de 5,0 s, 30,1 ml,
34,5 g, pression maximale 0,38 bar. **Retour à la consigne en 129,3 s**
(51,7 s à 9 h 28), minimum de 82,2 °C. Porte-filtre en place
**1 123,4 s** après la consigne ; préparation de 115,6 s. Tasse de
117,7 g. Pas de perte de balance.

**Points de la première infusion en 1.1.0** (liste de
[profils.md](profils.md#points-à-vérifier-lors-de-la-première-infusion),
lus dans la capture ; ce que David n'a pas signalé à l'écran s'est passé
comme prévu) :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Version | 1.1.0 écran et capteurs | 1.1.0 / 1.1.0 |
| Profil | la machine porte le fichier | profil de la capture = fichier @ `d44c9c7` ; `diff` non lancé |
| Remplissage | ≈ 40 % d'emblée, 4,3 à 4,6 ml/s, fin à ≥ 0,8 bar tenu, jamais la première seconde | 40 % ; 4,43 ml/s ; fin à 6,71 s sur 0,81 et 0,82 bar : atteint |
| Pré-infusion | ≈ 25 % au départ ; prise de main de la limite et pic ≤ 3,05 bar ; 9 à 13 ml | **19 %** au départ ; limite à **2,00 bar** ; pic 2,28 bar ; **13,3 ml** : volume juste au-dessus ; **débit tenu à 2,1–2,25 ml/s, pas 2,8** |
| Montée | commande au plafond de 60 % jusque vers 7 bar ; 8 bar entre +2,5 et +4 s ; pic sous 9,5 bar | **52 % au plus**, `cup_flow` dès 0,3 g, limite dès 5,47 bar ; +3,12 s ; 9,04 bar : délai et pic atteints, plafond jamais atteint |
| Infusion | 9,0 ± 0,1 bar, 41 à 48 %, limite de 9 ml/s jamais en main | 8,98 ± 0,03 bar, 44 à 46 % ; **1,2 s marquée `cup_flow`** à commande égale |
| Arrêt | au poids cible − anticipation (19,5 g) ; final 20,4 à 21,4 g | 19,6 g, `weight >= 20 (anticipation)` ; 20,8 g : atteint |
| Capture | v4, profil dans l'en-tête, `phase_index` 0 à 3, null en précharge et en gouttes | atteint |
| Rapport | fins `pressure >= 0.8`, `durée 6.0 s`, `pressure >= 8`, `weight >= 20 (anticipation)` | atteint |
| Chauffe | pas plus d'écart qu'au 4 au 6/12 | +2,21 °C, le plus faible depuis le 2/12 : atteint |
| Outils | `coffeetool tds` lit la capture v4 | atteint (TDS ci-dessus) |

**Lecture.**

- *Le moteur tient les points de la machine, mesuré.* Remplissage, montée,
  régulation et arrêt sont dans les plages du niveau 1. La pré-infusion
  dépasse de 0,3 ml la plage de 9 à 13 ml, ce que
  [profils.md](profils.md#nos-deux-profils-convertis) prévoyait à 2,8 ml/s.
  La montée prend le même temps qu'en réglages plats (+3,12 s contre
  +3,01 s).
- *La boucle de débit Digmesa ne rejoint pas 2,8 ml/s sous pression,
  mesuré ; cause estimée.* Pendant 4 s, l'écart vaut −0,6 ml/s. La pression
  monte de 1 à 2,3 bar et la pompe perd de la vitesse. L'intégrale de 2 s
  ne fait monter la commande que d'environ 0,8 %/s (26 → 29 % en 3,5 s).
  L'anticipation a été calée sous 1 bar (0,112 ml/s par %). Le départ à
  19 % vient du Digmesa, qui lit encore le débit du remplissage : la garde
  d'une seconde ne vaut qu'au démarrage depuis l'arrêt. La pré-infusion
  livrée est donc à mi-chemin entre l'ancienne (1,76 ml/s) et le profil
  (2,8 ml/s).
- *Point ouvert de l'intégrale de la limite, mesuré.* Aucun des deux
  critères de [profils.md](profils.md#pendant-linfusion) n'est rempli.
  Pas de dépassement en pré-infusion (2,28 bar pour une limite de
  2,75 bar), et les 8 bar arrivent avant +4 s. Le plafond de 60 % n'a jamais
  été atteint en montée : le passage au débit en tasse à 0,3 g, puis la
  limite à 5,47 bar, ont tenu la commande à 52 % au plus. La bande prévue
  ((52 − 15) / 6 ≈ 6,2 bar sous les 9 bar) le permet. En pré-infusion, la
  limite prend la main 0,75 bar sous sa valeur et fige la commande à 29 %,
  alors que le débit est encore sous la consigne. C'est la bande qui
  retient la pompe, sans effet mesurable sur la montée.
- *Marque `cup_flow` en infusion, estimé.* Avec 1,1 à 1,75 g/s pour une
  limite de 9 ml/s et une commande égale aux échantillons voisins, il
  s'agit sans doute d'une égalité dans le choix du minimum : l'intégrale de
  la limite suit la commande appliquée, et la régulation affichée bascule.
  Cela n'agit pas sur la pompe, mais fausse la durée de « régulation en
  pression » du rapport (9,4 s).
- *Mouillage plus tardif, mesuré ; cause probable l'absence du puck
  screen, estimée.* Volume d'amont à la fin de la pré-infusion presque égal
  à celui de 9 h 28 (43,0 contre 42,5 ml), mais avec une pression plus basse
  (2,28 contre 2,94 bar) et une goutte à 45,0 ml au lieu de 41,8 ml. Le
  débit de pré-infusion était plus haut, mais le volume total est le même :
  le débit n'explique pas l'écart. Sans puck screen, l'espace libre
  au-dessus de la galette est plus grand. Les infusions sans disque du 2 et
  du 3/12 gouttaient à 43,4 à 46,2 ml et finissaient la pré-infusion vers
  1,8 à 2,1 bar ; avec le disque, 41,0 et 41,8 ml pour 2,74 et 2,94 bar.
  L'infusion du jour retombe dans la plage sans disque, ce qui va avec
  l'estimation du 5/12 : le disque occupe une partie de l'espace libre.
- *Deux changements à la fois.* Firmware et profil d'un côté, puck screen
  absent de l'autre. Le mouillage (goutte en volume, pression de fin de
  pré-infusion) suit le disque ; la commande, la régulation et les débits
  tenus suivent le moteur. La résistance et la perte ne se séparent pas :
  rien ne dit si l'une ou l'autre tient au disque, au profil ou au moulin.
- *Résistance revenue vers la série, mesuré.* 6,33 bar·s/g, entre le
  premier café après le nettoyage (5,38) et la série du 2 au 5/12 (6,45 à
  7,81). Cela va avec un moulin qui reprend sa rétention, mais un seul point
  ne l'établit pas, et le profil a aussi changé.
- *Pistes de David, mesuré.* Ajout au tableau du 6/12 à 9 h 28 :

  | Infusion | Pré-infusion | Goutte | 1 g en tasse | Résistance | Perte | Goût |
  | --- | --- | ---: | ---: | ---: | ---: | --- |
  | **06/12 13 h 16** | profil, 6 s à 2,8 ml/s (2,20 tenus), sans puck screen | **+0,74 s** | 1,62 s | 6,33 | **11 %** | **très bonne, très satisfait** |

  *Perte* : les cinq infusions à 14 % ou moins sont maintenant quatre
  bonnes tasses sur cinq (exception : le 4/12 à 9 h 43), et les trois à
  20 % ou plus sont moins bonnes. *Mouillage* : la goutte tombe juste après
  la fin de la pré-infusion, comme le 5/12 (+0,56 s), avec une perte faible.
  Le lien « goutte avant ou juste après la montée → perte faible » tient
  sur quatre infusions sur quatre ; il n'est pas établi. *Puck screen* :
  deuxième perte faible sans disque (9 % le 4/12 à 9 h 43, 11 % ici) ; le
  disque n'est pas nécessaire à une perte faible.
- *Extraction, mesuré.* 20,9 %, en bas de la plage du Philos (20,9 à
  22,4 %, du 19 au 24/11), près de la north star du 20/11 (21,1 %). C'est le
  premier TDS depuis le passage à la MPB015.
- *Chauffe, mesuré ; cause probable estimée.* +2,21 °C, la tasse la moins
  chaude depuis le 2/12. NTC à la fin de la pré-infusion comparable au 5/12
  (91,76 contre 91,86 °C), mais maximum pompe en marche plus bas (92,85
  contre 94,63 °C) pour une infusion plus courte de 3 s (15,11 contre
  18,30 s). Plus d'énergie en pré-infusion (4,33 kJ au SSR, 3,87 à 4,44 kJ
  aux deux précédentes), pour 2,5 ml de plus pompés.

Bilan de cette infusion par rapport à l'attendu du 06/12 à 9 h 28 :

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | fichier et commit notés ; `profile diff` sans écart ; version de l'écran notée | `profiles/single-espresso.json` @ `d44c9c7`, identique dans la capture ; **`diff` non lancé** (machine injoignable) ; 1.1.0 |
| Moulin | chiffre 27 ; 7,5 g ; grains et poids sortis notés si donnés | 27 ; 7,5 g ; grains non donnés |
| Préparation | WDT et puck screen comme le 5/12 | **puck screen oublié** |
| Dose | 7,5 g ; ratio | 7,5 g ; ratio 2,77 |
| Routine | NTC à l'ouverture, retour à la consigne, durée sur le groupe | 87,56 °C ; 129,3 s ; 1 123,4 s, préparation 115,6 s |
| Départ | ±0,3 g | −0,1 à 0,0 g : atteint |
| Remplissage | fin entre 0,8 et 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml | 0,82 / 0,85 bar, 4,43 ml/s, 29,7 ml : atteint |
| Pré-infusion | 6 s à l'échéance, 9 à 13 ml, fin entre 2 et 2,8 bar ; prise de main de la limite notée | 6,02 s ; **13,3 ml** ; 2,28 bar ; limite à 20,06 s, 2,00 bar : volume juste au-dessus |
| Mouillage | goutte pendant la pré-infusion ; poids en tasse au début de l'infusion | **+0,74 s dans la montée**, 45,0 ml : **non atteint** ; 0,0 g à la fin de la pré-infusion, 3,0 g au début de la phase infusion |
| Montée | 8 bar entre +2,5 et +4 s ; pic sous 9,5 bar | +3,12 s ; 9,04 bar : atteint |
| Régulation | 9,0 ± 0,1 bar, pompe entre 41 et 48 % | 8,98 ± 0,03 bar ; 44 à 46 % : atteint |
| Résistance | au regard de 6,45 à 7,81 et de 5,38 | 6,33 bar·s/g, entre les deux |
| Tenue | perte au regard de 8 à 14 % et 20 à 26 % | **11 %**, avec les bonnes tasses |
| Arrêt | 19,5 à 19,8 g ; 20,4 à 21,4 g ; gouttes de 0,9 à 1,6 g | 19,6 g ; 20,8 g ; 1,1 g : atteint |
| Arrivée | 18 g entre 15 et 19 s après le début de l'infusion | **14,11 s** depuis la fin de la pré-infusion (10,87 s depuis la phase infusion) : un peu tôt |
| Chauffe | tasse entre +2 et +3,8 °C ; NTC au début de l'infusion, énergie de la pré-infusion | +2,21 °C : atteint ; 91,76 °C à la fin de la pré-infusion ; 4,70 / 4,33 kJ |
| Mesures | TDS et extraction | **7,54 %, 20,9 %** |
| Tasse | au regard de la north star et du 5/12 | **très bonne, très satisfait** |

**Décision** (David). **Firmware 1.1.1**, le reste inchangé : profil
`profiles/single-espresso.json` @ `d44c9c7` (vérifié par `profile diff`
après le flash), MPB015, ViCafé, Philos 27, 7,5 g, **sans puck screen**
(comme à cette infusion), TDS après l'infusion. 1.1.1 change la boucle de
débit du Digmesa : anticipation corrigée de la fuite de la pompe (0,4 ml/s
par bar), intégrale de 1 s, mesure ignorée la première seconde de chaque
phase ; et l'égalité des deux boucles laisse la main à la consigne
([profils.md](profils.md#régulation)).

*Attendus estimés.* Un seul changement face à cette infusion, le firmware :
la galette et la préparation sont les mêmes. À l'entrée en pré-infusion, la
commande part vers 28 % (2,8 ml/s plus la fuite à ≈ 0,85 bar, sur
l'intégrale du remplissage proche de 0) au lieu de 19 %. Le débit tenu se
rapproche de 2,8 ml/s ; au simulateur, la limite de pression prend la main
bien avant 2,75 bar dès que la pression monte, ce qui le borne : le gain se
lit sur le débit avant cette prise de main et sur l'instant où elle arrive.
Plus de débit en pré-infusion donne plus de volume (13,3 ml aujourd'hui,
au-dessus de la plage de 9 à 13 ml) et une goutte plus tôt dans le temps,
au même volume d'amont (vers 45 ml sans disque). Montée, régulation et
arrêt ne changent pas. Plus d'échantillon `cup_flow` dans la phase
infusion.

**Prochaine infusion** : 1.1.1, même profil, sans puck screen, avec TDS.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.1.1, `profiles/single-espresso.json` @ `d44c9c7`, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | version 1.1.1 notée ; profil de la capture identique au fichier |
| Moulin | chiffre 27 ; 7,5 g en panier ; grains et poids sortis notés si donnés |
| Préparation | WDT, sans puck screen |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | fin entre 0,8 et 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | commande vers 28 % au premier échantillon (19 % aujourd'hui) ; débit Digmesa à 2,8 ± 0,3 ml/s de +1,5 s jusqu'à la prise de main de la limite ; pression et instant de cette prise de main notés (2,00 bar à +5,26 s aujourd'hui) ; 6 s à l'échéance ; volume noté au regard de 9 à 13 ml (13,3 ml aujourd'hui) ; fin sous 3,05 bar |
| Mouillage | goutte vers 43 à 47 ml d'amont ; instant depuis la fin de la pré-infusion noté (+0,74 s aujourd'hui) |
| Montée | 8 bar entre +2,5 et +4 s après la fin de la pré-infusion ; pic sous 9,5 bar |
| Régulation | 9,0 ± 0,1 bar, pompe entre 41 et 48 % ; **aucun échantillon `cup_flow`** en phase infusion |
| Résistance | au regard de 6,33 aujourd'hui et de 7,42 à 7,78 (sans disque, 3/12) |
| Tenue | perte au regard de 8 à 14 % (bonnes tasses) et 20 à 26 % (moins bonnes) ; 11 % aujourd'hui |
| Arrêt | 19,5 à 19,8 g à l'arrêt, 20,4 à 21,4 g au final ; gouttes de 0,9 à 1,6 g |
| Arrivée | 18 g entre 14 et 19 s depuis la fin de la pré-infusion (14,11 s aujourd'hui) |
| Chauffe | tasse entre +2 et +3,8 °C sur 90 °C ; NTC à la fin de la pré-infusion et énergie de la pré-infusion notées |
| Mesures | TDS et extraction |
| Tasse | au regard d'aujourd'hui (très bonne, très satisfait) et de la north star |

**Décision révisée** (David, 7/12). **Profil `profiles/dark-chocolate.json`
@ `f0a8d87`**, écran et sensors **1.2.1**, le reste inchangé : MPB015,
ViCafé, Philos 27, 7,5 g, sans puck screen, TDS après l'infusion. David veut
tester l'effet d'une **phase arrière à plus faible pression**. Le profil
vient de paniers de 58 mm à très peu de headspace : David a passé son
remplissage de 2,2 ml/s pendant 5 s à **4 ml/s pendant 10 s**, pour le
headspace du LM1, sans toucher au reste. Profil : remplissage à 4 ml/s
limité à 3 bar, fini à 1 g en tasse (10 s au plus) ; **pas de
pré-infusion** ; montée **à la pression**, 8,8 bar sans rampe, limitée à
5 ml/s, finie à **8 g** en tasse (30 s au plus) ; infusion **de 8,8 à
5,5 bar** en 6 s, linéaire, limitée à 3 ml/s, arrêt à 20 g (30 s au plus) ;
90 °C, anticipation de 0,5 g. Chargé avec `profile load`, relu identique au
fichier. 1.2.1 est 1.1.1 plus le mode vapeur, qui ne touche pas aux phases
d'infusion : la boucle de débit du Digmesa est celle de 1.1.1.

*Changements groupés.* Face au 6/12 à 13 h 16, le firmware (boucle de débit
de 1.1.1) et quatre points du profil changent à la fois : remplissage,
pré-infusion supprimée, montée à la pression jusqu'à 8 g, déclin. Aucune
mesure ne sépare l'effet de la phase arrière de celui du début : la tasse
juge le profil entier. Seule la boucle de débit se lit à part, sur le
débit du remplissage.

*Attendus estimés.* Au remplissage de single-espresso, 0,8 bar arrive vers
30 ml et la goutte vers 45 ml d'amont. À 4 ml/s, la phase apporte au plus
40 ml : la pression passe 0,8 bar vers 7,5 s, puis monte vers 2 à 3 bar
avant l'échéance ; la limite de 3 bar peut prendre la main dans la dernière
seconde. La goutte ne vient pas avant l'échéance : fin à 10 s. La montée
mouille la fin de la galette à 5 ml/s au plus, avec la goutte dans ses
premières secondes. À la résistance du 6/12 (6,33 bar·s/g), 8,8 bar
donnent ≈ 1,4 g/s : 8 g vers 6 à 9 s après le début de la montée. Le
déclin, à 7,15 bar en moyenne, apporte ≈ 6 à 7 g : fin vers 14 à 15 g, puis
≈ 0,85 g/s à 5,5 bar jusqu'à 19,5 g, soit une phase infusion de 9 à 14 s.
Moins de débit à l'arrêt, donc moins de gouttes. La limite de 3 ml/s ne
devrait pas agir (≈ 1,45 ml/s d'amont à 9 bar le 6/12).

*Mesures du script.* La résistance au plateau et la tenue partent du début
de la phase `brew`, ici le déclin : la pression y baisse par construction,
elles ne se comparent pas aux entrées précédentes. Sans pré-infusion, les
temps « depuis la fin de la pré-infusion » ne se comparent pas non plus.

**Prochaine infusion** : `profiles/dark-chocolate.json` @ `f0a8d87`, 1.2.1,
sans puck screen, avec TDS.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | version 1.2.1 notée ; profil de la capture identique au fichier |
| Moulin | chiffre 27 ; 7,5 g en panier ; grains et poids sortis notés si donnés |
| Préparation | WDT, sans puck screen |
| Dose | 7,5 g ; ratio = poids final / dose |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Départ | ±0,3 g au début de la capture et jusqu'à la fin du remplissage |
| Remplissage | 4,0 ± 0,3 ml/s au Digmesa jusqu'à la prise de main de la limite, si elle vient ; fin à l'échéance de 10 s, 37 à 41 ml ; pression de fin entre 1,5 et 3,05 bar ; instant du passage à 0,8 bar noté |
| Mouillage | goutte vers 43 à 47 ml d'amont, dans les 3 premières secondes de la montée |
| Montée | 8 bar entre +2 et +4 s ; pic sous 9,5 bar (consigne en échelon) ; 8,8 ± 0,1 bar ensuite ; fin à 8 g entre 6 et 9 s ; débit en tasse à 8,8 bar noté (≈ 1,4 g/s le 6/12 à 9 bar) |
| Déclin | pression qui suit la consigne de 8,8 à 5,5 bar en 6 s, à ± 0,2 bar ; poids à la fin du déclin vers 14 à 15 g ; limite de 3 ml/s jamais en main |
| Infusion à 5,5 bar | 5,5 ± 0,1 bar ; débit en tasse vers 0,7 à 1,0 g/s, noté ; durée de la phase infusion de 9 à 14 s |
| Arrêt | 19,5 g à l'arrêt, `weight >= 20 (anticipation)` ; gouttes sous 1,1 g ; final 20,0 à 20,6 g |
| Durée | du début du remplissage à l'arrêt, au regard de 27,8 s le 6/12 |
| Chauffe | tasse entre +1,5 et +3,8 °C sur 90 °C ; NTC à la fin du remplissage et énergie du remplissage notées |
| Mesures | TDS et extraction, au regard de 7,54 % et 20,9 % le 6/12 |
| Tasse | au regard du 6/12 (très bonne) et de la north star ; ce que change la fin à basse pression, selon David |

### 7 décembre, 9 h 46 — `261207-094912`

**Contexte.** Première infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. Écran et sensors **1.2.1**. MPB015, ViCafé,
Philos 27, **7,5 g de mouture**, sans puck screen. **TDS 7,65 %** (indice
1,34658, prisme 24,1 °C, échantillon 24,0 °C), **extraction 20,5 %**
(7,65 % × 20,1 g / 7,5 g). Humidité : salon 48 % (point de rosée
10,8 °C), extérieur 90 % (point de rosée −0,4 °C).

**Observé par David.** « Excellent café, l'amertume a complètement
disparu, de loin le meilleur goût. La rampe descendante semble être
utile. »

**Définitions.** Sans phase de pré-infusion, le script prend la fin du
remplissage (début de la montée, 18,07 s) pour « fin de la pré-infusion ».
Le seuil par défaut d'une capture v4 suit la consigne de la phase `brew`
(5,5 − 1 = 4,5 bar) : le seuil de 8 bar vient de
`--target-pressure-bar 9`, qui ne change que ce seuil. Résistance au
plateau et tenue partent du début du déclin, sur une pression qui baisse
par construction : elles ne se comparent pas aux entrées précédentes.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,57 → 0,78 bar |
| Remplissage (Soft Soak) | 8,02 s | 10,05 s | 38,6 ml (3,83 ml/s) | 0,78 → 2,35 bar |
| Montée (Cocoa Peak) | 18,07 s | 8,88 s | 14,1 ml (1,58 ml/s) | 2,35 → 8,73 bar |
| Infusion (Lever Decline) | 26,95 s | 9,40 s | 10,4 ml (1,11 ml/s) | 8,73 → 5,44 bar |

- **Remplissage** fini à l'échéance de 10 s (`durée 10.0 s`), à 2,27 bar,
  sans poids en tasse.
- **Goutte** à 19,65 s, **+1,58 s** dans la montée, à **43,8 ml** d'amont
  et 5,66 bar.
- **8 bar à 21,27 s, +3,20 s** après le début de la montée, 1,8 g en tasse.
  Pression maximale **8,73 bar** à 27,01 s : la consigne de 8,8 bar n'est
  pas atteinte. Montée finie à 8 g (`weight >= 8`), à 8,70 bar et
  1,27 g/s en tasse (dernier échantillon, lecture du rapport).
- **Infusion** : déclin de 8,73 à 5,44 bar, pompe à 33–39 % sur le
  plateau du script. Régulation au script : pression 5,8 s, **débit en
  tasse 2,6 s**, alors que le débit reste loin de la limite de 3 ml/s
  (1,11 ml/s au Digmesa).
- **Galette sur le déclin** (script, plateau de 28,97 à 36,24 s,
  6,32 ± 0,85 bar, 1,20 g/s) : **5,29 bar·s/g** ; fenêtres de 2 s de
  **6,17** (29,99 s) à **4,62 bar·s/g** en fin, soit ≈ 1,17 g/s à
  5,4 bar. Le débit en tasse ne baisse presque pas avec la pression.
- Temps à ≥ 8 bar : 7,70 s. Depuis 8 bar : 15,09 s, 1,17 g/s en tasse,
  1,12 ml/s d'amont.
- **19,5 g à l'arrêt** (36,35 s, `weight >= 20 (anticipation)`),
  **20,1 g en poids final**, **0,5 g de gouttes** (1,1 g le 6/12).
  **Ratio 2,67.** Du début du remplissage à l'arrêt : 28,33 s (27,84 s le
  6/12).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **07/12 9 h 46, Dark Chocolate** | 2,4 s | 6,4 s | 10,4 s | **17,0 s** |
  | 06/12 13 h 16, single espresso (depuis la fin de la pré-infusion) | 1,6 s | 4,9 s | 8,6 s | 14,1 s |

**Thermique.** NTC à 89,96 °C au départ, **+4,15 °C pendant le
remplissage** de 10 s (+1,94 °C en 6,71 s le 6/12), 92,41 °C à sa fin,
+1,67 °C pendant la montée, 94,09 °C au début de l'infusion. Pompe en
marche, 89,93 à **94,41 °C** (92,85 °C le 6/12) ; 92,83 °C à l'arrêt.
**Tasse : 93,69 °C, +3,69 °C sur la consigne** (+2,21 °C le 6/12).

**Routine** : guide ouvert à 90,06 °C ; rinçage de 5,1 s, 30,5 ml,
25,3 g. Minimum de 84,6 °C. Porte-filtre en place **1 318,3 s** après la
consigne ; préparation de 201,1 s. Tasse de 115,9 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture = fichier | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` : atteint |
| Moulin, dose | 27, 7,5 g | 7,5 g ; ratio 2,67 |
| Préparation | WDT, sans puck screen | rien de signalé : comme prévu |
| Remplissage | 4,0 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 1,5 à 3,05 bar ; passage à 0,8 bar noté | 3,83 ml/s ; 10,05 s, 38,6 ml, 2,27 bar : atteint ; 0,78 bar dès le début du remplissage, passage non lisible |
| Mouillage | goutte à 43 à 47 ml, dans les 3 premières secondes de la montée | 43,8 ml, +1,58 s : atteint |
| Montée | 8 bar entre +2 et +4 s ; pic sous 9,5 bar ; 8,8 ± 0,1 bar ; 8 g entre 6 et 9 s ; débit à 8,8 bar | +3,20 s, 8,73 bar : atteint ; **8,8 bar jamais atteint** ; 8 g à 8,88 s : atteint ; 1,27 g/s à 8,70 bar |
| Déclin | suit la consigne à ± 0,2 bar ; 14 à 15 g à sa fin ; limite de 3 ml/s jamais en main | non lu au rapport ; poids à la fin du déclin non lu ; **2,6 s marquées débit en tasse** à 1,1–1,3 g/s |
| Infusion à 5,5 bar | 5,5 ± 0,1 bar ; 0,7 à 1,0 g/s ; phase de 9 à 14 s | 5,43–5,44 bar en fin ; **≈ 1,17 g/s** (4,62 bar·s/g) : au-dessus ; 9,40 s : atteint |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g | 19,5 g ; 0,5 g ; 20,1 g : atteint |
| Durée | au regard de 27,8 s | 28,33 s |
| Chauffe | tasse entre +1,5 et +3,8 °C ; NTC à la fin du remplissage et énergie notées | +3,69 °C : atteint, haut de plage ; 92,41 °C ; énergie non relevée |
| Mesures | au regard de 7,54 % et 20,9 % | 7,65 %, 20,5 % |
| Tasse | au regard du 6/12 et de la north star | **meilleur goût de la série, amertume disparue** |

**Lecture.**

- *Le profil se déroule comme estimé, mesuré.* Remplissage, goutte, 8 bar,
  sortie à 8 g, durée de la phase infusion, arrêt et gouttes tombent dans
  les plages ; la durée totale est celle du 6/12 à 0,5 s près.
- *La galette perd de la résistance avec la pression, mesuré.* De 6,17 à
  4,62 bar·s/g sur le déclin : à 5,4 bar, le débit en tasse reste à
  ≈ 1,17 g/s au lieu des 0,85 g/s estimés à résistance constante. Le
  déclin baisse la pression bien plus que le débit. Cause (moins de
  compaction à basse pression, ou galette qui s'ouvre) : hypothèse non
  testée, rien ne sépare les deux sur une infusion.
- *Extraction semblable, goût différent, mesuré.* 20,5 % contre 20,9 %,
  TDS 7,65 % contre 7,54 %. La différence de goût ne vient pas de la
  quantité extraite ; elle vient de ce qui est extrait, et rien ne mesure
  ici quoi.
- *Rien ne sépare la phase arrière du reste.* Face au 6/12, changent :
  remplissage lent sans pré-infusion, montée à la pression jusqu'à 8 g,
  déclin, et une **tasse plus chaude de 1,5 °C** (+3,69 contre +2,21 °C,
  mesuré ; remplissage plus long, +4,15 °C). Une tasse plus chaude
  extrait d'ordinaire plus d'amertume : la température seule n'explique
  pas sa disparition (hypothèse). L'attribution au déclin est celle de
  David ; une infusion seule ne la sépare pas non plus de la variance
  (au chiffre 27, résistance de 5 à 10,5 bar·s/g à deux écarts-types sur
  la série du 1/12).
- *Boucle de pression en montée, mesuré.* La consigne en échelon de
  8,8 bar n'est jamais atteinte (8,73 bar au plus), sans que la limite de
  5 ml/s agisse (1,58 ml/s en moyenne). Écart de 0,07 bar, sans effet
  attendu sur la tasse.
- *Marquage « débit en tasse », mesuré.* 2,6 s de la phase infusion sont
  marquées `cup_flow` à 1,1–1,3 g/s, loin de la limite de 3 ml/s : même
  marquage qu'au 6/12 (1,2 s), que 1.1.1 devait supprimer (égalité des
  boucles laissée à la consigne). Sans effet visible sur la commande ;
  à lire dans le firmware.

**Décision** (David). **Dark Chocolate refait à l'identique** : profil
`profiles/dark-chocolate.json` @ `f0a8d87`, 1.2.1, MPB015, ViCafé,
Philos 27, 7,5 g, sans puck screen, TDS après l'infusion. Elle dira si le
goût et les mesures se répètent. Pour isoler le déclin ensuite : garder
single-espresso et scinder sa phase à 9 bar en un plateau à 9 bar jusqu'à
8 g, puis un déclin de 9 à 5,5 bar en 6 s jusqu'à 20 g. Seul le déclin
changerait alors face au 6/12.

*Attendus estimés.* Rien ne change : les valeurs de cette infusion, avec
la variance de la série du 1/12 sur la galette (résistance de 5 à
10,5 bar·s/g à deux écarts-types au chiffre 27), qui déplace les temps et
le débit en tasse.

**Prochaine infusion** : Dark Chocolate à l'identique, avec TDS.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, sans puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 1,5 à 3,05 bar |
| Mouillage | goutte à 43 à 47 ml d'amont, dans les 3 premières secondes de la montée |
| Montée | 8 bar entre +2 et +4 s ; pression maximale notée (8,73 bar ce jour) ; 8 g entre 7 et 11 s |
| Déclin | résistance des fenêtres de 2 s notée, du maximum à la fin (6,17 → 4,62 bar·s/g ce jour) ; débit en tasse à 5,4 bar noté (≈ 1,17 g/s) ; durée `cup_flow` notée (2,6 s) |
| Infusion | phase de 8 à 12 s |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g |
| Chauffe | tasse entre +3 et +4,2 °C sur 90 °C (+3,69 °C ce jour) |
| Mesures | TDS et extraction, au regard de 7,65 % et 20,5 % |
| Tasse | au regard de cette infusion (meilleur goût, amertume disparue) |

### 7 décembre, 14 h 17 — `261207-142001`

**Contexte.** Seconde infusion avec le profil **Dark Chocolate**, refaite
à l'identique : `profiles/dark-chocolate.json` @ `f0a8d87`, profil de
l'en-tête de la capture identique au fichier. Écran et sensors **1.2.1**.
MPB015, ViCafé, Philos 27, **7,5 g de mouture**, sans puck screen.
**Pas de TDS** : pas d'échantillon gardé. Pour David, le TDS ne semble
pas indiquer grand-chose en général. Boîtier de
l'écran à 34,3 °C et 34,7 %.

**Observé par David.** « Très bon résultat, le goût est vraiment très
intéressant. Très peu d'amertume et les notes chocolatées ressortent
mieux. La pression plus faible en fin d'infusion est vraiment utile. »

**Définitions.** Celles du 7/12 à 9 h 46 : fin du remplissage (début de
la montée, 18,08 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin, qui
ne se comparent qu'au 7/12 à 9 h 46.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,09 s | — | 0,74 → 0,87 bar |
| Remplissage (Soft Soak) | 8,09 s | 9,99 s | 37,8 ml (3,78 ml/s) | 0,87 → **3,08 bar** |
| Montée (Cocoa Peak) | 18,08 s | **7,54 s** | 13,7 ml (1,81 ml/s) | 3,08 → 8,78 bar (max 8,80) |
| Infusion (Lever Decline) | 25,62 s | 9,40 s | 10,8 ml (1,15 ml/s) | 8,78 → 5,43 bar |

- **Remplissage** fini à l'échéance de 10 s (`durée 10.0 s`), sans poids
  en tasse, mais à **3,08 bar** (2,27 bar le matin) : 2 bar atteints à
  34,1 ml (36,9 ml le matin), la limite de 3 bar en main par moments
  dans les dernières secondes (consigne de pression à 3,0 bar au rapport).
  Débit maximal 4,35 ml/s.
- **Goutte** à 18,61 s, **+0,53 s** dans la montée, à **39,0 ml** d'amont
  et 3,57 bar (43,8 ml, +1,58 s et 5,66 bar le matin).
- **8 bar à 21,47 s, +3,39 s** après le début de la montée, 3,0 g en tasse
  (1,8 g le matin). Pression maximale **8,80 bar** à 25,47 s : la
  consigne de 8,8 bar est atteinte (8,73 bar le matin). Montée finie à
  8 g (`weight >= 8`) en 7,54 s (8,88 s le matin).
- **Infusion** : déclin de 8,78 à 5,43 bar, pompe à 32–39 % sur le
  plateau du script. Régulation au script : pression 5,8 s, **débit en
  tasse 3,1 s** (2,6 s le matin), débit loin de la limite de 3 ml/s
  (1,15 ml/s au Digmesa).
- **Galette sur le déclin** (script, plateau de 27,69 à 34,93 s,
  6,30 ± 0,86 bar, 1,19 g/s) : **5,28 bar·s/g** (5,29 le matin) ;
  fenêtres de 2 s de **6,09** (28,76 s) à **4,61 bar·s/g** en fin (6,17 →
  4,62 le matin), perte de 24 %, soit ≈ 1,18 g/s à 5,4 bar.
- Temps à ≥ 8 bar : 6,33 s (7,70 s). Depuis 8 bar : 13,55 s, 1,22 g/s en
  tasse, 1,22 ml/s d'amont (15,09 s, 1,17 g/s, 1,12 ml/s).
- **19,5 g à l'arrêt** (35,02 s, `weight >= 20 (anticipation)`),
  **20,2 g en poids final**, **0,7 g de gouttes** (0,5 g le matin).
  **Ratio 2,70.** Du début du remplissage à l'arrêt : **26,93 s** (28,33 s
  le matin).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **07/12 14 h 17, Dark Chocolate** | 1,4 s | 5,0 s | 9,1 s | **15,6 s** |
  | 07/12 9 h 46, Dark Chocolate | 2,4 s | 6,4 s | 10,4 s | 17,0 s |

**Thermique.** NTC à 90,11 °C au départ, **+2,84 °C pendant le
remplissage** (+4,15 °C le matin), 93,04 °C à sa fin, **−0,14 °C pendant
la montée** (+1,67 °C), 92,90 °C au début de l'infusion. Pompe en marche,
90,03 à **93,54 °C** (94,41 °C) ; 92,42 °C à l'arrêt (92,83 °C).
**Tasse : 93,15 °C, +3,15 °C sur la consigne** (+3,69 °C le matin).
Énergie SSR, la même aux deux infusions : précharge 8,52 kJ (8,43),
remplissage 10,92 kJ (10,97), montée 0,31 kJ (0,13), infusion 0.

**Routine** : guide ouvert à **87,13 °C** (90,06 °C le matin) ; rinçage de
5,0 s, 30,5 ml, 29,4 g, 0,17 bar. Retour à la consigne en 52,9 s, minimum
de 81,8 °C (84,6 °C). Porte-filtre en place **398,1 s** après la
consigne (1 318,3 s le matin) ; préparation de 155,0 s (201,1 s). Tasse
de 115,6 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,70 |
| Préparation | WDT, sans puck screen | rien de signalé : comme prévu |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 87,13 °C ; 52,9 s ; 398,1 s |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 1,5 à 3,05 bar | 3,78 ml/s ; 9,99 s, 37,8 ml : atteint ; **3,08 bar** : 0,03 bar au-dessus |
| Mouillage | goutte à 43 à 47 ml d'amont, dans les 3 premières secondes de la montée | **39,0 ml** : sous la plage ; +0,53 s : atteint |
| Montée | 8 bar entre +2 et +4 s ; pression maximale notée (8,73 bar) ; 8 g entre 7 et 11 s | +3,39 s : atteint ; **8,80 bar** ; 7,54 s : atteint |
| Déclin | résistance des fenêtres de 2 s notée (6,17 → 4,62 bar·s/g) ; débit en tasse à 5,4 bar noté (≈ 1,17 g/s) ; durée `cup_flow` notée (2,6 s) | 6,09 → 4,61 bar·s/g ; ≈ 1,18 g/s ; 3,1 s |
| Infusion | phase de 8 à 12 s | 9,40 s : atteint |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g | 19,5 g ; 0,7 g ; 20,2 g : atteint |
| Chauffe | tasse entre +3 et +4,2 °C sur 90 °C (+3,69 °C) | +3,15 °C : atteint |
| Mesures | TDS et extraction, au regard de 7,65 % et 20,5 % | pas d'échantillon : non mesurés |
| Tasse | au regard de cette infusion (meilleur goût, amertume disparue) | très bon, très peu d'amertume, notes chocolatées mieux marquées |

**Lecture.**

- *Le profil se répète, mesuré.* Phase infusion, arrêt, poids final et
  surtout la galette sur le déclin (5,28 contre 5,29 bar·s/g, fenêtres
  6,09 → 4,61 contre 6,17 → 4,62) tombent sur les valeurs du matin. Le
  goût suit : deux tasses de suite sans amertume marquée avec ce profil.
- *Mouillage plus tôt, mesuré ; cause non séparée.* La galette oppose plus
  de résistance au remplissage (3,08 contre 2,27 bar en fin, 2 bar à
  34,1 contre 36,9 ml) et la goutte tombe 4,8 ml plus tôt. Tout le reste
  avance d'autant : arrivées en tasse 1,0 à 1,4 s plus tôt, montée 1,3 s
  plus courte, 26,93 s au lieu de 28,33 s. Tassage, répartition ou
  espace de tête : hypothèses, rien ne les départage sur une capture. Le
  déclin, lui, n'en garde pas trace.
- *Tasse plus fraîche de 0,5 °C à énergie égale, mesuré ; cause
  estimée.* La précharge et le remplissage reçoivent la même énergie SSR
  (19,4 kJ), mais la NTC monte de 2,84 °C au lieu de 4,15 °C et ne monte
  plus pendant la montée. Le guide s'est ouvert sous la consigne
  (87,1 °C) et le porte-filtre est resté 398 s sur le groupe après la
  consigne, contre 1 318 s le matin : groupe et chaudière moins
  chargés en chaleur, qui absorbent davantage (hypothèse, à rapprocher
  de [wizard.md](wizard.md#piste--temps-minimal-sur-le-groupe)). La
  plage de +3 à +4,2 °C reste tenue.
- *Pression de 8,8 bar atteinte, mesuré.* L'écart du matin (8,73 bar) ne
  se reproduit pas : il n'était pas systématique.
- *Marquage « débit en tasse », mesuré.* 3,1 s marquées `cup_flow` à
  ≈ 1,2 g/s, loin de la limite de 3 ml/s, comme le matin (2,6 s) ; sans
  effet visible sur la commande.
- *Le déclin n'est toujours pas isolé.* L'attribution du goût à la
  pression plus faible en fin d'infusion est celle de David ; face au
  6/12, remplissage lent sans pré-infusion, montée jusqu'à 8 g, déclin
  et tasse plus chaude (+3,15 contre +2,21 °C) changent ensemble. Le
  profil `profiles/single-espresso.json` @ `f0e6956` (plateau à 9 bar
  jusqu'à 8 g, puis déclin de 9 à 5,5 bar en 6 s) ne change que le
  déclin face au 6/12 : c'est la mesure qui le séparerait.

**Décision** (David). **Single espresso avec déclin** :
`profiles/single-espresso.json` @ `f0e6956`, chargé dans la machine le
7/12 après l'analyse (`profile load` : relu, identique). Remplissage,
pré-infusion et montée du 6/12 à 13 h 16 ; la phase à 9 bar est scindée
en un plateau à 9 bar jusqu'à 8 g, puis un déclin linéaire de 9 à
5,5 bar en 6 s jusqu'à 20 g. 1.2.1, MPB015, ViCafé, Philos 27, 7,5 g,
sans puck screen. Le goût de Dark Chocolate convient parfaitement à
David ; cette infusion doit dire ce que le déclin apporte au goût. TDS
seulement si David garde un échantillon.

*Deux changements face au 6/12.* Le déclin, et le firmware : 1.1.0 le
6/12, 1.2.1 maintenant, dont la boucle de débit du Digmesa (1.1.1) agit
sur le remplissage, la pré-infusion et la montée, réglés en débit. Ce
qui les sépare : jusqu'à 8 g, l'infusion ne dépend que du firmware.
Remplissage, pré-infusion (2,20 ml/s pour 2,8 ml/s demandés le 6/12),
goutte et plateau à 9 bar se comparent au 6/12 ; un écart y vient du
firmware ou de la galette, pas du déclin. Le goût, lui, ne sépare pas
les deux.

*Attendus estimés.* Plateau : 8 g environ 3,8 s après le début de la
phase au débit du 6/12 (1,42 g/s ; 5 g à +1,64 s, 10 g à +5,32 s). Déclin :
11,5 g de 8 à 19,5 g ; à 1,2–1,4 g/s, 8 à 10 s. Si la galette perd sa
résistance comme avec Dark Chocolate (6,1 → 4,6 bar·s/g), ≈ 1,2 g/s à
5,5 bar ; à résistance constante (6,3 bar·s/g), ≈ 0,9 g/s et un déclin
plus long. Durée du remplissage à l'arrêt : 27,84 s le 6/12, plus 1 à
3 s.

**Prochaine infusion** : single espresso avec déclin.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/single-espresso.json` @ `f0e6956`, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; phases plateau et déclin |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, sans puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Remplissage | 4,5 ± 0,3 ml/s ; fin sur 0,8 bar, 6 à 8 s, 27 à 33 ml (6,71 s, 29,7 ml le 6/12) |
| Pré-infusion | 6 s à l'échéance ; débit noté au regard de 2,8 ml/s demandés (2,20 ml/s le 6/12) ; sous 2,75 bar ; 12 à 17 ml |
| Mouillage | goutte à 41 à 47 ml d'amont, dans la montée |
| Montée | 8 bar entre +2,5 et +4 s après la pré-infusion ; pic sous 9,3 bar |
| Plateau | 9,0 ± 0,1 bar ; 8 g entre 2,5 et 5 s après le début de la phase ; résistance notée (6,33 bar·s/g le 6/12) |
| Déclin | suit la consigne à ± 0,2 bar ; phase de 8 à 12 s ; résistance des fenêtres de 2 s notée ; débit en tasse à 5,5 bar entre 0,9 et 1,3 g/s ; limite de 9 ml/s jamais en main |
| Durée | du remplissage à l'arrêt : 28,5 à 31 s |
| Arrêt | 19,5 g ; gouttes sous 1,2 g ; final 20,0 à 20,8 g |
| Chauffe | tasse entre +1,5 et +3,0 °C sur 90 °C (+2,21 °C le 6/12) |
| Mesures | si échantillon : TDS et extraction, au regard de 7,54 % et 20,9 % (6/12) et de 7,65 % et 20,5 % (Dark Chocolate) |
| Tasse | au regard du 6/12 (très bonne) et de Dark Chocolate (très peu d'amertume, chocolat marqué, goût qui convient parfaitement à David) : ce que le déclin apporte |

### 8 décembre, 10 h 55 — `261208-105749`

**Contexte.** Première infusion avec le profil **single espresso avec
déclin**, `profiles/single-espresso.json` @ `f0e6956` : profil de l'en-tête
de la capture identique au fichier. Écran et sensors **1.2.1**. MPB015,
ViCafé, Philos 27, **7,5 g de mouture**, sans puck screen. **Pas de TDS**.
Boîtier de l'écran à 37,7 °C et 27,8 %.

**Observé par David.** « Le café est bon, mais je trouve que le profil
Dark Chocolate fonctionne mieux. » **Un peu plus amer** que Dark
Chocolate.

**Définitions.** Celles du 6/12 à 13 h 16 : « début de l'infusion » est le
début de la phase `plateau` (première phase `brew`, 23,60 s) ; les temps se
comparent depuis la fin de la pré-infusion (19,92 s). Seuil de 8 bar par
`--target-pressure-bar 9`. La fenêtre de résistance du script (25,67 à
35,15 s) couvre la fin du plateau et tout le déclin : elle se compare à
celle du déclin de Dark Chocolate, pas au plateau à 9 bar du 6/12.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,02 s | — | 0,67 → 0,81 bar |
| Remplissage | 8,02 s | 5,81 s, `pressure >= 0.8` | 25,7 ml (4,43 ml/s) | 0,81 → 0,89 bar |
| Pré-infusion | 13,83 s | 6,10 s, à l'échéance | 14,5 ml (**2,37 ml/s**) | 0,89 → **2,84 bar** |
| Montée | 19,92 s | 3,68 s, `pressure >= 8` | 8,0 ml (2,18 ml/s) | 2,84 → 8,31 bar |
| Plateau | 23,60 s | **3,13 s**, `weight >= 8` | 4,8 ml | → 8,96 bar |
| Déclin | 26,73 s | **8,56 s**, `weight >= 20 (anticipation)` | 10,0 ml | → 5,43 bar |

- **Remplissage** fini sur 0,8 bar en 5,81 s et 25,7 ml (6,71 s et 29,7 ml
  le 6/12).
- **Pré-infusion** à 2,37 ml/s pour 2,8 ml/s demandés (2,20 ml/s le 6/12
  en 1.1.0) ; 2,84 bar en fin de phase (2,76 bar au premier échantillon de
  la phase suivante, table des phases du profil), 2,28 bar le 6/12.
- **Goutte** à 20,03 s, **+0,11 s** dans la montée, à **40,2 ml** d'amont
  et 2,86 bar (45,0 ml et +0,74 s le 6/12 ; 39,0 ml pour Dark Chocolate
  le 7/12 à 14 h 17).
- **8 bar à 23,34 s, +3,42 s** après la pré-infusion (+3,12 s le 6/12),
  3,5 g en tasse. Pression maximale **8,99 bar** à 27,07 s, au début du
  déclin.
- **Plateau** fini à 8 g en 3,13 s, à 8,96 bar.
- **Déclin** de 9 à 5,43 bar. Le suivi de la consigne n'est pas chiffré
  par le script ; sur le graphe de l'écran, la pression reste au-dessus de
  la consigne pendant la descente. Régulation au script sur la phase
  infusion : pression 7,8 s, **débit en tasse 2,3 s**, loin de la limite de
  9 ml/s (1,27 ml/s au Digmesa).
- **Galette** (script, 25,67 à 35,15 s, 7,09 ± 1,33 bar, 1,34 g/s,
  1,23 ml/s, pompe 34–45 %) : **5,28 bar·s/g** (5,28 pour Dark Chocolate à
  14 h 17) ; fenêtres de 2 s de **6,41** (26,68 s, fin du plateau) à
  **4,24 bar·s/g** en fin, **perte de 34 %** (6,09 → 4,61, 24 %, pour Dark
  Chocolate), soit ≈ 1,28 g/s à 5,4 bar (≈ 1,18 g/s).
- Temps à ≥ 8 bar : 5,71 s (6,33 s). Depuis 8 bar : **11,95 s, 1,35 g/s**
  en tasse, 1,24 ml/s d'amont (13,55 s, 1,22 g/s, 1,22 ml/s ; 11,99 s,
  1,40 g/s le 6/12).
- **19,6 g à l'arrêt** (35,29 s), **20,2 g en poids final**, **0,6 g de
  gouttes**. **Ratio 2,69.** Du début du remplissage à l'arrêt :
  **27,27 s** (27,84 s le 6/12, 26,93 s pour Dark Chocolate à 14 h 17).
- Arrivée en tasse, depuis la fin de la pré-infusion (Dark Chocolate :
  depuis le début de la montée) :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **08/12 10 h 55, single espresso avec déclin** | 1,3 s | 4,7 s | 8,3 s | **14,3 s** |
  | 07/12 14 h 17, Dark Chocolate | 1,4 s | 5,0 s | 9,1 s | 15,6 s |
  | 06/12 13 h 16, single espresso | 1,6 s | 4,9 s | 8,6 s | 14,1 s |

**Thermique.** NTC à 89,99 °C au départ, +2,21 °C pendant le remplissage,
+0,87 °C pendant la pré-infusion (−0,26 °C le 6/12), **93,10 °C à la fin
de la pré-infusion** (91,76 °C le 6/12), +1,12 °C pendant la montée,
94,22 °C au début du plateau. Pompe en marche, 90,02 à **94,45 °C**
(92,85 °C le 6/12, 93,54 °C pour Dark Chocolate) ; 92,98 °C à l'arrêt.
**Tasse : 93,90 °C, +3,90 °C sur la consigne** (+2,21 °C le 6/12, +3,15 et
+3,69 °C pour Dark Chocolate). Énergie SSR : précharge 8,59 kJ,
remplissage 6,53 kJ, pré-infusion 4,71 kJ, soit **19,8 kJ** avant la
montée (19,7 kJ le 6/12, 19,4 kJ pour Dark Chocolate à 14 h 17) ; montée
et infusion 0.

**Routine** : guide ouvert à 88,21 °C ; rinçage de 5,0 s, 29,7 ml,
31,2 g, 0,21 bar. Retour à la consigne en 39,9 s, minimum de 84,0 °C.
Porte-filtre en place **995,3 s** après la consigne (1 123,4 s le 6/12,
398,1 s pour Dark Chocolate à 14 h 17) ; préparation de 138,6 s. Tasse de
125,1 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; phases plateau et déclin | 1.2.1 / 1.2.1 ; identique @ `f0e6956` ; cinq phases : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g | 7,5 g ; ratio 2,69 |
| Préparation | WDT, sans puck screen | rien de signalé : comme prévu |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,21 °C ; 39,9 s ; 995,3 s |
| Remplissage | 4,5 ± 0,3 ml/s ; fin sur 0,8 bar, 6 à 8 s, 27 à 33 ml | 4,43 ml/s ; fin sur 0,8 bar : atteint ; **5,81 s, 25,7 ml** : sous la plage |
| Pré-infusion | 6 s à l'échéance ; débit au regard de 2,8 ml/s ; sous 2,75 bar ; 12 à 17 ml | 6,10 s ; **2,37 ml/s** (2,20 en 1.1.0) ; **2,84 bar** en fin, 0,09 bar au-dessus ; 14,5 ml : atteint |
| Mouillage | goutte à 41 à 47 ml, dans la montée | **40,2 ml** : 0,8 ml sous la plage ; +0,11 s : atteint |
| Montée | 8 bar entre +2,5 et +4 s ; pic sous 9,3 bar | +3,42 s ; 8,99 bar : atteint |
| Plateau | 9,0 ± 0,1 bar ; 8 g entre 2,5 et 5 s ; résistance notée | 8,96 bar en fin ; 3,13 s : atteint ; résistance du plateau seul non séparée par le script (fenêtre maximale de 6,41 bar·s/g à sa fin ; 6,33 le 6/12) |
| Déclin | ± 0,2 bar ; phase de 8 à 12 s ; fenêtres notées ; 0,9 à 1,3 g/s à 5,5 bar ; limite de 9 ml/s jamais en main | suivi non chiffré ; 8,56 s : atteint ; 6,41 → 4,24 bar·s/g ; ≈ 1,28 g/s : atteint ; 2,3 s marquées `cup_flow` à 1,27 ml/s |
| Durée | du remplissage à l'arrêt : 28,5 à 31 s | **27,27 s** : sous la plage |
| Arrêt | 19,5 g ; gouttes sous 1,2 g ; final 20,0 à 20,8 g | 19,6 g ; 0,6 g ; 20,2 g : atteint |
| Chauffe | tasse entre +1,5 et +3,0 °C | **+3,90 °C** : au-dessus |
| Mesures | si échantillon | pas d'échantillon |
| Tasse | ce que le déclin apporte, au regard du 6/12 et de Dark Chocolate | bon, **un peu plus amer que Dark Chocolate** |

**Lecture.**

- *Après 8 g, les deux profils se ressemblent ; la galette, moins, mesuré.*
  Les deux finissent par 6 s de déclin vers 5,5 bar, et la résistance
  moyenne de la fenêtre est la même (5,28 bar·s/g). Mais single espresso
  part de 9 bar (8,8 bar), sa pression moyenne sur la fenêtre est plus
  haute (7,09 contre 6,30 bar), la galette s'ouvre davantage (perte de
  34 % contre 24 %, 4,24 contre 4,61 bar·s/g en fin) et le débit en tasse
  depuis 8 bar est plus fort (1,35 contre 1,22 g/s) pour une phase plus
  courte (11,95 contre 13,55 s).
- *Avant 8 g, tout diffère, mesuré.* Remplissage rapide jusqu'à 0,8 bar
  puis 6 s de pré-infusion à basse pression, contre un remplissage lent
  de 10 s jusqu'à ≈ 3 bar sans pré-infusion. La durée totale est la même à
  0,3 s près (27,27 contre 26,93 s), et la goutte tombe au même volume
  (40,2 contre 39,0 ml).
- *Avant la goutte, single espresso n'envoie pas l'eau plus vite,
  mesuré.* Le remplissage débite plus fort (4,43 contre 3,78 ml/s), mais
  pendant 5,8 s seulement, puis la pré-infusion descend à 2,37 ml/s.
  Repères comptés depuis le début du remplissage, single espresso contre
  Dark Chocolate à 14 h 17 (et à 9 h 46) : 1 bar à 6,56 s et 28,5 ml
  contre 6,46 s et 24,9 ml (7,55 s, 29,7 ml) ; 2 bar à 10,20 s et 36,9 ml
  contre 8,80 s et 34,1 ml (9,55 s, 36,9 ml) ; goutte à 12,01 s et
  40,2 ml contre 10,53 s et 39,0 ml (11,63 s, 43,8 ml), soit 3,35 ml/s
  en moyenne contre 3,70 (3,77). La galette se met en pression au même
  moment, et elle arrive à la goutte plus lentement qu'avec Dark
  Chocolate. Pour David, le débit de remplissage est la différence la
  plus frappante, ce qui reste possible : les repères ne disent pas ce
  que le jet de 4,4 ml/s fait à la galette sèche pendant ses premières
  secondes (hypothèse non testée). Après la goutte, l'écart se mesure :
  9 bar contre 8,8 bar, et 7,09 contre 6,30 bar en moyenne sur la
  galette.
- *Tasse la plus chaude de la série, mesuré ; attente sur le groupe,
  estimé.* +3,90 °C. Le porte-filtre est resté **995 s** sur le groupe
  après la consigne, contre 398 s pour Dark Chocolate à 14 h 17
  (+3,15 °C) et 1 318 s à 9 h 46 (+3,69 °C) : en 1.2.1, les deux longues
  attentes donnent les tasses les plus chaudes, ce que David avait
  remarqué. L'énergie SSR avant la montée est la même aux trois (19,4 à
  19,8 kJ) : c'est le groupe, plus chaud après une longue attente, qui
  absorbe moins (hypothèse,
  [wizard.md](wizard.md#piste--temps-minimal-sur-le-groupe)). Le 6/12 ne
  suit pas : 1 123 s pour +2,21 °C, en 1.1.0, avec une NTC qui baissait
  pendant la pré-infusion (−0,26 °C, +0,87 °C ce matin) ; non expliqué.
- *Ce qui peut faire l'amertume : rien ne le sépare.* Face à Dark
  Chocolate à 14 h 17, changent ensemble la phase avant 8 g, le niveau de
  pression (9 contre 8,8 bar, et la descente qui part plus haut), le
  débit plus fort sur une galette plus ouverte, et une tasse plus chaude
  de 0,75 °C. Une tasse plus chaude et une galette qui s'ouvre davantage
  vont d'ordinaire vers plus d'amertume (hypothèse). Une infusion seule
  ne se distingue pas non plus de la variance de la galette (5 à
  10,5 bar·s/g à deux écarts-types au chiffre 27, série du 1/12).
- *Ce que le déclin apporte, estimé.* Face au 6/12 (même profil jusqu'à
  8 g, sans déclin), David ne compare pas les deux tasses ; il place
  Dark Chocolate devant. Le déclin seul ne suffit pas à retrouver le goût
  de Dark Chocolate : ce qui le fait est dans la phase avant 8 g, le
  niveau de pression ou la température (hypothèse).
- *Suivi du déclin non chiffré.* Le script ne donne pas l'écart entre la
  pression et la consigne sur une phase à transition ; le graphe de
  l'écran le montre au-dessus de la consigne pendant la descente. À
  ajouter au script avant de l'écrire au journal.
- *Marquage « débit en tasse », mesuré.* 2,3 s marquées `cup_flow`, loin
  de la limite de 9 ml/s, comme aux trois infusions précédentes.

**Décision** (David). **Retour à Dark Chocolate, sans rien changer
d'autre** : `profiles/dark-chocolate.json` @ `f0a8d87`, chargé dans la
machine le 8/12 après l'analyse (`profile load` : relu, identique).
1.2.1, MPB015, ViCafé, Philos 27, 7,5 g, sans puck screen, précharge
inchangée (8 s à 90 %). Single espresso reste tel quel : David garde
deux méthodes à comparer, remplissage puis pause (single espresso) ou
remplissage doux (Dark Chocolate). Pour David, un remplissage trop fort
peut creuser la surface de la galette (hypothèse non testée). TDS
seulement si David garde un échantillon.

*Attendus estimés.* Ceux des deux Dark Chocolate du 7/12, avec la
variance de la galette (5 à 10,5 bar·s/g à deux écarts-types au
chiffre 27, série du 1/12). La tasse se lit au regard de l'attente sur
le groupe : 398 s pour +3,15 °C, 1 318 s pour +3,69 °C.

**Prochaine infusion** : Dark Chocolate à l'identique.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, sans puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 2,2 à 3,1 bar (2,27 et 3,08 bar le 7/12) |
| Mouillage | goutte à 38 à 45 ml d'amont, dans les 2 premières secondes de la montée |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s |
| Déclin | fenêtres de 2 s de ≈ 6,1 à ≈ 4,6 bar·s/g, perte ≈ 24 % ; ≈ 1,2 g/s à 5,4 bar ; durée `cup_flow` notée (2,6 et 3,1 s) |
| Infusion | phase de 8,5 à 10,5 s ; depuis 8 bar, 13 à 15,5 s à 1,15 à 1,25 g/s |
| Durée | du remplissage à l'arrêt : 26 à 29,5 s |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g |
| Chauffe | tasse entre +3 et +4,2 °C sur 90 °C, au regard de la durée sur le groupe |
| Mesures | si échantillon : TDS et extraction, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46) |
| Tasse | au regard des deux Dark Chocolate du 7/12 (amertume disparue, chocolat marqué) et de single espresso avec déclin du 8/12 (un peu plus amer) |

### 8 décembre, 14 h 17 — `261208-142036`

**Contexte.** Troisième infusion avec le profil **Dark Chocolate**, à
l'identique : `profiles/dark-chocolate.json` @ `f0a8d87`, profil de
l'en-tête de la capture identique au fichier. Écran et sensors **1.2.1**.
MPB015, ViCafé, Philos 27, **7,5 g de mouture**, sans puck screen,
précharge de 8 s à 90 %. **Pas de TDS**. Boîtier de l'écran à 37,1 °C et
28,7 %.

**Observé par David.** « Excellent. »

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
18,08 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,11 s | — | 0,49 → 0,55 bar |
| Remplissage (Soft Soak) | 8,11 s | 9,97 s | 39,4 ml (3,95 ml/s) | 0,55 → **2,26 bar** |
| Montée (Cocoa Peak) | 18,08 s | 7,11 s | 15,7 ml (2,20 ml/s) | 2,26 → 8,77 bar (max 8,80) |
| Infusion (Lever Decline) | 25,19 s | **8,33 s** | 10,4 ml (1,25 ml/s) | 8,77 → 5,45 bar |

- **Remplissage** fini à l'échéance de 10 s, à 2,26 bar (2,27 et
  3,08 bar le 7/12). Repères depuis son début, contre le 7/12 à 14 h 17
  (et à 9 h 46) : 1 bar à 7,20 s et 28,5 ml (6,46 s, 24,9 ml ; 7,55 s,
  29,7 ml), 2 bar à 9,67 s et 38,2 ml (8,80 s, 34,1 ml ; 9,55 s, 36,9 ml).
  Ce remplissage ressemble à celui du 7/12 au matin.
- **Goutte** à 19,06 s, **+0,98 s** dans la montée, à **43,4 ml** d'amont
  et 3,67 bar (39,0 ml à 14 h 17, 43,8 ml à 9 h 46).
- **8 bar à 21,19 s, +3,11 s** après le début de la montée, 2,8 g en
  tasse. Pression maximale **8,80 bar** à 24,30 s. Montée finie à 8 g en
  7,11 s (7,54 et 8,88 s).
- **Infusion** : déclin de 8,77 à 5,45 bar, pompe à 33–40 % sur le
  plateau du script. Régulation au script : pression 5,3 s, débit en
  tasse 1,7 s (3,1 et 2,6 s).
- **Galette sur le déclin** (script, 27,21 à 33,36 s, 6,41 ± 0,85 bar,
  1,35 g/s, 1,17 ml/s) : **4,75 bar·s/g** (5,28 et 5,29 le 7/12) ;
  fenêtres de 2 s de **5,36** (28,22 s) à **4,16 bar·s/g** en fin
  (6,09 → 4,61 et 6,17 → 4,62), perte de 22 %, soit ≈ 1,31 g/s à
  5,45 bar (≈ 1,18 g/s).
- Temps à ≥ 8 bar : 6,02 s (6,33 et 7,70 s). Depuis 8 bar : **12,33 s,
  1,36 g/s** en tasse, 1,30 ml/s d'amont (13,55 s, 1,22 g/s ; 15,09 s,
  1,17 g/s).
- **19,6 g à l'arrêt** (33,52 s, `weight >= 20 (anticipation)`),
  **20,4 g en poids final**, **0,8 g de gouttes**. **Ratio 2,72.** Du
  début du remplissage à l'arrêt : **25,41 s** (26,93 et 28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **08/12 14 h 17, Dark Chocolate** | 1,7 s | 5,0 s | 8,4 s | **14,4 s** |
  | 07/12 14 h 17, Dark Chocolate | 1,4 s | 5,0 s | 9,1 s | 15,6 s |
  | 07/12 9 h 46, Dark Chocolate | 2,4 s | 6,4 s | 10,4 s | 17,0 s |

**Thermique.** NTC à 89,96 °C au départ, +2,49 °C pendant le remplissage
au script, **92,79 °C à sa fin** (93,04 °C le 7/12 à 14 h 17), −0,34 °C
pendant la montée, 92,45 °C au début de l'infusion. Pompe en marche,
89,97 à **93,26 °C** (93,54 et 94,41 °C) ; 92,76 °C à l'arrêt. **Tasse :
92,83 °C, +2,83 °C sur la consigne** (+3,15 et +3,69 °C le 7/12). Énergie
SSR : précharge 8,61 kJ, remplissage 10,64 kJ, montée 0,35 kJ, infusion 0,
soit 19,6 kJ (19,4 kJ le 7/12 à 14 h 17).

**Précharge et remboursement.** La dette de précharge (commande de
précharge intégrée) vaut **712 %·s** (8,55 kJ). Le remboursement part au
début de la montée (phase `ramp`, mode infusion du régulateur) : la
commande tombe à 0 dès 18,2 s et y reste jusqu'à l'arrêt. L'appoint
retenu, recalculé avec la loi au débit sur la montée et l'infusion,
vaut ≈ 718 %·s : **la dette est rendue en entier, à l'arrêt près**. Même
calcul sur les captures précédentes : 709 / 729 et 700 / 710 %·s pour les
deux Dark Chocolate du 7/12, 709 / 647 %·s pour single espresso du 8/12 à
10 h 55 (≈ 60 %·s abandonnés à l'arrêt). Calcul fait pour cette entrée,
hors du script : estimé, à ajouter au script avant d'en faire une mesure
du journal.

**Routine** : guide ouvert à 88,60 °C ; rinçage de 5,0 s, 30,1 ml,
28,4 g, 0,22 bar. Retour à la consigne en 61,5 s, minimum de 83,7 °C.
Porte-filtre en place **890,0 s** après la consigne (398,1 et 1 318,3 s
le 7/12) ; préparation de 137,0 s. Tasse de 114,6 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,72 |
| Préparation | WDT, sans puck screen | rien de signalé : comme prévu |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 88,60 °C ; 61,5 s ; 890,0 s |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 2,2 à 3,1 bar | 3,95 ml/s ; 9,97 s, 39,4 ml, 2,26 bar : atteint |
| Mouillage | goutte à 38 à 45 ml, dans les 2 premières secondes de la montée | 43,4 ml ; +0,98 s : atteint |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s | +3,11 s ; 8,80 bar ; 7,11 s : atteint |
| Déclin | fenêtres de ≈ 6,1 à ≈ 4,6 bar·s/g, perte ≈ 24 % ; ≈ 1,2 g/s à 5,4 bar ; `cup_flow` noté | **5,36 → 4,16 bar·s/g**, 22 % : galette moins résistante ; **≈ 1,31 g/s** ; 1,7 s |
| Infusion | phase de 8,5 à 10,5 s ; depuis 8 bar, 13 à 15,5 s à 1,15 à 1,25 g/s | **8,33 s** ; **12,33 s à 1,36 g/s** : plus court et plus rapide |
| Durée | du remplissage à l'arrêt : 26 à 29,5 s | **25,41 s** : sous la plage |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g | 19,6 g ; 0,8 g ; 20,4 g : atteint |
| Chauffe | tasse entre +3 et +4,2 °C, au regard de la durée sur le groupe | **+2,83 °C** : 0,17 °C sous la plage, après 890 s |
| Mesures | si échantillon : TDS et extraction | pas d'échantillon |
| Tasse | au regard des deux Dark Chocolate du 7/12 et de single espresso du 8/12 | **excellent** |

**Lecture.**

- *Galette plus ouverte, mesuré ; cause non séparée.* Résistance du
  déclin de 4,75 bar·s/g contre 5,28 deux fois le 7/12, débit en tasse
  plus fort (1,36 contre 1,22 g/s depuis 8 bar), infusion la plus
  courte des trois (25,41 s du remplissage à l'arrêt). La mise en
  pression au remplissage, elle, est celle du 7/12 au matin : l'écart
  apparaît après la goutte. Il reste dans la variance d'une galette au
  chiffre 27 ; une infusion ne dit pas s'il vient du moulin, de la
  préparation ou du café qui vieillit (hypothèse).
- *Le goût tient avec une galette plus ouverte, observé.* « Excellent »,
  au-dessus des deux « très bon » du 7/12, avec 1,5 à 3 s de moins.
- *Tasse à +2,83 °C, mesuré ; durée sur le groupe, sans lien net.* Avec
  le firmware 1.2.1 et 8 s de précharge, les tasses vont de +2,83 à
  +3,90 °C : 398 s sur le groupe pour +3,15 °C, 890 s pour +2,83 °C,
  995 s pour +3,90 °C, 1 318 s pour +3,69 °C. L'attente sur le groupe ne
  range plus les tasses dans l'ordre ; l'hypothèse du 8/12 à 10 h 55
  s'affaiblit.
- *Précharge rendue en entier, estimé.* Avec Dark Chocolate, la montée
  lente (7,1 s à 2,2 ml/s) puis le déclin laissent le temps de rendre les
  712 %·s : la précharge ne change pas l'énergie de l'infusion, elle
  l'avance. Toute la chaleur arrive avant la goutte (précharge et
  remplissage à 90 %) ; la NTC culmine à la fin du remplissage, au moment
  où l'eau de la tasse passe, et rien n'est rajouté ensuite. Les +2,8 à
  +3,7 °C viennent de cette avance, pas d'un excès d'énergie (estimé :
  19,6 kJ pour 65,5 ml pompés, contre ≈ 19,3 kJ que demande la loi au
  débit pour chauffer ce volume de 70,5 K).
- *Simulation inutilisable sur cette capture.* `simulate_boiler.py`
  rejoue la commande réelle à 88,49 °C en tasse contre 92,82 °C mesurés,
  hors de son erreur habituelle de 1 à 2 °C, et ses variantes avec
  remboursement donnent les mêmes valeurs que sans : il ne suit pas les
  phases v4. Pas d'estimation en simulation pour la précharge.

**Décision** (David). **Précharge de 5 s** au lieu de 8 s, à 90 %,
réglée à l'écran (`heating.brew_preheat_time_s`, 4e page des réglages) ;
le reste inchangé : `profiles/dark-chocolate.json` @ `f0a8d87`, 1.2.1,
MPB015, ViCafé, Philos 27, 7,5 g, sans puck screen. Cette infusion
travaille la température ; **David garde un échantillon pour le TDS**.

*Un seul changement.* Jusqu'à la fin du remplissage, l'hydraulique ne
dépend pas de la précharge : un écart de résistance ou de durée vient de
la galette. La tasse se lit au regard de la variance entre infusions
identiques (+2,83 à +3,69 °C sur les trois Dark Chocolate à 8 s).

*Attendus estimés.* Dette de 5 × 90 ≈ 450 %·s (≈ 5,4 kJ). La montée en
retient ≈ 410 %·s : la dette est rendue ≈ 1 s après le début du déclin,
puis l'appoint au débit reprend (≈ 34 % à 1,25 ml/s, ≈ 2,5 à 3 kJ sur le
déclin). Énergie totale à peu près inchangée (≈ 19 à 19,6 kJ), mais
≈ 3,2 kJ de moins avant la goutte. Sur la tasse, 0,3 à 0,55 °C par
seconde de précharge retirée (0,55 °C sans remboursement le 29/9 ; moins
quand une partie revient pendant l'écoulement) : −0,9 à −1,6 °C.

**Prochaine infusion** : Dark Chocolate, précharge de 5 s.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, **précharge 5 s à 90 %**, sans puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, sans puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 5,0 à 5,2 s ; SSR 5,2 à 5,6 kJ |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 2,2 à 3,1 bar ; SSR ≈ 10,6 kJ |
| Mouillage | goutte à 38 à 45 ml d'amont, dans les 2 premières secondes de la montée |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s ; commande à 0 (remboursement) |
| Déclin | chauffe reprise 0,5 à 2 s après le début de la phase, ≈ 34 % ; fenêtres de 2 s entre 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,2 à 1,35 g/s à 5,4 bar |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s à 1,15 à 1,4 g/s |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g |
| Chauffe | NTC à la fin du remplissage 1 à 1,5 °C sous les 92,8 à 93,0 °C du 7/12 et de cette infusion ; tasse entre **+1,2 et +2,0 °C** sur 90 °C |
| Mesures | TDS et extraction avec `coffeetool tds --capture`, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46, précharge de 8 s) |
| Tasse | au regard de cette infusion (excellent) et des deux Dark Chocolate du 7/12 : ce que 1 à 1,5 °C de moins change |

### 9 décembre, 8 h 41 — `261209-084450`

**Contexte.** Quatrième infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. **Précharge de 5 s** à 90 % (8 s avant), seul
changement. Écran et sensors **1.2.1**. MPB015, ViCafé, Philos 27,
**7,5 g de mouture**, sans puck screen. Boîtier de l'écran à 34,8 °C et
34,1 %. Humidité donnée par David : salon 46 % (point de rosée 10,0 °C),
extérieur 92 % (point de rosée 0,6 °C).

**TDS** (`coffeetool tds --capture`) : **7,53 %**, indice 1,34637, prisme
24,2 °C, échantillon 24,1 °C ; **extraction 20,3 %** (7,53 % × 20,2 g /
7,5 g).

**Observé par David.** « C'est la moins réussie des extractions avec le
profil Dark Chocolate. **Un peu trop amère** pour moi. » Il demande si la
température peut l'expliquer.

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
15,15 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | **5,02 s** | — | 0,41 bar |
| Remplissage (Soft Soak) | 5,02 s | 10,13 s | 39,4 ml (3,89 ml/s) | 0,41 → **2,05 bar** |
| Montée (Cocoa Peak) | 15,15 s | 7,69 s | 15,7 ml (2,04 ml/s) | 2,05 → 8,72 bar (max 8,77) |
| Infusion (Lever Decline) | 22,84 s | 8,97 s | 10,0 ml (1,12 ml/s) | 8,72 → 5,42 bar |

- **Remplissage** fini à l'échéance de 10 s, à 2,05 bar (1,97 bar au
  dernier échantillon de la phase ; 2,26 bar le 8/12 à 14 h 17, 2,27 et
  3,08 bar le 7/12). Repères depuis son début : 1 bar à 7,86 s et 30,9 ml
  (7,20 s, 28,5 ml le 8/12 ; 6,46 et 7,55 s le 7/12), 2 bar à 10,13 s et
  39,4 ml (9,67 s, 38,2 ml). La galette se met en pression un peu plus
  tard que les trois précédentes.
- **Goutte** à 16,45 s, **+1,30 s** dans la montée, à **45,0 ml** d'amont
  et 4,45 bar (43,4 ml et +0,98 s le 8/12 ; 39,0 et 43,8 ml le 7/12).
- **8 bar à 17,84 s, +2,69 s** après le début de la montée, 2,0 g en
  tasse. Pression maximale **8,77 bar** à 22,33 s. Montée finie à 8 g en
  7,69 s (7,11 ; 7,54 et 8,88 s).
- **Infusion** : déclin de 8,72 à 5,42 bar, pompe à 33–39 % sur le
  plateau du script. Régulation au script : pression 5,6 s, débit en
  tasse 2,6 s (1,7 ; 3,1 et 2,6 s).
- **Galette sur le déclin** (script, 24,97 à 31,58 s, 6,34 ± 0,84 bar,
  1,26 g/s, 1,09 ml/s) : **5,03 bar·s/g** (4,75 le 8/12, 5,28 deux fois
  le 7/12) ; fenêtres de 2 s de **5,75** (26,01 s) à **4,44 bar·s/g** en
  fin (5,36 → 4,16 ; 6,09 → 4,61 ; 6,17 → 4,62), perte de 23 %, soit
  ≈ 1,22 g/s à 5,43 bar.
- Temps à ≥ 8 bar : 7,14 s (6,02 ; 6,33 et 7,70 s). Depuis 8 bar :
  **13,97 s, 1,26 g/s** en tasse, 1,15 ml/s d'amont (12,33 s, 1,36 g/s le
  8/12 ; 13,55 s, 1,22 g/s et 15,09 s, 1,17 g/s le 7/12).
- **19,6 g à l'arrêt** (31,80 s, `weight >= 20 (anticipation)`),
  **20,2 g en poids final**, **0,6 g de gouttes**. **Ratio 2,69.** Du
  début du remplissage à l'arrêt : **26,78 s** (25,41 ; 26,93 et
  28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **09/12 8 h 41, Dark Chocolate, précharge 5 s** | 1,9 s | 5,3 s | 9,1 s | **15,4 s** |
  | 08/12 14 h 17, Dark Chocolate | 1,7 s | 5,0 s | 8,4 s | 14,4 s |
  | 07/12 14 h 17, Dark Chocolate | 1,4 s | 5,0 s | 9,1 s | 15,6 s |
  | 07/12 9 h 46, Dark Chocolate | 2,4 s | 6,4 s | 10,4 s | 17,0 s |

**Thermique.** NTC à 90,02 °C au départ, 90,10 °C à la fin de la
précharge, **91,10 °C à la fin du remplissage** (92,79 °C le 8/12,
93,04 °C le 7/12 à 14 h 17), **−0,89 °C pendant la montée** (−0,34 °C le
8/12), 90,21 °C au début de l'infusion. Pompe en marche, 90,09 à
**91,26 °C** (89,97 à 93,26 °C le 8/12) ; 90,33 °C à l'arrêt. **Tasse :
90,47 °C, +0,47 °C sur la consigne** (+2,83 °C le 8/12, +3,15 et +3,69 °C
le 7/12), la plus froide des quatre Dark Chocolate de 2,4 °C.

Énergie SSR par phase (table du rapport) : précharge **5,17 kJ**,
remplissage 10,80 kJ, montée 0,42 kJ, infusion 2,72 kJ, purge 0,15 kJ,
soit **19,3 kJ** (19,6 kJ le 8/12) ; **16,0 kJ avant la montée** contre
19,3 kJ le 8/12 (−3,3 kJ). Commande : 424 %·s à la précharge, 912 au
remplissage, 20 à la montée, 283 à l'infusion. Commande à 0 de 15,5 à
22,5 s (remboursement), reprise à **33 %** à 22,5 s, 0,3 s **avant** le
début du déclin, puis 29 à 34 % jusqu'à l'arrêt.

**Routine** : guide ouvert à 89,52 °C ; rinçage de 5,0 s, 29,7 ml,
30,7 g, 0,24 bar. Retour à la consigne en 0,0 s (minimum de 83,9 °C).
Porte-filtre en place **809,3 s** après la consigne (890,0 s le 8/12) ;
préparation de 179,0 s. Tasse de 117,9 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,69 |
| Préparation | WDT, sans puck screen | rien de signalé : comme prévu |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,52 °C ; 0,0 s ; 809,3 s |
| Précharge | phase de 5,0 à 5,2 s ; SSR 5,2 à 5,6 kJ | 5,02 s ; 5,17 kJ : atteint (0,03 kJ sous la plage) |
| Remplissage | 3,8 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml, 2,2 à 3,1 bar ; SSR ≈ 10,6 kJ | 3,89 ml/s ; 10,13 s ; 39,4 ml ; **2,05 bar** : 0,15 bar sous la plage ; 10,80 kJ : atteint |
| Mouillage | goutte à 38 à 45 ml d'amont, dans les 2 premières secondes de la montée | 45,0 ml ; +1,30 s : atteint, en haut de la plage |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s ; commande à 0 | +2,69 s ; 8,77 bar ; 7,69 s ; commande à 0 jusqu'à 22,5 s : atteint |
| Déclin | chauffe reprise 0,5 à 2 s après le début de la phase, ≈ 34 % ; fenêtres entre 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,2 à 1,35 g/s à 5,4 bar | reprise **0,3 s avant** le début du déclin, à 33 % ; 5,75 → 4,44 bar·s/g ; ≈ 1,22 g/s : atteint |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s à 1,15 à 1,4 g/s | 8,97 s ; 13,97 s à 1,26 g/s : atteint |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s | 26,78 s : atteint |
| Arrêt | 19,5 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g | 19,6 g ; 0,6 g ; 20,2 g : atteint |
| Chauffe | NTC à la fin du remplissage 1 à 1,5 °C sous 92,8 à 93,0 °C ; tasse entre +1,2 et +2,0 °C | **91,10 °C, 1,7 à 1,9 °C dessous** ; **+0,47 °C** : sous la plage |
| Mesures | TDS et extraction, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46) | **7,53 %, 20,3 %** |
| Tasse | ce que 1 à 1,5 °C de moins change | **2,4 °C de moins** ; la moins réussie des Dark Chocolate, **un peu trop amère** |

**Lecture.**

- *Hydraulique dans la plage, mesuré.* Résistance du déclin de
  5,03 bar·s/g, entre le 8/12 (4,75) et le 7/12 (5,28), même perte
  (23 %), durée et débit au milieu des trois Dark Chocolate précédents.
  Seuls écarts : remplissage fini à 2,05 bar, sous la plage, et goutte à
  45,0 ml, en haut de la plage ; la galette se mouille un peu plus
  lentement. Rien dans l'hydraulique ne sort de la variance d'une galette
  au chiffre 27.
- *Tasse froide, mesuré ; effet de la précharge sous-estimé.* −2,36 °C
  pour 3 s de précharge en moins, soit ≈ 0,8 °C par seconde, contre 0,3 à
  0,55 °C/s estimés. L'énergie a suivi l'estimation (−3,3 kJ avant la
  montée, total inchangé à 19,3 kJ), et le remboursement aussi (commande
  à 0 pendant toute la montée) ; c'est la conversion en °C qui était
  fausse. La NTC culmine à 91,10 °C en fin de remplissage, perd 0,89 °C
  pendant la montée, chauffe coupée, et l'appoint de ≈ 30 % du déclin ne
  fait que la tenir à 90,2–90,4 °C pendant que passe l'essentiel de la
  tasse (8 à 19,6 g). Les 2,7 kJ du déclin arrivent trop tard pour la
  tasse.
- *Extraction inchangée, mesuré.* 20,3 % contre 20,5 % le 7/12 à 9 h 46
  (précharge de 8 s, +3,69 °C), un écart de l'ordre de la lecture du
  réfractomètre : 3,2 °C de moins en tasse n'ont pas fait baisser
  l'extraction de façon mesurable.
- *La température, seule différence nette ; mais dans le sens inverse de
  l'usage, hypothèse.* Face aux trois Dark Chocolate à 8 s, la
  température en tasse est le seul écart qui sort de la variance (2,4 °C
  sous la plus froide). D'ordinaire, une eau moins chaude extrait moins
  et donne une tasse plus acide, moins amère ; ici l'extraction ne baisse
  pas et la tasse est plus amère. Une eau plus froide peut extraire moins
  de ce qui équilibre l'amertume (douceur, corps) sans changer le total
  dissous : hypothèse non testée, que ni le TDS ni la capture ne
  séparent. Une infusion seule ne se distingue pas non plus de la
  variance du goût entre galettes semblables (« très bon » à
  « excellent » sur les trois précédentes, à hydraulique comparable).
- *Ce qui séparerait l'effet.* Revenir à 8 s de précharge sans rien
  changer d'autre : si l'amertume disparaît avec une tasse à +2,8 à
  +3,7 °C, la température l'explique ; si elle reste, c'est la galette
  ou le café (ViCafé ouvert depuis le 25/11). Une précharge
  intermédiaire (6 à 6,5 s, ≈ +1,5 à +2 °C en tasse au taux mesuré ici)
  dirait en plus où le goût bascule.

**Décision** (David). **Profil « Adaptive LM1 »** pour la prochaine
infusion : `profiles/adaptive-lm1.json` @ `519c881`, chargé dans la
machine le 9/12 après l'analyse (`profile load` : relu, identique).
**Précharge de 7 s** à 90 % (`configs/261209-095037.json`, schéma 15).
**Puck screen** posé ; David le garde à chaque infusion et ne l'enlève
que sur une tasse « excellent », pour voir s'il compte. 1.2.1, MPB015,
ViCafé, Philos 27, 7,5 g. TDS seulement si David garde un échantillon.

*Plusieurs changements à la fois, voulu.* Profil, précharge et puck screen
changent ensemble, et rien ne séparera leurs effets sur le goût. Le but
est d'ouvrir des pistes et de mesurer ce que fait la galette du LM1 sous
un remplissage suivi d'une compression à 3 bar, pour revenir ensuite aux
profils existants (voir la piste « Remplissage de Dark Chocolate fini au
débit »).

*Adaptive LM1.* Adaptive v3 de Gaggimate (`tmp/profiles/Adaptive v3.json`,
18 g en 58 mm), importé par `coffeetool profile import` après mise à
l'échelle : débits et volumes pompés × 0,5 (surface du LM1, la moitié de
celle du 58 mm), poids de fin 36 g → 20 g, une seule température de 90 °C
(93 puis 88 °C par phase chez Gaggimate, que notre format ignore). La
rampe Pressurize visait 11 bar en 6 s, au-dessus de l'OPV, qui commence à
s'ouvrir vers 9,7 bar : à la demande de David, elle vise **9 bar** en
4,9 s, même pente depuis 0,1 bar (≈ 1,8 bar/s) ; la fin à 7,7 bar ne
change pas.

| Phase | Kind | Consigne | Fin |
| --- | --- | --- | --- |
| Prefill | filling | 4 ml/s | 5 s |
| Fill | filling | 4 ml/s | 3 bar (12 s au plus) |
| Compressing | preinfusion | 3 bar, ≤ 3,4 ml/s | **débit Digmesa ≤ 1,5 ml/s** (12 s au plus) |
| Dripping | preinfusion | 0,1 bar : pompe à l'arrêt, pression relâchée | 6 s |
| Pressurize | ramp | rampe vers 9 bar en 4,9 s, ≤ 1,75 ml/s | 7,7 bar |
| Extraction | brew | débit pris à la mesure d'entrée, vers 1,75 ml/s en 60 s, ≤ 8,6 bar | 20 g (anticipation 0,5 g) |

Les phases Compressing, Pressurize et Extraction finissent aussi sur
50 ml pompés dans la phase, et toutes sur 20 g. Après la goutte, le débit
des phases ramp et brew est le débit en tasse (g/s) : la limite de
Pressurize et la consigne d'Extraction sont en g/s. Ramenée à l'épaisseur
de la galette, la consigne d'Extraction vaudrait ≈ 2,1 g/s plutôt que
1,75 ; avec une transition de 60 s pour une phase de ≈ 15 s, elle reste
proche du débit mesuré à l'entrée.

*Attendus estimés.* Remplissage comme celui de Dark Chocolate (≈ 4 ml/s,
3 bar vers 40 à 45 ml), donc vers 10 à 11 s depuis le début du
remplissage. La compression à 3 bar fait tomber le débit à mesure que la
galette se sature ; elle ne s'estime pas faute de mesure à pression tenue,
et c'est ce que l'infusion doit montrer. Goutte attendue pendant
Compressing ou Dripping. Infusion plus longue que Dark Chocolate (≈ 35 à
45 s du remplissage à l'arrêt). Chauffe : la loi au débit tient pendant
filling et preinfusion, le remboursement de la précharge part à
Pressurize ; une pause de 6 s sans débit et une extraction plus lente
rendent la tasse difficile à prévoir (de +1 à +3 °C).

**Prochaine infusion** : Adaptive LM1, précharge de 7 s, puck screen.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/adaptive-lm1.json` @ `519c881`, **précharge 7 s à 90 %**, **puck screen**, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; six phases |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, **puck screen** |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 7,0 à 7,2 s ; SSR 7,0 à 7,5 kJ |
| Remplissage | Prefill de 5 s à 4 ml/s ; Fill fini sur 3 bar, **temps et volume depuis le début du remplissage notés** (attendu 10 à 11 s, 40 à 45 ml) |
| Compressing | 3 bar tenus ; **durée jusqu'au débit ≤ 1,5 ml/s et volume pompé notés** ; fin sur le débit, pas à 12 s |
| Mouillage | goutte : phase, temps et volume d'amont notés |
| Dripping | 6 s ; pression en fin de phase et poids gagné notés |
| Pressurize | 7,7 bar atteints en ≈ 4 s, sauf si la limite de 1,75 g/s prend la main |
| Extraction | débit d'entrée et pression notés ; 8,6 bar au plus ; résistance et perte de la fenêtre glissante |
| Durée | du remplissage à l'arrêt : 35 à 45 s |
| Arrêt | 19,5 g ; final 20,0 à 20,6 g |
| Chauffe | tasse entre +1 et +3 °C sur 90 °C ; reprise de la chauffe après le remboursement notée |
| Mesures | si échantillon : TDS et extraction, au regard de 7,53 % et 20,3 % (cette infusion) |
| Tasse | au regard des quatre Dark Chocolate |

### 9 décembre, 15 h 11 — `261209-151322`

**Contexte.** Première infusion avec le profil **Adaptive LM1**,
`profiles/adaptive-lm1.json` @ `519c881` : profil de l'en-tête de la
capture identique au fichier. **Précharge de 7 s** à 90 % (5 s avant),
**puck screen** posé. Écran et sensors **1.2.1**. MPB015, ViCafé,
Philos 27, **7,5 g de mouture**. Boîtier de l'écran à 33,6 °C et 37,7 %.
Pas d'échantillon pour le TDS.

**Observé par David.** « Un peu amer, mais bon dans l'ensemble. » Le but
de l'infusion est de voir si la mise à l'échelle LM1 d'Adaptive v3
(`tmp/profiles/Adaptive v3.json`) a produit l'effet de chaque phase.

**Définitions.** Phases de la capture v4 : « pré-infusion » du script =
Compressing + Dripping, « montée » = Pressurize, « infusion » =
Extraction. Le script prend son seuil à 7,6 bar (limite de 8,6 bar
− 1 bar) ; 8 bar n'est touché qu'un instant, les temps « depuis 8 bar »
ne se comparent donc pas aux entrées précédentes. Les arrivées en tasse
et la durée se comptent depuis le début du remplissage.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression | Fin |
| --- | ---: | ---: | ---: | --- | --- |
| Précharge | 0,00 s | **7,09 s** | — | 0,53 bar | durée |
| Prefill (filling) | 7,09 s | 5,01 s | 20,1 ml (4,0 ml/s) | 0,56 → 0,30 bar | durée 5 s |
| Fill (filling) | 12,10 s | 5,92 s | 22,9 ml (3,9 ml/s) | 0,30 → 3,55 bar | pression ≥ 3 bar |
| Compressing (preinfusion) | 18,02 s | **0,71 s** | 1,2 ml | 4,22 → 4,01 bar (**max 4,63**) | débit ≤ 1,5 ml/s |
| Dripping (preinfusion) | 18,73 s | 6,09 s | 2,0 ml | 3,86 → **2,02 bar** | durée 6 s |
| Pressurize (ramp) | 24,82 s | 5,99 s | 8,4 ml | 2,02 → **6,99 bar** (max 7,11) | **durée 6 s** |
| Extraction (brew) | 30,81 s | 7,32 s | 12,0 ml (1,64 ml/s) | 7,11 → 7,00 bar (max 8,02) | 20 g (anticipation) |

- **Remplissage** : 4,1 à 4,3 ml/s pendant Prefill, 3,8 à 3,9 ml/s en fin
  de Fill, pompe de 34 à 48 %. Repères depuis son début : 1 bar à 8,31 s
  et 32,9 ml, 2 bar à 9,93 s et 39,4 ml (7,86 s, 30,9 ml et 10,13 s,
  39,4 ml avec Dark Chocolate le 9/12 à 8 h 41) : la galette se met en
  pression comme les précédentes. 3 bar franchis à 17,8 s ; la phase
  finit à **10,93 s et 43,0 ml**, à 3,55 bar, la pression montant alors
  de ≈ 3 bar/s.
- **Compressing** : à l'entrée, la pression est déjà à **4,22 bar**,
  1,2 bar au-dessus de la consigne, et monte à 4,63 bar. La commande
  tombe au plancher de la pompe (**15 %**, `pump_min_pct`), la vitesse de
  1 103 à 420 tr/min en 0,6 s. Le Digmesa ne compte plus d'impulsion
  après 18,33 s ; le débit des sorties de phase est borné par une
  impulsion (0,40 ml) divisée par le temps écoulé depuis la dernière, et
  passe sous 1,5 ml/s après ≈ 270 ms. La phase finit à 0,71 s sur ce
  débit, qui mesure le repli de la pompe et non la saturation de la
  galette (lecture du code, `control_flow_ml_s`). 3 bar ne sont jamais
  tenus.
- **Goutte** à 18,20 s (poids ≥ 0,3 g), **pendant Compressing**,
  11,10 s après le début du remplissage, à **43,8 ml** d'amont et
  4,63 bar (45,0 ml le 9/12 à 8 h 41).
- **Dripping** : consigne 0,1 bar, mais la pompe reste au plancher de
  15 % (330 à 410 tr/min) et le Digmesa compte encore 2,0 ml. La pression
  ne se relâche pas : **3,86 → 2,02 bar** en 6 s, par la seule galette.
  Poids en tasse de 1,0 à 3,8 g (+2,8 g).
- **Pressurize** : rampe de 0,1 à 9 bar en 4,9 s, limite de 1,75 g/s.
  Consigne de la rampe sous la pression réelle la première seconde, pompe
  au plancher ; ensuite la régulation passe à la limite de débit en tasse
  (`cup_flow`), alors que le débit en tasse reste sous 1,5 g/s. Sa
  consigne de pression (cascade) suit la rampe par un filtre de constante
  de temps 2 s et la pression suit cette consigne avec 1,2 à 1,9 bar de
  retard (5,45 bar de consigne contre 3,57 bar mesurés à 29,0 s ; 7,52
  contre 6,37 bar à 30,3 s). Pompe de 15 à 46 %. **7,7 bar ne sont pas
  atteints** : la phase finit sur sa durée de 6 s à 6,99 bar, 7,9 g en
  tasse.
- **Extraction** : consigne prise à la mesure d'entrée, **1,52 g/s**,
  1,545 g/s à l'arrêt (transition de 60 s). Débit en tasse sur le plateau
  du script **1,61 g/s**, 1,58 ml/s d'amont, pompe de 40 à 43 %.
  Pression de 7,11 bar à **8,02 bar** (32,72 s), puis en baisse régulière
  jusqu'à 7,00 bar à l'arrêt ; jamais à la limite de 8,6 bar. Régulation
  au script : limite de pression 1,0 s, débit en tasse 5,1 s.
- **Galette** (plateau du script, 32,91 à 37,98 s, 7,47 ± 0,35 bar) :
  **4,63 bar·s/g** ; fenêtres de 2 s de **4,90** (34,84 s) à
  **4,36 bar·s/g** en fin (4,88 au début), **perte de 11 %** (5,03 bar·s/g
  et 23 % sur le déclin de Dark Chocolate le 9/12 à 8 h 41).
- Seuil de 7,6 bar à 31,64 s, 0,83 s après le début d'Extraction,
  9,3 g en tasse ; de là à l'arrêt, 6,50 s à 1,60 g/s.
- **19,7 g à l'arrêt** (38,13 s, `weight >= 20 (anticipation)`),
  **20,6 g en poids final**, **0,9 g de gouttes**. **Ratio 2,74.** Du
  début du remplissage à l'arrêt : **31,04 s** (26,78 s le 9/12 à
  8 h 41).
- Arrivée en tasse, depuis le début du remplissage :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **09/12 15 h 11, Adaptive LM1** | 11,7 s | 21,4 s | 25,2 s | **30,1 s** |
  | 09/12 8 h 41, Dark Chocolate | 12,0 s | 15,4 s | 19,2 s | 25,5 s |

  Le premier gramme arrive au même moment ; les 4 g suivants prennent
  6 s de plus (Dripping et le début de Pressurize), puis 5 à 18 g passent
  en 8,8 s contre 10,1 s.

**Thermique.** NTC à 90,00 °C au départ, 90,01 °C à la fin de la
précharge, **91,98 °C à la fin du remplissage** (+1,97 °C), 92,94 °C à
la fin de Dripping, puis **+2,79 °C pendant Pressurize, chauffe coupée**,
95,73 °C au début d'Extraction. Pompe en marche, 89,99 à **95,85 °C** ;
94,45 °C à l'arrêt. **Tasse : 94,69 °C, +4,69 °C sur la consigne**
(+0,47 °C le 9/12 à 8 h 41, précharge de 5 s ; +2,83 à +3,69 °C pour les
Dark Chocolate à 8 s).

Énergie SSR par phase (table du rapport) : précharge **7,81 kJ**,
remplissage 12,18 kJ, pré-infusion 1,27 kJ, montée 0, infusion 0, soit
**21,26 kJ**, tous **avant la montée** (16,0 kJ le 9/12 à 8 h 41,
19,3 kJ le 8/12). Commande au plafond de 90 % de 0,5 à 18,9 s
(précharge, remplissage, Compressing) ; 3,5 % pendant Dripping (phase
sans impulsion du Digmesa) ; **0 de 24,8 s à l'arrêt** : le remboursement
de la précharge part avec Pressurize et la chauffe ne reprend pas avant
la fin.

**Routine** : guide ouvert à 89,12 °C ; rinçage de 5,0 s, 30,1 ml,
39,7 g, 8,98 bar. Retour à la consigne en 86,4 s (minimum de 80,9 °C).
Porte-filtre en place 806,4 s après la consigne ; préparation de
153,0 s. Tasse de 125,0 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; six phases | 1.2.1 / 1.2.1 ; identique @ `519c881` ; six phases : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,74 |
| Préparation | WDT, puck screen | rien de signalé : comme prévu |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 89,12 °C ; 86,4 s ; 806,4 s |
| Précharge | phase de 7,0 à 7,2 s ; SSR 7,0 à 7,5 kJ | 7,09 s ; **7,81 kJ** : 0,3 kJ au-dessus |
| Remplissage | Prefill de 5 s à 4 ml/s ; Fill fini sur 3 bar, 10 à 11 s et 40 à 45 ml depuis le début | 5,01 s à 4,0 ml/s ; fini sur 3 bar à 10,93 s et 43,0 ml : atteint |
| Compressing | 3 bar tenus ; durée et volume notés ; fin sur le débit | **4,22 à 4,63 bar, jamais 3** ; **0,71 s, 1,2 ml** ; fin sur le débit, mais par le repli de la pompe : non atteint |
| Mouillage | goutte : phase, temps et volume notés | Compressing ; 11,10 s ; 43,8 ml à 4,63 bar |
| Dripping | 6 s ; pression en fin et poids gagné notés | 6,09 s ; **2,02 bar** (pompe au plancher de 15 %) ; +2,8 g |
| Pressurize | 7,7 bar en ≈ 4 s, sauf limite de 1,75 g/s | **6,99 bar à l'échéance de 6 s** ; limite de débit en tasse aux commandes, débit sous 1,5 g/s : non atteint |
| Extraction | débit d'entrée et pression notés ; 8,6 bar au plus ; résistance et perte | 1,52 g/s ; 7,11 → 8,02 → 7,00 bar : atteint ; 4,63 bar·s/g, 4,90 → 4,36, perte de 11 % |
| Durée | du remplissage à l'arrêt : 35 à 45 s | **31,04 s** : sous la plage |
| Arrêt | 19,5 g ; final 20,0 à 20,6 g | 19,7 g ; 20,6 g : atteint |
| Chauffe | tasse entre +1 et +3 °C ; reprise après le remboursement notée | **+4,69 °C** : au-dessus ; **pas de reprise** (commande à 0 de 24,8 s à l'arrêt) |
| Mesures | si échantillon : TDS et extraction | pas d'échantillon |
| Tasse | au regard des quatre Dark Chocolate | « un peu amer, mais bon dans l'ensemble » |

**Lecture.**

- *Ce que la mise à l'échelle a fait, phase par phase, mesuré.* Les débits
  divisés par deux tiennent : 4 ml/s au remplissage, 3 bar vers 43 ml,
  comme estimé. L'Extraction se comporte comme l'Adaptive d'origine le
  veut : débit pris à l'entrée (1,52 g/s), tenu à 1,6 g/s, pression qui
  descend de 8,0 à 7,0 bar quand la galette s'ouvre, sans toucher la
  limite. Le poids de fin de 20 g et l'anticipation de 0,5 g tombent
  juste. En revanche, les trois phases du milieu n'ont pas fait ce que
  leurs consignes décrivent : Compressing n'a ni tenu 3 bar ni duré,
  Dripping n'a pas relâché la pression, Pressurize n'a pas atteint
  7,7 bar. Rien de cela ne tient au facteur d'échelle : ce sont des
  écarts entre la façon dont Gaggimate et notre moteur exécutent ces
  consignes.
- *Compressing : dépassement du remplissage, puis plancher de pompe,
  mesuré.* Le remplissage à 4 ml/s arrive sur 3 bar quand la pression
  monte de ≈ 3 bar/s ; avec la confirmation de la sortie sur pression et
  l'inertie de la pompe, Compressing commence à 4,2 bar. La pompe ne
  descend pas sous 15 %, la pression ne revient pas à 3 bar, et la
  sortie « débit ≤ 1,5 ml/s » se déclenche sur l'absence d'impulsions
  (lecture du code). La phase censée saturer la galette à pression
  tenue a duré 0,7 s.
- *Dripping : la pompe ne s'arrête pas, mesuré.* Une consigne de 0,1 bar
  laisse la pompe au plancher ; la galette se vide seule, de 3,9 à
  2,0 bar en 6 s, 2,8 g en tasse. Dans les faits, c'est une
  pré-infusion à pression déclinante de 4 à 2 bar, pas une pause
  relâchée. Le format de profil sait arrêter la pompe (`"control":
  "off"`, « pompe arrêtée »).
- *Pressurize : la cascade de débit en tasse freine la rampe, mesuré et
  lu dans le code.* La goutte étant passée, la limite de 1,75 g/s devient
  une limite en tasse, régulée par une cascade dont la consigne de
  pression suit la rampe avec un filtre de 2 s. Elle prend la main dès
  26,0 s, débit en tasse encore nul, et la pression reste 1,2 à 1,9 bar
  derrière. La rampe vers 9 bar (au lieu de 11) n'a donc pas compté :
  la phase s'est arrêtée à 7,0 bar sur sa durée.
- *Durée plus courte que prévu, mesuré.* 31 s au lieu de 35 à 45 : la
  compression de quelques secondes attendue n'a pas eu lieu, et 8 g
  étaient en tasse au début de l'Extraction, qui n'a duré que 7,3 s.
- *Tasse chaude : l'énergie arrive pour un débit qui s'arrête, mesuré.*
  La loi au débit tient la chauffe au plafond tout le remplissage, comme
  si l'écoulement continuait ; il s'arrête 0,7 s après la fin du
  remplissage, et la pause dure ensuite 6 s. Les
  21,3 kJ sont tous passés avant la montée et la NTC prend encore
  +2,8 °C pendant Pressurize, chauffe coupée, avant les 12 g de
  l'Extraction. Sur trois infusions, l'écart en tasse suit l'énergie
  passée avant la montée : 16,0 kJ → +0,47 °C, 19,3 kJ → +2,83 °C,
  21,3 kJ → +4,69 °C, ≈ 0,7 à 0,9 °C par kJ (estimé, profils différents).
  Gaggimate passe à 88 °C dès Compressing ; ici, l'Extraction coule vers
  94,5 à 95,8 °C à la NTC.
- *Goût, hypothèse.* Deux tasses « un peu amères » encadrent les Dark
  Chocolate « très bon » à « excellent » : la plus froide (+0,47 °C) et
  celle-ci, la plus chaude (+4,69 °C). Le sens est l'usage ici (eau plus
  chaude, plus d'amertume). Profil, précharge et puck screen ont changé
  ensemble : rien ne sépare leur part dans le goût.

**Décision** (David). **Fill fini sur 2 bar** (3 bar avant) et **Dripping
pompe arrêtée** (`"control": "off"`, consigne de 0,1 bar avant) :
`profiles/adaptive-lm1.json` @ `42da617`, chargé dans la machine le 9/12
après l'analyse (`profile load` : relu, identique). **Précharge de 5 s** à
90 % (`configs/261209-154123.json`, schéma 15 ; seul changement depuis
`configs/261209-095037.json`). Puck screen gardé. 1.2.1, MPB015, ViCafé,
Philos 27, 7,5 g. TDS seulement si David garde un échantillon.

*Trois changements à la fois.* Les deux changements de profil portent sur
l'hydraulique avant Pressurize ; la précharge porte sur la thermique. Le
remplissage plus court et la pause pompe arrêtée ne changent presque pas
l'énergie passée avant la montée (≈ 0,9 kJ de moins au remplissage, repris
par Compressing à 90 % ; Dripping déjà à 3,5 %) : l'écart en tasse se lit
sur la précharge, estimé. Rien ne sépare leurs effets sur le goût.

*Attendus estimés.*

- *Fill à 2 bar.* Ici, 2 bar à 9,93 s et 39,4 ml depuis le début du
  remplissage, la pression montant de 1,15 bar/s (2,54 bar/s à 3 bar).
  Avec les ≈ 0,5 s de montée qui ont suivi la sortie cette fois
  (confirmation de 150 ms et ralentissement de la pompe), pic vers 2,6 à
  2,8 bar : Compressing commence sous sa consigne et doit remonter à
  3 bar. Sa durée ne s'estime pas : c'est la mesure attendue.
- *Dripping pompe arrêtée.* La pression ne descend que par la galette :
  plus bas qu'avec la pompe au plancher (2,02 bar en fin), vers 1 bar sans
  certitude. Pressurize part alors plus près du début de sa rampe
  (0,1 bar).
- *Pressurize.* Le retard de la cascade de débit en tasse (filtre de
  2 s) ne change pas : la phase peut encore finir sur ses 6 s sous
  7,7 bar.
- *Précharge de 5 s.* ≈ 2,2 kJ de moins (1,10 kJ/s cette fois), soit
  ≈ 19,1 kJ avant la montée ; à 0,7 à 0,9 °C par kJ, tasse vers +2,7 à
  +3,2 °C (Dark Chocolate « très bon » à « excellent » entre +2,8 et
  +3,7 °C). Le 9/12 à 8 h 41, 5 s avaient donné +0,47 °C avec Dark
  Chocolate, dont l'écoulement emporte la chaleur sans pause.

Ces attendus restent ceux d'Adaptive LM1 @ `42da617` quand il reviendra ;
la décision suivante le remplace pour la prochaine infusion.

**Décision révisée** (David, après lecture de la fiche d'Adaptive v3 et de
celle d'Automatic Pro v3). Adaptive vise les torréfactions claires à
moyennes ; la fiche d'Automatic Pro recommande **Classic** pour les grains
foncés, avec 90 à 93 °C et un ratio de 1:1,5 à 1:2. Prochaine infusion en
**« Classic LM1 »** : `profiles/classic-lm1.json` @ `f31e856`, importé de
`tmp/profiles/Classic [Automatic Pro] v3.6.json` (18 g en 58 mm, 93 °C)
par `coffeetool profile import` puis remanié, et chargé dans la machine le
9/12 (`profile load` : relu, identique). Précharge de 5 s
(`configs/261209-154123.json`), puck screen, 1.2.1, MPB015, ViCafé,
Philos 27, 7,5 g.

*Mise à l'échelle.* Débits et volumes pompés × 0,5 (surface du LM1) ;
poids × 7,5 / 18 ; condition « 36 g » retirée, la fin reste le **ratio
de 1:2, soit 15 g** ; anticipation de 0,5 g (l'import en mettait 1,0 sur
36 g) ; une seule température de **90 °C**. Le débit des profils Gaggimate
est estimé par un modèle de leur pompe vibratoire (puissance et
pression) ; notre Digmesa le mesure. Après la goutte, le débit des phases
ramp et brew est le débit en tasse (g/s) : la sortie « débit ≥ 4 ml/s »
d'Extraction Start devient « débit en tasse ≥ 2 g/s » (≈ deux fois la
consigne d'extraction : la galette s'ouvre) et les consignes d'extraction
sont en g/s.

| # | Phase | Kind | Consigne | Fin |
| --- | --- | --- | --- | --- |
| 1 | Stabilize | filling | pompe arrêtée | pression ≤ 0,7 bar ; 4 s |
| 2 | Fill Headspace | filling | 3 ml/s, ≤ 2 bar | pression ≥ 1 bar ; 20 s |
| 3 | Start Saturate | preinfusion | 1,5 ml/s, ≤ 2 bar | 1,7 g ; débit ≤ 0,5 ml/s ; 10 ml pompés ; 10 s |
| 4 | Stabilize Saturate | preinfusion | 3 ml/s, ≤ 1,8 bar | 1,7 g ; débit ≥ 0,7 ml/s ; 1 s |
| 5 | Extraction Start | ramp | rampe vers 9 bar en 5 s, ≤ 3 g/s | 5 ml pompés ; débit en tasse ≥ 2 g/s ; 1,8 g ; 5 s |
| 6 | Stabilize Extraction | brew | 1,2 g/s depuis la mesure, en 1 s ; ≤ 9 bar | 2 s |
| 7 | Extraction | brew | 1,2 → 1,1 g/s en 40 s ; ≤ 9 bar | ratio ≥ 2 (15 g) ; 90 s |

*Plusieurs changements à la fois, voulu.* Profil, poids cible (15 g au
lieu de 20) et précharge (5 s au lieu de 7) changent ensemble ; rien ne
séparera leurs effets sur le goût. Le ratio et la température sont les
deux leviers que la fiche donne contre l'amertume.

*Attendus estimés.*

- *Stabilize* finit tout de suite : la pression au départ est sous
  0,7 bar (0,53 bar cette fois).
- *Fill Headspace.* 1 bar vers 33 ml d'amont, comme les deux dernières
  infusions (32,9 et 30,9 ml), soit ≈ 10 à 12 s à 3 ml/s.
- *Start Saturate.* Fin sur 1,7 g en tasse ou sur la pompe au plancher
  sous 2 bar (débit ≤ 0,5 ml/s : plus d'impulsion du Digmesa depuis
  0,8 s ; la pompe à 15 % débitait 0,33 ml/s à 2–4 bar pendant Dripping),
  en 3 à 7 s. Le seuil de 0,5 ml/s n'a jamais servi : sa sortie est à
  vérifier.
- *Stabilize Saturate* et *Extraction Start* sont courts (≤ 1 s et
  ≤ 5 s) ; la rampe finira sur le poids ou les 5 ml pompés bien avant
  9 bar, et le retard de la cascade vu le 9/12 à 15 h 11 devrait peu
  compter.
- *Extraction.* 1,1 à 1,2 g/s en tasse ; la galette au chiffre 27 passait
  1,6 g/s à 7 à 8 bar, donc pression sous 9 bar, probablement 5 à
  7,5 bar, en baisse quand la galette s'ouvre. ≈ 12 s de 2 à 15 g.
- *Durée* : ≈ 30 à 35 s du début du remplissage à l'arrêt.
- *Chauffe.* Précharge de 5 s, ≈ 5,5 kJ. La saturation lente (1,5 ml/s,
  puis pompe au plancher) n'a jamais été mesurée sous la loi au débit :
  tasse estimée entre +1,5 et +4 °C, sans plus de précision.

**Prochaine infusion** : Classic LM1, précharge de 5 s, puck screen,
15 g.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/classic-lm1.json` @ `f31e856`, **précharge 5 s à 90 %**, puck screen, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; sept phases |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 5,0 à 5,2 s ; SSR 5,2 à 5,7 kJ |
| Stabilize | finie sur la pression en moins de 0,2 s |
| Fill Headspace | 3 ± 0,3 ml/s ; fin sur 1 bar entre 9 et 13 s, 28 à 36 ml |
| Start Saturate | 2 bar au plus ; **condition de fin, durée et volume pompé notés** (attendu 3 à 7 s) ; pas à 10 s |
| Mouillage | goutte : phase, temps et volume d'amont notés |
| Stabilize Saturate | 1 s au plus ; condition de fin notée |
| Extraction Start | 5 s au plus ; condition de fin et pression en fin de phase notées |
| Extraction | **1,05 à 1,25 g/s** en tasse ; pression sous 9 bar, notée au début et à la fin ; résistance et perte de la fenêtre glissante |
| Durée | du remplissage à l'arrêt : 28 à 38 s |
| Arrêt | 14,5 à 14,8 g ; final 15,0 à 15,6 g ; ratio 2,0 à 2,1 |
| Chauffe | tasse entre +1,5 et +4 °C, notée ; SSR avant la montée et reprise de la chauffe notées |
| Mesures | si échantillon : TDS et extraction |
| Tasse | au regard de cette infusion (« un peu amer, mais bon dans l'ensemble », 1:2,74, +4,69 °C) |

**Décision révisée** (David, 10/12). 15 g, c'est trop peu dans la tasse,
même si le goût est bon : les cafés appréciés font 20 à 22 g. Rien dans
Classic LM1 n'empêche un ratio plus long (l'Extraction règle le débit en
tasse et peut durer 90 s) ; le 1:2 est le conseil de goût de la fiche
d'Automatic Pro pour les grains foncés. Sans lui, Classic perd la raison
pour laquelle on l'a choisi, alors que Dark Chocolate a donné « très bon »
à « excellent » à 20 g, et que sa seule tasse trop amère (9/12 à 8 h 41)
était sortie 2,4 °C plus froide, avec une précharge de 5 s. Classic LM1
n'a pas été infusé.

Prochaine infusion en **Dark Chocolate** : `profiles/dark-chocolate.json`
@ `f0a8d87`, chargé le 10/12 (`profile load` : relu, identique), précharge
remise à **8 s** par David (`configs/261210-092823.json`, seul changement
par rapport à `261209-154123`). Puck screen gardé : ce sera la première
Dark Chocolate avec lui. Il réduit l'espace de tête ; avec Adaptive LM1,
3 bar étaient atteints vers 43 ml. Le remplissage de Dark Chocolate finit
sur 10 s, ≈ 39 ml : la pression en fin de remplissage devrait être un peu
plus haute que les 2,05 à 2,26 bar sans puck screen (hypothèse).

**Prochaine infusion** : Dark Chocolate, précharge de 8 s, puck screen.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, **précharge 8 s à 90 %**, **puck screen**, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, puck screen |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,4 à 9,3 kJ |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; **pression de fin notée** (attendu 2,2 à 3,2 bar, au-dessus des 2,05 à 2,26 bar sans puck screen) |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 43 à 45 ml, +1 à +1,3 s) |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,2 à 1,4 g/s à 5,4 bar |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g ; ratio 2,67 à 2,75 |
| Chauffe | tasse entre +2,5 et +4 °C sur 90 °C (Dark Chocolate à 8 s : +2,83 à +3,7 °C), au regard de la durée sur le groupe |
| Mesures | si échantillon : TDS et extraction, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46, précharge de 8 s) |
| Tasse | au regard des Dark Chocolate « très bon » à « excellent » à 8 s, et de celle du 9/12 à 8 h 41 (5 s, un peu trop amère) |

### 10 décembre, 9 h 48 — `261210-095031`

**Contexte.** Cinquième infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. **Précharge de 8 s** à 90 % (5 s le 9/12 à
8 h 41, dernière Dark Chocolate), seul changement par rapport au 9/12 à
8 h 41 ; **sans puck screen** (prévu avec, David ne l'a pas posé) :
mêmes réglages que le 8/12 à 14 h 17 (« excellent »). Écran
et sensors **1.2.1**. MPB015, ViCafé, Philos 27, **7,5 g de mouture**.
Boîtier de l'écran à 35,2 °C et 32,0 %. Pas de TDS.

**Observé par David.** « **Excellent café**. »

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
18,10 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | **8,08 s** | — | 0,41 → 0,47 bar |
| Remplissage (Soft Soak) | 8,08 s | 10,02 s | 39,4 ml (3,93 ml/s) | 0,47 → **2,09 bar** |
| Montée (Cocoa Peak) | 18,10 s | 8,47 s | 16,5 ml (1,94 ml/s) | 2,09 → 8,77 bar (max 8,81) |
| Infusion (Lever Decline) | 26,57 s | 9,44 s | 10,4 ml (1,11 ml/s) | 8,77 → 5,41 bar |

- **Remplissage** fini à l'échéance de 10 s, à 2,09 bar (2,01 bar au
  dernier échantillon de la phase ; 2,05 bar le 9/12 à 8 h 41, 2,26 bar le
  8/12 à 14 h 17). Repères depuis son début : 1 bar à 7,60 s et 29,7 ml
  (7,86 s, 30,9 ml le 9/12 ; 7,20 s, 28,5 ml le 8/12), 2 bar à 9,84 s et
  38,6 ml (10,13 s, 39,4 ml ; 9,67 s, 38,2 ml). La galette se met en
  pression entre les deux infusions précédentes.
- **Goutte** à 19,38 s, **+1,28 s** dans la montée, à **44,6 ml** d'amont
  et 4,25 bar (45,0 ml et +1,30 s le 9/12 ; 43,4 ml et +0,98 s le 8/12).
- **8 bar à 20,90 s, +2,80 s** après le début de la montée, 1,9 g en
  tasse. Pression maximale **8,81 bar** à 23,45 s. Montée finie à 8 g en
  8,47 s (7,69 ; 7,11 ; 7,54 et 8,88 s).
- **Infusion** : déclin de 8,77 à 5,41 bar, pompe à 33–39 % sur le
  plateau du script. Régulation au script : pression 5,8 s, débit en
  tasse 3,2 s (2,6 ; 1,7 ; 3,1 et 2,6 s).
- **Galette sur le déclin** (script, 28,65 à 35,89 s, 6,26 ± 0,87 bar,
  1,19 g/s, 1,11 ml/s) : **5,26 bar·s/g** (5,03 le 9/12, 4,75 le 8/12,
  5,28 deux fois le 7/12) ; fenêtres de 2 s de **6,17** (29,76 s ; 6,15
  à la première) à **4,55 bar·s/g** en fin (5,75 → 4,44 ; 5,36 → 4,16 ;
  6,09 → 4,61 ; 6,17 → 4,62), perte de 26 %, soit ≈ 1,19 g/s à 5,41 bar.
- Temps à ≥ 8 bar : 7,75 s (7,14 ; 6,02 ; 6,33 et 7,70 s). Depuis 8 bar :
  **15,11 s, 1,17 g/s** en tasse, 1,12 ml/s d'amont (13,97 s, 1,26 g/s le
  9/12 ; 12,33 s, 1,36 g/s le 8/12 ; 13,55 s, 1,22 g/s et 15,09 s,
  1,17 g/s le 7/12).
- **19,5 g à l'arrêt** (36,01 s, `weight >= 20 (anticipation)`),
  **20,2 g en poids final**, **0,7 g de gouttes**. **Ratio 2,70.** Du
  début du remplissage à l'arrêt : **27,93 s** (26,78 ; 25,41 ; 26,93 et
  28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **10/12 9 h 48, Dark Chocolate, précharge 8 s** | 2,0 s | 5,9 s | 9,9 s | **16,7 s** |
  | 09/12 8 h 41, Dark Chocolate, précharge 5 s | 1,9 s | 5,3 s | 9,1 s | 15,4 s |
  | 08/12 14 h 17, Dark Chocolate | 1,7 s | 5,0 s | 8,4 s | 14,4 s |
  | 07/12 14 h 17, Dark Chocolate | 1,4 s | 5,0 s | 9,1 s | 15,6 s |
  | 07/12 9 h 46, Dark Chocolate | 2,4 s | 6,4 s | 10,4 s | 17,0 s |

**Thermique.** NTC à 89,97 °C au départ, 90,02 °C à la fin de la
précharge, **92,97 °C à la fin du remplissage** (91,10 °C le 9/12,
92,79 °C le 8/12, 93,04 °C le 7/12 à 14 h 17), **−0,08 °C pendant la
montée** (−0,89 °C le 9/12, −0,34 °C le 8/12), 92,88 °C au début de
l'infusion. Pompe en marche, 90,03 à **93,09 °C** (90,09 à 91,26 °C le
9/12, 89,97 à 93,26 °C le 8/12) ; 92,36 °C à l'arrêt. **Tasse :
92,82 °C, +2,82 °C sur la consigne** (+0,47 °C le 9/12, +2,83 °C le 8/12,
+3,15 et +3,69 °C le 7/12).

Énergie SSR par phase (table du rapport) : précharge **8,36 kJ**,
remplissage 10,88 kJ, montée 0,47 kJ, infusion 0,67 kJ, purge 0,00 kJ,
soit **20,4 kJ** (19,3 kJ le 9/12, 19,6 kJ le 8/12) ; **19,2 kJ avant la
montée** (16,0 kJ le 9/12, 19,3 kJ le 8/12). Commande : 698 %·s à la
précharge, 902 au remplissage, 35 à la montée, 53 à l'infusion (283 le
9/12) : la NTC reste au-dessus de la consigne jusqu'à l'arrêt, la
chauffe reprend à peine.

**Routine** : guide ouvert à 90,07 °C ; rinçage de 5,0 s, 30,1 ml,
31,7 g, 0,51 bar. Retour à la consigne en 0,0 s (minimum de 84,7 °C).
Porte-filtre en place **977,3 s** après la consigne (809,3 s le 9/12,
890,0 s le 8/12) ; préparation de 115,2 s. Tasse de 115,1 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` ; trois phases : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | 7,5 g ; ratio 2,70 |
| Préparation | WDT, puck screen | **sans puck screen** |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | 90,07 °C ; 0,0 s ; 977,3 s |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,4 à 9,3 kJ | 8,08 s ; 8,36 kJ : atteint (0,04 kJ sous la plage) |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin notée (attendu 2,2 à 3,2 bar) | 3,93 ml/s ; 10,02 s ; 39,4 ml ; **2,09 bar** : sous la plage, mais l'attendu supposait le puck screen ; 2,05 à 2,26 bar les infusions précédentes sans lui |
| Mouillage | goutte : volume d'amont et temps dans la montée notés | 44,6 ml ; +1,28 s |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,8 bar ; 8 g entre 7 et 9,5 s | +2,80 s ; 8,81 bar ; 8,47 s : atteint |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,2 à 1,4 g/s à 5,4 bar | 6,15 → 4,55 bar·s/g ; ≈ 1,19 g/s : atteint, en bas de la plage de débit |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s | 9,44 s ; 15,11 s : atteint |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s | 27,93 s : atteint |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g ; ratio 2,67 à 2,75 | 19,5 g ; 0,7 g ; 20,2 g ; 2,70 : atteint |
| Chauffe | tasse entre +2,5 et +4 °C sur 90 °C | **+2,82 °C** après 977 s sur le groupe : atteint |
| Mesures | si échantillon : TDS et extraction | pas d'échantillon |
| Tasse | au regard des Dark Chocolate « très bon » à « excellent » à 8 s, et de celle du 9/12 à 8 h 41 | **excellent** |

**Lecture.**

- *La tasse du 8/12 retrouvée, mesuré.* Même chauffe (+2,82 contre
  +2,83 °C, NTC à 92,97 contre 92,79 °C à la fin du remplissage), même
  poids et ratio (20,2 g, 2,70 contre 20,4 g, 2,72), même jugement. La
  galette est un peu plus résistante (5,26 contre 4,75 bar·s/g) et
  l'infusion plus lente (18 g à 16,7 s de la montée contre 14,4 s),
  dans la plage des cinq Dark Chocolate, sans effet sur le goût.
- *Précharge et amertume, mesuré sur une infusion de chaque côté.* Seule
  la précharge sépare cette infusion de celle du 9/12 à 8 h 41 : 8 s
  donnent +2,82 °C et « excellent », 5 s donnaient +0,47 °C et « un peu
  trop amère ». L'amertume du 9/12 vient vraisemblablement de la tasse
  trop froide ; la galette (5,26 contre 5,03 bar·s/g) et le débit
  (1,17 contre 1,26 g/s depuis 8 bar) changent peu.
- *Puck screen, pas testé.* La pression de fin de remplissage (2,09 bar)
  est celle des infusions sans lui ; l'attendu de 2,2 à 3,2 bar, qui le
  supposait, ne se vérifie pas ici. Avec Adaptive LM1 et le puck screen,
  3 bar arrivaient vers 43 ml ; ramené aux 39 ml de Soft Soak, cela
  laisse ≈ 2 à 2,5 bar (estimé) : son effet sur le remplissage peut
  être faible.
- *Chauffe pendant l'écoulement, mesuré.* 0,67 kJ à l'infusion (2,72 kJ
  le 9/12) : avec 8 s de précharge, la NTC reste au-dessus de 90 °C
  jusqu'à l'arrêt, et la loi de chauffe n'a presque rien à rendre.

**Décision** (David). Dark Chocolate à l'identique, **avec puck screen**,
seul changement : deux tasses « excellent » sans lui (8/12 à 14 h 17 et
cette infusion) servent de référence pour juger son effet.

**Prochaine infusion** : Dark Chocolate, précharge de 8 s, puck screen.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, **précharge 8 s à 90 %**, **puck screen**, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose |
| Préparation | WDT, **puck screen** |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,3 à 9,0 kJ |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; **pression de fin et repères 1 et 2 bar notés** (sans puck screen : 2,05 à 2,26 bar, 2 bar à 38,2 à 39,4 ml ; avec, estimé 2,0 à 2,5 bar) |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 43,4 à 45,0 ml, +1,0 à +1,3 s) |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,85 bar ; 8 g entre 7 et 9,5 s |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,15 à 1,4 g/s à 5,4 bar |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g ; ratio 2,67 à 2,75 |
| Chauffe | tasse entre +2,3 et +3,8 °C sur 90 °C (+2,82 et +2,83 °C aux deux dernières à 8 s), au regard de la durée sur le groupe |
| Mesures | si échantillon : TDS et extraction, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46, précharge de 8 s) |
| Tasse | au regard des deux « excellent » à 8 s sans puck screen (8/12 à 14 h 17, cette infusion) : ce que le puck screen change |

### 10 décembre, 14 h 07 — `261210-141009`

**Contexte.** Sixième infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. Précharge de 8 s à 90 %. **Sans puck
screen** (prévu avec, oublié) : mêmes réglages que le 10/12 à 9 h 48 et
le 8/12 à 14 h 17. Écran et sensors **1.2.1**. MPB015, ViCafé, Philos 27,
**7,5 g de mouture, non pesée** : depuis le soufflet du moulin, le poids
moulu suit celui des grains et David ne pèse plus la mouture ; la dose a pu
être un peu plus faible (7,45 g plutôt que 7,5 g, selon lui). Boîtier de l'écran à 32,2 °C et 36,6 %. **TDS 7,62 %**
(indice 1,34653, prisme 24,8 °C, échantillon 25,0 °C), **extraction
21,0 %** (7,62 % × 20,6 g, dernier poids de la capture, / 7,5 g).

**Observé par David.** « Très bon café » ; puck screen oublié ; « la
galette était un peu dégradée dans le panier ».

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
18,15 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,04 s | — | 0,52 → 0,58 bar |
| Remplissage (Soft Soak) | 8,04 s | 10,11 s | 39,0 ml (3,85 ml/s) | 0,58 → **2,62 bar** |
| Montée (Cocoa Peak) | 18,15 s | **6,37 s** | 14,1 ml (2,21 ml/s) | 2,62 → 8,84 bar (max 8,85) |
| Infusion (Lever Decline) | 24,52 s | 8,55 s | 10,4 ml (1,22 ml/s) | 8,84 → 5,43 bar |

- **Remplissage** fini à l'échéance de 10 s, à **2,62 bar** (2,46 bar au
  dernier échantillon de la phase ; 2,09 bar le 10/12 à 9 h 48, 2,05 le
  9/12, 2,26 le 8/12). Repères depuis son début : 1 bar à **6,99 s et
  27,3 ml** (7,60 s, 29,7 ml à 9 h 48 ; 7,86 s, 30,9 ml le 9/12 ; 7,20 s,
  28,5 ml le 8/12), 2 bar à **9,34 s et 36,5 ml** (9,84 s, 38,6 ml ;
  10,13 s, 39,4 ml ; 9,67 s, 38,2 ml). La galette se met en pression plus
  tôt que dans les trois infusions précédentes, toutes sans puck screen.
- **Goutte** (0,3 g) au premier échantillon de la montée, 18,15 s,
  **+0,00 s**, à **39,0 ml** d'amont et 2,62 bar (44,6 ml et +1,28 s à
  9 h 48 ; 45,0 ml et +1,30 s le 9/12 ; 43,4 ml et +0,98 s le 8/12) : le
  café arrive ≈ 5 ml plus tôt.
- **8 bar à 21,05 s, +2,90 s** après le début de la montée, **3,4 g** en
  tasse (1,9 g à 9 h 48). Pression maximale 8,85 bar à 23,08 s. Montée
  finie à 8 g en **6,37 s** (8,47 ; 7,69 ; 7,11 ; 7,54 et 8,88 s).
- **Infusion** : déclin de 8,84 à 5,43 bar, pompe à 33–39 % sur le
  plateau du script. Régulation au script : pression 5,6 s, débit en
  tasse 1,8 s (3,2 s à 9 h 48).
- **Galette sur le déclin** (script, 26,61 à 32,85 s, 6,41 ± 0,87 bar,
  1,35 g/s, 1,16 ml/s) : **4,75 bar·s/g** (5,26 à 9 h 48, 5,03 le 9/12,
  4,75 le 8/12, 5,28 deux fois le 7/12) ; fenêtres de 2 s de **5,44**
  (27,65 s, et à la première) à **4,05 bar·s/g** en fin (6,15 → 4,55 ;
  5,75 → 4,44 ; 5,36 → 4,16 ; 6,09 → 4,61 ; 6,17 → 4,62), perte de 25 %,
  soit ≈ 1,34 g/s à 5,43 bar.
- Temps à ≥ 8 bar : 5,56 s (7,75 ; 7,14 ; 6,02 ; 6,33 et 7,70 s). Depuis
  8 bar : **12,01 s, 1,35 g/s** en tasse, 1,27 ml/s d'amont (15,11 s,
  1,17 g/s à 9 h 48 ; 13,97 s, 1,26 g/s le 9/12 ; 12,33 s, 1,36 g/s le
  8/12).
- **19,6 g à l'arrêt** (33,06 s, `weight >= 20 (anticipation)`),
  **20,7 g en poids final**, **1,1 g de gouttes**. **Ratio 2,76.** Du
  début du remplissage à l'arrêt : **25,02 s** (27,93 ; 26,78 ; 25,41 ;
  26,93 et 28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **10/12 14 h 07, sans puck screen, galette dégradée** | **1,0 s** | **4,1 s** | **7,8 s** | **13,7 s** |
  | 10/12 9 h 48, Dark Chocolate, précharge 8 s | 2,0 s | 5,9 s | 9,9 s | 16,7 s |
  | 09/12 8 h 41, Dark Chocolate, précharge 5 s | 1,9 s | 5,3 s | 9,1 s | 15,4 s |
  | 08/12 14 h 17, Dark Chocolate | 1,7 s | 5,0 s | 8,4 s | 14,4 s |
  | 07/12 14 h 17, Dark Chocolate | 1,4 s | 5,0 s | 9,1 s | 15,6 s |
  | 07/12 9 h 46, Dark Chocolate | 2,4 s | 6,4 s | 10,4 s | 17,0 s |

**Thermique.** NTC à 90,01 °C au départ, 90,03 °C à la fin de la
précharge, **92,21 °C à la fin du remplissage** (92,97 °C à 9 h 48,
92,79 °C le 8/12), **−0,69 °C pendant la montée** (−0,08 °C à 9 h 48),
91,52 °C au début de l'infusion. Pompe en marche, 90,03 à 92,58 °C
(90,03 à 93,09 °C à 9 h 48) ; 91,17 °C à l'arrêt. **Tasse : 91,79 °C,
+1,79 °C sur la consigne** (+2,82 °C à 9 h 48, +0,47 °C le 9/12,
+2,83 °C le 8/12).

Énergie SSR par phase (table du rapport) : précharge 8,39 kJ,
remplissage 10,69 kJ, montée 0,08 kJ, infusion 0,00 kJ, purge 0,00 kJ,
soit **19,2 kJ** (20,4 kJ à 9 h 48) ; **19,1 kJ avant la montée**
(19,2 kJ à 9 h 48). Commande : 707 %·s à la précharge, 910 au
remplissage, 0 à la montée et à l'infusion. La même énergie qu'à 9 h 48
fait monter la NTC de 2,2 °C au lieu de 3,0 °C.

**Routine** : guide ouvert à **86,07 °C, sous la consigne** (90,07 °C à
9 h 48) ; rinçage de 5,1 s, 30,1 ml, 29,4 g, 0,22 bar, NTC 88,3 → 88,0 °C.
Retour à la consigne en **184,8 s** (minimum de **79,7 °C** ; 0,0 s et
84,7 °C à 9 h 48). Porte-filtre en place **536,4 s** après la consigne
(977,3 s à 9 h 48, 809,3 s le 9/12, 890,0 s le 8/12) ; préparation de
115,8 s. Tasse de 114,8 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases | 1.2.1 / 1.2.1 ; identique @ `f0a8d87` ; trois phases : atteint |
| Moulin, dose | chiffre 27 ; 7,5 g ; ratio = poids final / dose | **7,5 g non pesés** ; ratio 2,76 (2,78 à 7,45 g) |
| Préparation | WDT, **puck screen** | **sans puck screen** (oublié) : non atteint ; l'effet du puck screen n'est pas testé |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | **86,07 °C** ; 184,8 s (minimum 79,7 °C) ; 536,4 s |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,3 à 9,0 kJ | 8,04 s ; 8,39 kJ : atteint |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin et repères 1 et 2 bar notés (sans puck screen : 2,05 à 2,26 bar, 2 bar à 38,2 à 39,4 ml) | 3,85 ml/s ; 10,11 s ; 39,0 ml : atteint ; **2,62 bar**, 1 bar à 27,3 ml, **2 bar à 36,5 ml** : au-dessus de la plage sans puck screen |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 43,4 à 45,0 ml, +1,0 à +1,3 s) | **39,0 ml ; +0,00 s** : plus tôt que la plage |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,85 bar ; 8 g entre 7 et 9,5 s | +2,90 s ; 8,85 bar ; **8 g en 6,37 s** : 8 g non atteint (trop tôt) |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,2 et 6,2 → 4,6 bar·s/g ; 1,15 à 1,4 g/s à 5,4 bar | 5,44 → **4,05** bar·s/g ; ≈ 1,34 g/s : fin juste sous la plage, débit dans la plage |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s | 8,55 s ; 12,01 s : atteint, en bas des plages |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s | 25,02 s : atteint, en bas de la plage |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,1 g ; final 20,0 à 20,6 g ; ratio 2,67 à 2,75 | 19,6 g ; **1,1 g** ; **20,7 g** ; **2,76** : arrêt atteint, gouttes, final et ratio juste au-dessus |
| Chauffe | tasse entre +2,3 et +3,8 °C sur 90 °C, au regard de la durée sur le groupe | **+1,79 °C** après 536 s sur le groupe : non atteint |
| Mesures | si échantillon : TDS et extraction, au regard de 7,65 % et 20,5 % (7/12 à 9 h 46) | 7,62 % ; 21,0 % |
| Tasse | au regard des deux « excellent » sans puck screen : ce que le puck screen change | pas de puck screen ; « très bon » |

**Lecture.**

- *Puck screen, toujours pas testé.* Cette infusion est une troisième
  Dark Chocolate à 8 s sans lui, pas une comparaison.
- *Galette moins régulière, mesuré, cause estimée.* La pression monte
  plus tôt au remplissage (2 bar à 36,5 ml contre 38,2 à 39,4 ml), mais
  le café arrive plus tôt (39,0 ml contre 43,4 à 45,0 ml), la galette
  tient moins sur le déclin (4,75 contre 5,26 bar·s/g à 9 h 48, jusqu'à
  4,05 en fin) et 18 g arrivent 3,0 s plus tôt qu'à 9 h 48, 0,7 s plus
  tôt que la plus rapide des cinq autres. Une galette qui se met plus
  vite en pression et laisse pourtant passer le café plus tôt va avec un
  passage préférentiel, et avec la galette « un peu dégradée » vue par
  David (estimé) ; la capture ne dit pas si l'absence du puck screen en
  est la cause, ou la préparation : les deux « excellent » sans lui
  n'avaient pas ce profil.
- *Dose, non mesurée.* La mouture n'a pas été pesée. Ramenée à la dose
  proportionnellement, comme le fait le script, 7,45 g au lieu de 7,5 g ne
  retire que 0,7 % de résistance (estimé), loin des 10 % d'écart avec
  9 h 48 : il faudrait ≈ 0,7 g de moins pour les expliquer à ce compte.
  L'effet réel d'une dose plus faible (galette plus basse, plus d'espace
  sous la douche) peut dépasser la proportion ; rien ici ne le mesure.
  Ratio et extraction à 7,45 g : 2,78 et 21,1 %.
- *Tasse plus froide, mesuré ; cause estimée.* +1,79 °C contre +2,82 et
  +2,83 °C, pour la même énergie avant la montée (19,1 contre 19,2 kJ).
  La machine n'était pas en température à l'ouverture du guide
  (86,07 °C, minimum de 79,7 °C, 185 s pour revenir à la consigne) et le
  porte-filtre est resté 536 s sur le groupe au lieu de 890 à 977 s :
  groupe et porte-filtre moins chauds absorbent davantage de la
  précharge (la NTC gagne 2,2 °C au remplissage au lieu de 3,0 °C).
  Ce qui précédait l'ouverture du guide n'est pas dans la capture.
- *Extraction, mesuré.* TDS 7,62 % contre 7,65 %, extraction 21,0 %
  contre 20,5 % : l'écart vient du poids (20,6 contre 20,1 g), pas de la
  concentration. Malgré l'écoulement plus rapide et la tasse plus froide,
  le café est « très bon », un cran sous les deux « excellent ».

**Décision** (David). Dark Chocolate à l'identique, **avec puck screen**,
comme prévu pour cette infusion ; **mouture pesée** de nouveau sur les
deux ou trois prochaines infusions, pour vérifier qu'elle fait 7,5 g.

**Prochaine infusion** : Dark Chocolate, précharge de 8 s, puck screen.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.1, `profiles/dark-chocolate.json` @ `f0a8d87`, précharge 8 s à 90 %, **puck screen**, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases |
| Moulin, dose | chiffre 27 ; **grains et mouture pesés**, 7,5 g (écart grains − mouture noté) ; ratio = poids final / dose pesée |
| Préparation | WDT, **puck screen** |
| Routine | NTC à l'ouverture du guide (à la consigne ou non), retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,3 à 9,0 kJ |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin et repères 1 et 2 bar notés (sans puck screen : 2,05 à 2,62 bar, 2 bar à 36,5 à 39,4 ml ; avec, estimé 2,0 à 2,5 bar) |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 39,0 à 45,0 ml, +0,0 à +1,3 s) |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,85 bar ; 8 g entre 6,3 et 9,5 s |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,0 et 6,2 → 4,6 bar·s/g ; 1,15 à 1,4 g/s à 5,4 bar |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,2 g ; final 20,0 à 20,8 g ; ratio 2,67 à 2,77 |
| Chauffe | tasse entre +2,3 et +3,8 °C sur 90 °C si le guide s'ouvre à la consigne et le porte-filtre reste ≥ 800 s ; sinon ≈ +1,5 à +2,5 °C (+1,79 °C cette fois, 536 s) |
| Mesures | si échantillon : TDS et extraction, au regard de 7,62 % et 21,0 % (cette infusion) et de 7,65 % et 20,5 % (7/12 à 9 h 46) |
| Tasse | au regard des deux « excellent » sans puck screen (8/12 à 14 h 17, 10/12 à 9 h 48) et du « très bon » à galette dégradée de cette infusion : ce que le puck screen change |

### 11 décembre, 10 h 20 — `261211-102208`

**Contexte.** Septième infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. Précharge de 8 s à 90 %. **Sans puck
screen** (prévu avec, oublié une troisième fois) : mêmes réglages que le
10/12 à 9 h 48 et à 14 h 07. Écran et sensors **1.2.2** (seul l'affichage
du nom du profil change). MPB015, ViCafé, Philos 27, **7,55 g de grains,
7,5 g de mouture**, pesés. **Sans le guide** : ni rinçage ni
préchauffage du panier, pas de section `session` dans la capture, et la
balance n'est pas tarée au départ (**1,73 g** au début du remplissage).
Boîtier de l'écran à 36,5 °C et 38,9 %. Pas de TDS.

**Observé par David.** « Très bon goût » ; puck screen oublié ; panier
non préchauffé.

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
18,13 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin.
**Poids** : depuis cette entrée, le script compte le poids depuis le
premier échantillon du remplissage, comme le moteur de l'écran pour
l'arrêt. Sans guide, la balance y lisait 1,73 g ; avec le guide, elle
lit moins de 0,1 g à ce point, et les poids des entrées précédentes
restent comparables (19,6 et 20,7 g inchangés au 10/12 à 14 h 07).

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,15 s | 7,90 s | — | 0,32 → 0,42 bar |
| Remplissage (Soft Soak) | 8,05 s | 10,08 s | 38,6 ml (3,83 ml/s) | 0,42 → **1,63 bar** |
| Montée (Cocoa Peak) | 18,13 s | **9,02 s** | 20,1 ml (2,23 ml/s) | 1,63 → 8,77 bar (max **8,93**) |
| Infusion (Lever Decline) | 27,15 s | **13,20 s** | 15,3 ml (1,16 ml/s) | 8,77 → 5,49 bar |

- **Remplissage** fini à l'échéance de 10 s, à **1,63 bar** (2,62 bar le
  10/12 à 14 h 07, 2,09 à 9 h 48, 2,05 le 9/12, 2,26 le 8/12). Repères
  depuis son début : 1 bar à **8,41 s et 32,1 ml** (6,99 s, 27,3 ml à
  14 h 07 ; 7,60 s, 29,7 ml à 9 h 48 ; 7,86 s, 30,9 ml le 9/12 ; 7,20 s,
  28,5 ml le 8/12), 2 bar à **10,72 s et 41,4 ml**, déjà dans la montée
  (9,34 s, 36,5 ml ; 9,84 s, 38,6 ml ; 10,13 s, 39,4 ml ; 9,67 s,
  38,2 ml). La galette se met en pression plus tard que dans les quatre
  infusions précédentes.
- **Goutte** (0,3 g, table des repères) à 20,03 s, **+1,90 s** dans la
  montée, à **47,0 ml** d'amont et 4,47 bar (39,0 ml et +0,00 s à
  14 h 07 ; 44,6 ml et +1,28 s à 9 h 48 ; 45,0 ml et +1,30 s le 9/12 ;
  43,4 ml et +0,98 s le 8/12).
- **8 bar à 21,40 s, +3,27 s** après le début de la montée, **1,9 g** en
  tasse (3,4 g à 14 h 07, 1,9 g à 9 h 48). Pression maximale **8,93 bar** à 22,68 s. Montée
  finie à 8 g en **9,02 s** (6,37 ; 8,47 ; 7,69 ; 7,11 ; 7,54 et 8,88 s).
- **Infusion** : déclin de 8,77 à 5,49 bar, pompe à 32–38 % sur le
  plateau du script. Régulation au script : pression 7,3 s, débit en
  tasse 4,6 s (1,8 s à 14 h 07, 3,2 s à 9 h 48).
- **Galette sur le déclin** (script, 29,29 à 40,29 s, 6,01 ± 0,82 bar,
  0,81 g/s, 1,13 ml/s) : **7,42 bar·s/g** (4,75 à 14 h 07, 5,26 à 9 h 48,
  5,03 le 9/12, 4,75 le 8/12, 5,28 deux fois le 7/12) ; fenêtres de 2 s de
  **7,24 à 12,76 bar·s/g**, maximum 12,90 à 39,00 s, perte de 1 % : la
  résistance **monte** sur le déclin (5,44 → 4,05 à 14 h 07 ; 6,15 → 4,55 ;
  5,75 → 4,44 ; 5,36 → 4,16 ; 6,09 → 4,61 ; 6,17 → 4,62), soit
  ≈ 0,43 g/s à 5,49 bar en fin.
- Temps à ≥ 8 bar : 7,90 s (5,56 ; 7,75 ; 7,14 ; 6,02 ; 6,33 et 7,70 s).
  Depuis 8 bar : **18,95 s, 0,93 g/s** en tasse, 1,17 ml/s d'amont
  (12,01 s, 1,35 g/s à 14 h 07 ; 15,11 s, 1,17 g/s à 9 h 48 ; 13,97 s,
  1,26 g/s le 9/12 ; 12,33 s, 1,36 g/s le 8/12).
- **19,5 g à l'arrêt** (40,35 s, `weight >= 20 (anticipation)`),
  **19,8 g en poids final**, **0,3 g de gouttes**. **Ratio 2,64** sur
  7,5 g pesés. Du
  début du remplissage à l'arrêt : **32,30 s** (25,02 ; 27,93 ; 26,78 ;
  25,41 ; 26,93 et 28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **11/12 10 h 20, sans puck screen, sans guide, panier froid** | **2,3 s** | **6,3 s** | **10,7 s** | **19,2 s** |
  | 10/12 14 h 07, sans puck screen, galette dégradée | 1,0 s | 4,1 s | 7,8 s | 13,7 s |
  | 10/12 9 h 48, Dark Chocolate, précharge 8 s | 2,0 s | 5,9 s | 9,9 s | 16,7 s |
  | 09/12 8 h 41, Dark Chocolate, précharge 5 s | 1,9 s | 5,3 s | 9,1 s | 15,4 s |
  | 08/12 14 h 17, Dark Chocolate | 1,7 s | 5,0 s | 8,4 s | 14,4 s |

**Thermique.** NTC à 90,00 °C au départ, 90,19 °C à la fin de la
précharge, **92,02 °C à la fin du remplissage** (92,21 °C à 14 h 07,
92,97 °C à 9 h 48), **+0,14 °C pendant la montée** (−0,69 °C à 14 h 07,
−0,08 °C à 9 h 48), 92,16 °C au début de l'infusion. Pompe en marche,
89,78 à 92,26 °C (90,03 à 92,58 °C à 14 h 07) ; 89,78 °C à l'arrêt.
**Tasse : 91,73 °C, +1,73 °C sur la consigne** (+1,79 °C à 14 h 07,
+2,82 °C à 9 h 48, +0,47 °C le 9/12, +2,83 °C le 8/12).

Énergie SSR par phase (table du rapport) : précharge 8,52 kJ,
remplissage 11,01 kJ, montée 0,44 kJ, infusion 2,35 kJ, purge 0,15 kJ,
soit **22,5 kJ** (19,2 kJ à 14 h 07) ; **19,5 kJ avant la montée**
(19,1 kJ à 14 h 07). Commande : 700 %·s à la précharge, 907 au
remplissage, 15 à la montée, **235 à l'infusion** (0 à 14 h 07) : la NTC
repasse sous la consigne en fin d'infusion, plus longue de 4,7 s.

**Routine** : pas de guide, donc ni NTC à l'ouverture, ni rinçage, ni
durée sur le groupe ; panier non préchauffé (David).

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.1 ; profil de la capture identique au fichier ; trois phases | **1.2.2** / 1.2.2 (affichage seulement) ; identique @ `f0a8d87` ; trois phases : atteint |
| Moulin, dose | chiffre 27 ; **grains et mouture pesés**, 7,5 g ; ratio = poids final / dose pesée | 27 ; **7,55 g de grains, 7,5 g de mouture** ; ratio 2,64 : atteint |
| Préparation | WDT, **puck screen** | **sans puck screen** (oublié) : non atteint ; l'effet du puck screen n'est toujours pas testé |
| Routine | NTC à l'ouverture du guide, retour à la consigne et durée sur le groupe notés | **sans guide** : rien à noter ; panier non préchauffé |
| Précharge | phase de 8,0 à 8,2 s ; SSR 8,3 à 9,0 kJ | **7,90 s** (début à 0,15 s, premier échantillon) ; 8,52 kJ : SSR atteint, durée juste sous la plage |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin et repères 1 et 2 bar notés (sans puck screen : 2,05 à 2,62 bar, 2 bar à 36,5 à 39,4 ml) | 3,83 ml/s ; 10,08 s ; 38,6 ml : atteint ; **1,63 bar**, 1 bar à 32,1 ml, **2 bar à 41,4 ml** : sous la plage sans puck screen |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 39,0 à 45,0 ml, +0,0 à +1,3 s) | **47,0 ml ; +1,90 s** : plus tard que la plage |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,85 bar ; 8 g entre 6,3 et 9,5 s | +3,27 s ; **8,93 bar** ; 8 g en 9,02 s : pression maximale juste au-dessus, le reste atteint |
| Déclin | fenêtres de 2 s entre ≈ 5,4 → 4,0 et 6,2 → 4,6 bar·s/g ; 1,15 à 1,4 g/s à 5,4 bar | **7,24 → 12,76** bar·s/g ; ≈ **0,43 g/s** : non atteint, la galette se resserre au lieu de s'ouvrir |
| Infusion | phase de 8 à 10,5 s ; depuis 8 bar, 12 à 15,5 s | **13,20 s** ; **18,95 s** : non atteint |
| Durée | du remplissage à l'arrêt : 25 à 29,5 s | **32,30 s** : non atteint |
| Arrêt | 19,5 à 19,6 g ; gouttes sous 1,2 g ; final 20,0 à 20,8 g ; ratio 2,67 à 2,77 | 19,5 g ; 0,3 g ; **19,8 g** ; **2,64** : arrêt et gouttes atteints, final et ratio juste sous la plage (peu de gouttes) |
| Chauffe | tasse entre +2,3 et +3,8 °C si guide à la consigne et ≥ 800 s ; sinon ≈ +1,5 à +2,5 °C | sans guide ; **+1,73 °C** : dans la seconde plage |
| Mesures | si échantillon : TDS et extraction | pas d'échantillon |
| Tasse | au regard des deux « excellent » sans puck screen et du « très bon » à galette dégradée : ce que le puck screen change | pas de puck screen ; « très bon goût » |

**Lecture.**

- *Puck screen, toujours pas testé.* Quatrième Dark Chocolate à 8 s sans
  lui.
- *Galette plus résistante, mesuré ; cause non mesurée.* Pression plus
  lente au remplissage (1,63 bar en fin, 2 bar à 41,4 ml), goutte plus
  tardive (47,0 ml), déclin 1,4 à 1,6 fois plus résistant au départ
  (7,24 contre 4,6 à 6,2 bar·s/g) et qui monte jusqu'à 12,8 bar·s/g au
  lieu de descendre : l'infusion dure 4,7 s de plus et finit à 0,43 g/s.
  18 g arrivent 2,5 s plus tard qu'à 9 h 48, la plus lente des cinq
  autres. Une galette qui se colmate en fin d'infusion plutôt qu'elle ne
  s'ouvre va avec des fines qui migrent, ou une mouture plus fine ou plus
  dense (estimé). La dose pesée (7,5 g) écarte la dose ; rien dans la
  capture ne sépare la mouture et la préparation.
- *Panier froid, estimé faible sur l'hydraulique.* Un panier et un
  porte-filtre non préchauffés refroidissent l'eau au contact de la
  galette ; la viscosité de l'eau ne change que de quelques % pour
  quelques degrés, loin des 40 à 60 % d'écart de résistance (estimé).
- *Panier froid sur la thermique, mesuré en partie.* La NTC mesure la
  chaudière, pas la tasse : la « tasse » du script (+1,73 °C) est la NTC
  pondérée par le poids, pas la température du café, et ne voit pas le
  panier. Le seul signe dans la capture : la NTC gagne 1,83 °C au
  remplissage (2,18 °C à 14 h 07, 2,95 °C à 9 h 48) pour 19,5 kJ avant la
  montée (19,1 et 19,2 kJ), comme si le porte-filtre absorbait davantage
  de la précharge (estimé). Seule une mesure au panier (SCACE) chiffrerait
  la perte.
- *Goût.* Malgré une infusion plus lente et un panier froid, « très bon
  goût », au niveau du 10/12 à 14 h 07.

**Décision** (David). Rien ne change : Dark Chocolate à l'identique,
**avec puck screen**. Une fois une infusion avec puck screen faite,
objectif : **reporter les points forts de Dark Chocolate sur le profil
single espresso**.

**Prochaine infusion** : Dark Chocolate, précharge de 8 s, puck screen.

| Point | Attendu (prochaine infusion, MPB015, écran et sensors 1.2.2, `profiles/dark-chocolate.json` @ `f0a8d87`, précharge 8 s à 90 %, **puck screen**, ViCafé, Philos 27, 7,5 g) |
| --- | --- |
| Profil | 1.2.2 ; profil de la capture identique au fichier ; trois phases |
| Moulin, dose | chiffre 27 ; **grains et mouture pesés**, 7,5 g (écart grains − mouture noté) ; ratio = poids final / dose pesée |
| Préparation | WDT, **puck screen** ; guide utilisé ou non, panier préchauffé ou non, noté |
| Routine | si guide : NTC à l'ouverture (à la consigne ou non), retour à la consigne et durée sur le groupe notés |
| Précharge | phase de 7,9 à 8,2 s ; SSR 8,3 à 9,0 kJ |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin et repères 1 et 2 bar notés (sans puck screen : 1,63 à 2,62 bar, 2 bar à 36,5 à 41,4 ml) |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 39,0 à 47,0 ml, +0,0 à +1,9 s) |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,95 bar ; 8 g entre 6,3 et 9,5 s |
| Déclin | fenêtres de 2 s notées, et leur sens : sans puck screen, ≈ 5,4 → 4,0 à 6,2 → 4,6 bar·s/g quand la galette s'ouvre, 7,2 → 12,8 bar·s/g cette fois ; 0,4 à 1,4 g/s à 5,4 bar |
| Infusion | phase de 8 à 13,5 s ; depuis 8 bar, 12 à 19 s |
| Durée | du remplissage à l'arrêt : 25 à 32,5 s |
| Arrêt | 19,5 à 19,6 g gagnés ; gouttes sous 1,2 g ; final 19,8 à 20,8 g ; ratio 2,64 à 2,77 |
| Chauffe | tasse entre +2,3 et +3,8 °C sur 90 °C si le guide s'ouvre à la consigne et le porte-filtre reste ≥ 800 s ; sinon ≈ +1,5 à +2,5 °C |
| Mesures | si échantillon : TDS et extraction, au regard de 7,62 % et 21,0 % (10/12 à 14 h 07) et de 7,65 % et 20,5 % (7/12 à 9 h 46) |
| Tasse | au regard des deux « excellent » sans puck screen (8/12 à 14 h 17, 10/12 à 9 h 48) et des deux « très bon » (10/12 à 14 h 07, galette dégradée ; 11/12 à 10 h 20, galette résistante, panier froid) : ce que le puck screen change |
