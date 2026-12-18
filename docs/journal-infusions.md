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

Profil actif **« Dark Chocolate »** (`profiles/dark-chocolate.json` @ `f0a8d87`) depuis le 10/12 à 9 h 48, avec **précharge de 8 s**, sans puck screen le 10/12 à 9 h 48, à 14 h 07 et le 11/12 à 10 h 20, avec le 11/12 à 14 h 42 ; « Classic LM1 » (`profiles/classic-lm1.json` @ `f31e856`, ratio 1:2, soit 15 g) chargé le 9/12 mais jamais infusé (tasse trop courte) ; « Adaptive LM1 » (`profiles/adaptive-lm1.json` @ `519c881`) le 9/12 à 15 h 11, puis @ `42da617` (Fill fini sur 2 bar, Dripping pompe arrêtée) en réserve ; « Dark Chocolate » (`profiles/dark-chocolate.json` @ `f0a8d87`) du 8/12 à 14 h 17 au 9/12 à 8 h 41, à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 à 9 h 46 et à 14 h 17 ; précharge de 7 s le 9/12 à 15 h 11, 5 s le 9/12 à 8 h 41 ; « single espresso » avec déclin (`profiles/single-espresso.json` @ `f0e6956`) le 8/12 à 10 h 55 ; « single espresso » sans déclin avant. **ViCafé Finca Los Nogales** (Colombie, Huila, 1 750 m ; Caturra, Colombia, Typica, Bourbon ; lavé ; torréfaction moyenne, torréfié le 20/11/2026) à partir de l'infusion qui suit le 16/12 à 14 h 18 ; ViCafé neuf de l'infusion qui suit le 25 novembre à 9 h 07 au 16/12 à 14 h 18 (Cozy Chocolate du 15 au 25 novembre,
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
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 24** avec le Finca Los Nogales à partir du 18/12 à 14 h 18 ; 23 du 17/12 à 14 h 00 au 18/12 à 10 h 30 (27 aux infusions de réglage : plus de 5,5 g/s) ; **27** avec le ViCafé à partir de l'infusion qui suit le 30/11 à 7 h 58 (28 depuis le 27/11 à 14 h 41, moulin nettoyé avant le 30/11 à 7 h 58 et avant le 6/12 à 9 h 28 ; 27 le 26/11 à 15 h 01 et le 27/11 à 10 h 22, 26 le 26/11 à 14 h 03, 32 par erreur à 14 h 12, 28 le 25/11 à 9 h 07, 30 et 32 avant) ; ViCafé depuis le 25/11 à 14 h 12, Cozy Chocolate avant. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | **8 s à 90 %** depuis le 10/12 à 9 h 48 (5 s réglées après le 9/12 à 15 h 11, jamais infusées) ; 7 s le 9/12 à 15 h 11 ; 5 s le 9/12 à 8 h 41 ; 8 s à 90 % avant | 4 octobre (8 s) |
| Consigne | **90 °C** à partir de l'infusion qui suit le 30/11 à 14 h 04 | 30 novembre (92 °C du 17 novembre ; 90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | **Dark Chocolate : 4 ml/s au Digmesa limités à 3 bar, fin à 1 g en tasse (10 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 4,5 ml/s, fin à 0,8 bar (10 s au plus), le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 40 % (MPB015), fin à 0,8 bar (10 s au plus) | 2 décembre (100 % avec la MPB003 depuis le 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | **Dark Chocolate : aucune, montée à la pression, 8,8 bar sans rampe, limitée à 5 ml/s, finie à 8 g en tasse (30 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 2,8 ml/s limités à 2,75 bar, 6 s, puis montée de 2,8 à 9 ml/s en 2,5 s limitée à 9 bar, finie à 8 bar, le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 25 % (MPB015, 50 % avec la MPB003 jusqu'au 1/12), **6 s**, fin au temps, sans fin sur le poids | 6 s à partir de l'infusion qui suit le 4/12 à 14 h 15 (désactivée, mode « aucun », à 14 h 15 ; 8 s du 3/12 à 13 h 38 au 4/12 à 9 h 43 ; 6 s depuis l'infusion qui suit le 29/11 à 13 h 19 ; fin à 4 s ou au premier poids en tasse depuis le 5 octobre, 7 h 59) |
| Infusion | **Dark Chocolate : de 8,8 à 5,5 bar en 6 s, linéaire, limitée à 3 ml/s, arrêt à 18 g (30 s au plus), anticipation 0,5 g** à partir du 18/12 à 14 h 18 (réglé à l'écran ; 20 g dans le fichier) ; arrêt à 20 g le 18/12 à 10 h 30 ; arrêt à 17 g le 17/12 à 14 h 00 (18 g prévus, non infusés) ; arrêt à 17 g le 16/12 à 14 h 18 ; arrêt à 11 g le 16/12 à 9 h 37 (15 g prévus, non infusés) ; arrêt à 16 g le 16/12 à 9 h 11 ; arrêt à 17 g le 15/12 à 9 h 11 et à 15 h 46 ; arrêt à 20 g depuis le 10/12 à 9 h 48, et de l'infusion qui suit le 8/12 à 10 h 55 au 9/12 à 8 h 41, comme le 7/12 ; Classic LM1 (1,2 → 1,1 g/s en tasse, ratio 1:2, 15 g) chargé le 9/12, jamais infusé ; Adaptive LM1 (Extraction au débit d'entrée, 20 g) le 9/12 à 15 h 11 ; single espresso avec déclin : plateau à 9 bar limité à 9 ml/s jusqu'à 8 g, puis déclin linéaire de 9 à 5,5 bar en 6 s, limité à 9 ml/s, arrêt à 20 g (30 s au plus par phase), le 8/12 à 10 h 55 ; single espresso : 9 bar limités à 9 ml/s, arrêt à 20 g (60 s au plus), anticipation 0,5 g, plafond de pompe global 60 %, le 6/12 à 13 h 16 ; avant, pompe jusqu'à 60 % (MPB015, 100 % avec la MPB003 jusqu'au 1/12), cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **0,5 g** avant la cible à partir de l'infusion qui suit le 29/11 à 13 h 19 (1,0 g depuis le 4 novembre après 9 h 44, 1,5 g du 31 octobre) ; **sans cible débit** à partir de l'infusion qui suit le 01/12 à 9 h 38 (1,30 g/s depuis l'infusion qui suit le 27/11 à 14 h 41 ; aucune du 24/11 à 14 h 18 au 27/11 à 14 h 41) | cible depuis le 1er novembre, 13 h 31 |
| Purge | pompe à **50 %** (MPB015), 10 s au plus (lu dans `configs/261202-104419.json`) | 2 décembre (100 % avec la MPB003) ; 15 s depuis la configuration du 25/11 ; 100 % et 30 s dans celle du 20/11 ; 80 % et 10 s au plus du 24 octobre, 10 h 22 |
| Puck screen | **posé** le 11/12 à 14 h 42, pour juger son effet face aux deux « excellent » sans lui ; **aucun** le 10/12 à 9 h 48, à 14 h 07 et le 11/12 à 10 h 20 (prévu, non posé) ; posé le 9/12 à 15 h 11 ; **aucun** du 6/12 à 13 h 16 (oublié, puis laissé de côté) ; avant, **58 mm** posé sur la galette, **trous espacés face à la douche, mesh face au café** depuis le 5/12 à 10 h 24 (l'inverse le 4/12 à 14 h 15) | 4 décembre, 14 h 15 |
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
| 30/11 14 h 04, **chiffre 27**, cible débit 1,30 g/s, 5,98 bar·s/g, bon | 6,24 s, 33,7 ml, 0,92 bar, 5,41 ml/s | 5,97 s, 10,0 ml, échéance | 49,4 ml | 4,1 s | 14,4 s, 1,25 g/s, 1,26 ml/s | 20,4 g | 93,42 °C |
| **01/12 9 h 38**, **consigne 90 °C**, 7,77 bar·s/g, **north star** | 6,32 s, 34,5 ml, 0,88 bar, 5,46 ml/s | 6,10 s, 10,4 ml, échéance | 53,0 ml | 3,9 s | 16,7 s, 1,11 g/s, 1,13 ml/s | 20,6 g | 92,87 °C |
| **01/12 15 h 06**, **sans cible débit**, 6,88 bar·s/g, légère acidité | 7,22 s, 39,8 ml, 0,93 bar, 5,51 ml/s | 5,92 s, 10,0 ml, échéance | 57,0 ml | 3,3 s | 15,3 s, 1,24 g/s, 1,23 ml/s | 20,8 g | 92,31 °C |
| **02/12 13 h 39**, **pompe MPB015**, écran 0.5.21, 6,45 bar·s/g, non goûtée | 6,27 s, 27,3 ml, 0,85 bar, 4,36 ml/s | 6,11 s, 12,4 ml, échéance | 45,4 ml | 4,1 s | 12,8 s, 1,36 g/s, 1,51 ml/s | 20,9 g | 92,07 °C |
| 02/12 14 h 00, 6,78 bar·s/g, très bon | 6,20 s, 27,3 ml, 0,85 bar, 4,40 ml/s | 6,07 s, 12,4 ml, échéance | 45,4 ml | 3,9 s | 13,5 s, 1,30 g/s, 1,40 ml/s | 20,8 g | 93,04 °C |
| **03/12 8 h 27**, écran 1.0.0, statique, 7,42 bar·s/g, acide et amer | 6,39 s, 28,1 ml, 0,88 bar, 4,40 ml/s | 6,07 s, 12,0 ml, échéance | 46,2 ml | 3,3 s | 15,7 s, 1,17 g/s, 1,20 ml/s | 20,6 g | 93,24 °C |
| 03/12 13 h 38, WDT soigné, 7,78 bar·s/g, légèrement amère | 6,51 s, 29,3 ml, 0,88 bar, 4,51 ml/s | 6,08 s, 11,6 ml, échéance | 45,0 ml | 3,3 s | 16,3 s, 1,12 g/s, 1,16 ml/s | 20,8 g | 92,36 °C |
| **04/12 9 h 43**, **pré-infusion de 8 s**, 4,95 bar·s/g, plus amère | 6,76 s, 30,1 ml, 0,88 bar, 4,46 ml/s | 8,07 s, 14,5 ml, échéance | 43,4 ml | 3,5 s | **8,2 s, 1,82 g/s**, 1,86 ml/s | 21,1 g | 93,37 °C |
| **04/12 14 h 15**, **sans pré-infusion**, **puck screen**, 7,60 bar·s/g, un peu amère | 7,74 s, 34,9 ml, 0,90 bar, 4,52 ml/s | absente | 48,2 ml | 2,7 s | 15,9 s, 1,17 g/s, 1,19 ml/s | 20,8 g | 91,47 °C |
| **06/12 9 h 28**, moulin nettoyé, 7,4 g, 5,38 bar·s/g, perte de 10 %, **north star** | 6,97 s, 31,7 ml, 0,89 bar, 4,55 ml/s | 6,15 s, 10,8 ml, échéance | 41,8 ml | 3,0 s | 9,1 s, 1,64 g/s, 1,67 ml/s | 20,9 g | 92,93 °C |
| **06/12 13 h 16**, **moteur de phases**, single espresso, sans puck screen, 6,33 bar·s/g, très bonne, extraction 20,9 % | 6,71 s, 29,7 ml, 0,85 bar, 4,43 ml/s | 6,02 s, 13,3 ml, échéance | 43,8 ml | 3,1 s | 12,0 s, 1,40 g/s, 1,47 ml/s | 20,8 g | 92,21 °C |
| **07/12 9 h 46**, **Dark Chocolate**, 1.2.1, 5,29 bar·s/g sur le déclin, excellent, extraction 20,5 % | 10,05 s, 38,6 ml, 2,35 bar, 3,83 ml/s | aucune | 43,8 ml | 3,2 s | 15,1 s, 1,17 g/s, 1,12 ml/s | 20,0 g | 93,69 °C |
| 07/12 14 h 17, Dark Chocolate, 5,28 bar·s/g, très bon | 9,99 s, 37,8 ml, 3,08 bar, 3,78 ml/s | aucune | 39,0 ml | 3,4 s | 13,6 s, 1,22 g/s, 1,22 ml/s | 20,3 g | 93,15 °C |
| **08/12 10 h 55**, **single espresso avec déclin**, perte de 34 %, un peu plus amer | 5,81 s, 25,7 ml, 0,89 bar, 4,43 ml/s | 6,10 s, 14,5 ml, échéance | 40,2 ml | 3,4 s | 12,0 s, 1,35 g/s, 1,24 ml/s | 20,2 g | 93,90 °C |
| 08/12 14 h 17, Dark Chocolate, 4,75 bar·s/g, excellent | 9,97 s, 39,4 ml, 2,26 bar, 3,95 ml/s | aucune | 43,8 ml | 3,1 s | 12,3 s, 1,36 g/s, 1,30 ml/s | 20,3 g | 92,83 °C |
| **09/12 8 h 41**, **précharge de 5 s**, 5,03 bar·s/g, trop amère, extraction 20,3 % | 10,13 s, 39,4 ml, 2,05 bar, 3,89 ml/s | aucune | 45,0 ml | 2,7 s | 14,0 s, 1,26 g/s, 1,15 ml/s | 20,2 g | **90,47 °C** |
| **09/12 15 h 11**, **Adaptive LM1**, précharge de 7 s, puck screen, 4,63 bar·s/g, un peu amer | 10,93 s, 43,0 ml, 4,22 bar, 3,93 ml/s | Compressing et Dripping, 6,79 s, 3,2 ml | 43,8 ml | 7,8 s | 5,5 s, 1,61 g/s, 1,59 ml/s | 20,6 g | **94,69 °C** |
| **10/12 9 h 48**, Dark Chocolate, **précharge de 8 s**, 5,26 bar·s/g, excellent | 10,02 s, 39,4 ml, 2,09 bar, 3,93 ml/s | aucune | 44,6 ml | 2,8 s | 15,1 s, 1,17 g/s, 1,12 ml/s | 20,2 g | 92,82 °C |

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

### Repère : courbe des solides et « local top »

Idée de David (16/12) : les solides dissous suivent une courbe qui
s'aplatit avec le poids en tasse, de forme logarithmique. Au début, chaque
gramme apporte beaucoup de solides ; ensuite, la tasse se dilue surtout.
Le **« local top »** (ou « sweet top ») est le coude de cette courbe :
assez de poids pour extraire ce qui compte, pas assez pour diluer la
tasse. On le cherche par le goût, sur la courbe mesurée de chaque café.

**Mesure.** Solides = TDS × poids final (`coffeetool tds --capture`) ;
extraction = solides / dose. Un point par infusion avec échantillon. La
courbe se recalcule sur tous les points d'un même café, à dose et profil
égaux, et donne trois lectures : solides attendus à un poids, **TDS de la
tasse** et **TDS du gramme ajouté** (pente de la courbe), qui baisse à
mesure qu'on va vers la dilution.

**ViCafé, Dark Chocolate, 7,5 g, Philos 27, du 7 au 16/12, huit
points.**

| Infusion | Poids final | TDS | Solides | Extraction |
| --- | ---: | ---: | ---: | ---: |
| 16/12 9 h 37 | 11,4 g | 11,84 % | 1,35 g | 18,0 % |
| 16/12 9 h 11 | 16,4 g | 9,22 % | 1,51 g | 20,2 % |
| 15/12 9 h 11 | 17,3 g | 8,95 % | 1,55 g | 20,6 % |
| 16/12 14 h 18 | 17,3 g | 9,27 % | 1,60 g | 21,3 % |
| 15/12 15 h 46, ≈ 7,45 g | 17,4 g | 8,63 % | 1,50 g | 20,1 % |
| 7/12 9 h 46 | 20,1 g | 7,65 % | 1,54 g | 20,5 % |
| 11/12 14 h 42 | 20,1 g | 7,95 % | 1,60 g | 21,3 % |
| 10/12 14 h 07, ≈ 7,45 g | 20,6 g | 7,62 % | 1,57 g | 21,0 % |

- Saturation, solides = 1,655 g × (1 − e^(−poids / 6,6 g)) : écart-type
  des résidus de 0,038 g. Sur les sept premiers points, le log
  (0,45 + 0,374 × ln(poids)) faisait presque aussi bien que la saturation
  (0,027 contre 0,025 g). Les deux formes ne se départagent pas : seul le
  point à 11,4 g fixe la courbure.
- Écart entre galettes à poids égal : ± 0,05 g de solides (1,50 à 1,60 g
  à 17,3–17,4 g), soit ± 0,3 point de TDS. C'est plus que ce qu'apporte
  un gramme au-delà de 16 g : un écart d'un gramme ne se mesure pas sur
  une seule paire d'infusions.

| Poids | Solides | TDS de la tasse | TDS du gramme ajouté | Extraction |
| ---: | ---: | ---: | ---: | ---: |
| 11,4 g | 1,35 g | 11,9 % | 4,4 % | 18,0 % |
| 16 g | 1,51 g | 9,4 % | 2,2 % | 20,1 % |
| 17 g | 1,53 g | 9,0 % | 1,9 % | 20,4 % |
| 18 g | 1,55 g | 8,6 % | 1,6 % | 20,6 % |
| 20 g | 1,58 g | 7,9 % | 1,2 % | 21,0 % |

**Local top du ViCafé, au goût : entre 16 et 18 g** (David, 16/12). À
11 g, « passablement acide » (18,0 %) ; à 16 g, « un peu plus amer » ;
à 17 g, « très content » puis « dans la bonne zone » ; à 20 g, « très
bon » à « excellent » avec Dark Chocolate du 7 au 11/12. Le gramme ajouté
y passe de ≈ 2,2 à ≈ 1,6 % de TDS, cinq à six fois moins concentré que
la tasse. Le coude n'est pas franc sur ces points : la concentration du
gramme ajouté baisse continûment (estimé).

**Finca Los Nogales** (même profil, 7,5 g) : 17,2 g, 8,95 %, 1,54 g,
20,5 % le 17/12 à 14 h 00 (Philos 23) ; 20,1 g, 7,68 %, 1,55 g, 20,7 % le
18/12 à 10 h 30 (Philos 23) ; 18,3 g, 8,59 %, 1,57 g, 20,9 % le 18/12 à
14 h 18 (Philos 24). Les trois points tiennent dans ± 0,02 g : de 17 à
20 g, la tasse se dilue sans gagner de solides mesurables (le ViCafé en
gagnait ≈ 0,05 g). **Local top au goût : 18 g** (David, 18/12) ; 17 g
« très acide », 20 g « un peu fade/amer ». Un point bas (≈ 11 g) fixerait
la courbure.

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
pour celles du 26 au 30 novembre à 7 h 58, `git show d263886:docs/journal-infusions.md`
pour celles du 30 novembre à 14 h 04 au 4 décembre, `git show 1352a8c:docs/journal-infusions.md`
pour celles du 6 au 10 décembre à 9 h 48. Les chiffres de chaque infusion restent dans la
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

### Du 30 novembre au 4 décembre — consigne 90 °C, pression seule, pompe MPB015, pré-infusion

ViCafé, Philos au chiffre 27, single espresso, porte-filtre sans fond,
7,5 g, cible 20 g, anticipation de 0,5 g, pré-infusion de 6 s sans fin sur
le poids. Écran et sensors 0.5.20, puis 0.5.21 le 2 (MPB015), 1.0.0 le 3.

- Le 30 à 14 h 04, **chiffre 27** : 5,98 bar·s/g, bon. La cellule du bac
  est validée contre la balance de cuisine ; la tasse n'y est plus pesée.
  Décision : **consigne 90 °C** (92 °C depuis le 17/11). Repère de David,
  la recette du torréfacteur ramenée à 7,5 g : ≈ 16,7 g en tasse, à
  ≈ 0,8 à 1,0 g/s ; nous tirons plus long en ratio et plus vite.
- Le 1er à 9 h 38, à 90 °C : **north star**, aucune amertume, légère
  acidité, 7,77 bar·s/g, 16,7 s depuis 8 bar. Sur les infusions depuis la
  north star du 20/11, toutes les galettes perdent 12 à 37 % de
  résistance ; ce qui distingue les deux north stars est le **temps à
  ≥ 8 bar égal à toute la durée depuis 8 bar** et un plateau à 8,8 à
  8,9 bar, d'où les mesures de tenue et de temps à ≥ 8 bar ajoutées au
  script. Décision révisée : **cible débit désactivée**, pression seule à
  9 bar. À 15 h 06 : 6,88 bar·s/g, perte de 29 %, agréable, légère
  acidité. Le tassage manuel est une source de variance que rien ne
  sépare du moulin.
- Le 2, **pompe MPB015** (écran 0.5.21) : remplissage à 40 %,
  pré-infusion à 25 %, plafond de 60 %, mêmes débits en sortie libre
  qu'avec la MPB003. Elle tient 9,02 ± 0,05 bar à 46 à 47 %. Remplissage
  plus court (27 ml), goutte dans l'infusion, résistance dans la plage
  (6,45 et 6,78 bar·s/g), perte de 11 % ; « très bon » à 14 h 00, galette
  d'aspect plus dégradé.
- Le 3, écran 1.0.0 (rien ne change dans la régulation), **électricité
  statique forte** : mouture collée au dosing cup et agglomérée. 7,42 puis
  7,78 bar·s/g, galettes qui résistent fort au départ puis cèdent ; tasse
  « channelisée », acide et amère, puis légèrement amère malgré un WDT
  soigné. Pics de 9,41 et 9,49 bar, au seuil de l'OPV.
- Le 4 à 9 h 43, **pré-infusion de 8 s** : galette ouverte, 4,95 bar·s/g,
  8,2 s depuis 8 bar à 1,82 g/s, plus amère ; dose incertaine (bas de
  7,5 g). Pour David, une phase à basse pression trop longue détruit la
  galette de ce café. À 14 h 15, **sans pré-infusion** et avec un **puck
  screen** de 58 mm : 7,60 bar·s/g, galette résistante puis qui cède,
  pic de 9,53 bar, un peu amère ; les deux réglages ne se séparent pas.
  Décision : pré-infusion de 6 s, puck screen gardé.
- Chauffe : tasse de +1,47 à +3,37 °C sur 90 °C ; sans pré-infusion, la
  chaudière perd l'énergie de cette phase (+1,47 °C le 4 à 14 h 15).

### Du 6 au 10 décembre — moteur de phases, Dark Chocolate, précharge

ViCafé, Philos 27, 7,5 g, MPB015, consigne 90 °C, cible 20 g,
anticipation de 0,5 g, porte-filtre sans fond. Écran et sensors 1.0.0,
puis 1.1.0 (moteur de phases) le 6 à 13 h 16, 1.2.1 (boucle de débit du
Digmesa de 1.1.1, mode vapeur) à partir du 7.

- Le 6 à 9 h 28, dernière infusion en réglages plats, **moulin nettoyé**
  (7,85 g de grains, 7,4 g sortis) : **north star**, 5,38 bar·s/g, perte
  de 10 %, goutte avant la montée. Deux fois sur deux, le premier café
  après un nettoyage part ouvert (3,31 bar·s/g le 30/11). Sur les sept
  infusions goûtées à la MPB015, les pertes de 20 % ou plus sont toutes
  moins bonnes, et quatre des cinq à 14 % ou moins sont les meilleures ;
  une goutte avant ou juste après la montée va avec une perte faible
  (piste, non établie). Ni la résistance ni la perte seule ne rangent les
  north stars (5,38 à 7,77 bar·s/g).
- Le 6 à 13 h 16, **moteur de phases**, `profiles/single-espresso.json`
  (remplissage à 4,5 ml/s jusqu'à 0,8 bar, pré-infusion de 6 s à
  2,8 ml/s limitée à 2,75 bar, montée au débit, 9 bar jusqu'à 20 g), sans
  puck screen : très bonne, **TDS 7,54 %, extraction 20,9 %**. La
  pré-infusion ne tenait que 2,20 ml/s (boucle du Digmesa corrigée en
  1.1.1). Sans disque, la goutte tombe plus tard en volume (45 ml contre
  42 ml) : le disque occupe l'espace de tête.
- Le 7, **Dark Chocolate** (`profiles/dark-chocolate.json` @ `f0a8d87` :
  remplissage à 4 ml/s pendant 10 s pour l'espace de tête du LM1, sans
  pré-infusion, montée à 8,8 bar jusqu'à 8 g, déclin de 8,8 à 5,5 bar en
  6 s) : « excellent, l'amertume a complètement disparu », puis « très
  bon, notes chocolatées » ; TDS 7,65 %, extraction 20,5 %. La galette
  perd de la résistance sur le déclin (6,2 → 4,6 bar·s/g) : la pression
  baisse bien plus que le débit. Les deux infusions se répètent
  (5,29 et 5,28 bar·s/g). À extraction égale au 6, le goût change : la
  différence est dans ce qui est extrait, que rien ne mesure.
- Le 8 à 10 h 55, **single espresso avec déclin** (`@ f0e6956`, plateau à
  9 bar jusqu'à 8 g, puis le déclin de Dark Chocolate) : bon, un peu plus
  amer que Dark Chocolate. Galette plus ouverte (perte de 34 % contre
  24 %) sous une pression plus haute. Le déclin seul ne retrouve pas le
  goût de Dark Chocolate : ce qui le fait est avant 8 g, dans le niveau de
  pression ou dans la température (hypothèse). Retour à Dark Chocolate,
  « excellent » à 14 h 17 avec une galette plus ouverte (4,75 bar·s/g).
- Le 9 à 8 h 41, **précharge de 5 s** : tasse à +0,47 °C, « un peu trop
  amère », extraction inchangée (20,3 %). ≈ 0,8 °C par seconde de
  précharge, plus que les 0,3 à 0,55 °C/s estimés. Le 10 à 9 h 48,
  retour à **8 s**, seul changement : +2,82 °C et « excellent ».
  L'amertume du 9 venait vraisemblablement de la tasse trop froide, même
  à extraction égale.
- Le 9 à 15 h 11, **Adaptive LM1** (Adaptive v3 de Gaggimate mis à
  l'échelle du LM1), précharge de 7 s, puck screen : un peu amer, tasse
  la plus chaude (+4,69 °C, 21,3 kJ avant la montée). Remplissage et
  Extraction font ce que le profil décrit ; Compressing (0,7 s, départ à
  4,2 bar), Dripping (pompe au plancher, pas relâchée) et Pressurize
  (freinée par la cascade de débit en tasse, 7,0 bar au plus) non. Classic
  LM1 (ratio 1:2, 15 g) a été chargé, puis écarté sans être infusé : trop
  peu de tasse.
- Chauffe : avec Dark Chocolate, toute la chaleur arrive avant la goutte
  (précharge et remplissage), et la tasse suit l'énergie passée avant la
  montée (16,0 kJ → +0,47 °C, 19,3 kJ → +2,83 °C, 21,3 kJ → +4,69 °C,
  ≈ 0,7 à 0,9 °C par kJ, estimé sur trois profils). À précharge de 8 s,
  +2,8 à +3,9 °C ; le temps sur le groupe ne range pas ces tasses (398 s
  pour +3,15 °C, 890 s pour +2,83 °C). `simulate_boiler.py` ne suit pas
  les phases v4.

### Ce qui reste établi au 10 décembre

| Sujet | Acquis |
| --- | --- |
| Profil | Dark Chocolate (`profiles/dark-chocolate.json` @ `f0a8d87`), précharge de 8 s : « très bon » à « excellent » à 20 g avec le ViCafé, sans amertume ; single espresso, avec ou sans déclin, en dessous |
| Moteur de phases | remplissage, montée, régulation et arrêt tenus ; la cascade de débit en tasse freine une rampe de pression, une consigne de 0,1 bar n'arrête pas la pompe (`"control": "off"` le fait) |
| Galette | 4,75 à 5,29 bar·s/g sur le déclin au chiffre 27 ; perte de 23 à 24 % sur 6 s de déclin, sans effet sur le goût |
| Chauffe | précharge de 8 s : +2,8 à +3,9 °C en tasse ; 5 s : +0,5 °C et amertume ; ≈ 0,8 °C par seconde de précharge |
| Concentration | 20,3 à 20,9 % d'extraction, 7,53 à 7,65 % de TDS à 20 g ; le goût change sans que l'extraction change |

## Entrées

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

### 11 décembre, 14 h 42 — `261211-144403`

**Contexte.** Huitième infusion avec le profil **Dark Chocolate**,
`profiles/dark-chocolate.json` @ `f0a8d87` : profil de l'en-tête de la
capture identique au fichier. Précharge de 8 s à 90 %. **Avec puck
screen**, première Dark Chocolate à 8 s avec lui : seul changement
par rapport au 10/12 à 9 h 48 et au 8/12 à 14 h 17 (« excellent »,
guide, sans puck screen) ; deux changements par rapport au 11/12 à
10 h 20 (puck screen, et guide avec rinçage du porte-filtre au lieu d'un
panier froid). Écran et sensors 1.2.2. MPB015, ViCafé, Philos 27,
**7,5 g de mouture** (dose de l'extraction ; poids des grains non
rapporté). **Avec le guide**, balance à 0,0 g au début du remplissage.
Boîtier de l'écran à 37,3 °C et 30,2 %. **TDS 7,95 %** (indice 1,34712,
prisme 24,5 °C, échantillon 24,5 °C), **extraction 21,3 %** (7,95 % ×
20,1 g / 7,5 g).

**Observé par David.** « Résultat très plaisant, un peu plus acide, mais
j'aime beaucoup ce goût. »

**Définitions.** Celles du 7/12 : fin du remplissage (début de la montée,
18,22 s) pour « fin de la pré-infusion », seuil de 8 bar par
`--target-pressure-bar 9`, résistance et tenue prises sur le déclin ;
poids comptés depuis le premier échantillon du remplissage.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,11 s | — | 0,44 → 0,57 bar |
| Remplissage (Soft Soak) | 8,11 s | 10,10 s | 37,8 ml (3,74 ml/s) | 0,57 → **1,60 bar** |
| Montée (Cocoa Peak) | 18,22 s | **7,23 s** | 16,9 ml (2,33 ml/s) | 1,60 → 8,77 bar |
| Infusion (Lever Decline) | 25,45 s | **8,23 s** | 10,4 ml (1,27 ml/s) | 8,77 → 5,46 bar (max 8,78) |

- **Remplissage** fini à l'échéance de 10 s, à **1,60 bar** (1,63 bar le
  11/12 à 10 h 20, 2,62 le 10/12 à 14 h 07, 2,09 à 9 h 48, 2,05 le 9/12,
  2,26 le 8/12). Repères depuis son début : 1 bar à **8,54 s et 33,3 ml**
  (8,41 s, 32,1 ml à 10 h 20 ; 6,99 s, 27,3 ml à 14 h 07 ; 7,60 s,
  29,7 ml à 9 h 48), 2 bar à **10,71 s et 40,2 ml**, déjà dans la montée
  (10,72 s, 41,4 ml ; 9,34 s, 36,5 ml ; 9,84 s, 38,6 ml). Le puck screen
  ne relève pas la pression de remplissage : elle est dans la plage des
  infusions sans lui, au bas de celle-ci.
- **Goutte** (0,3 g, table des repères) à 19,64 s, **+1,42 s** dans la
  montée, à **43,0 ml** d'amont et 3,35 bar (47,0 ml et +1,90 s à
  10 h 20 ; 39,0 ml et +0,00 s à 14 h 07 ; 44,6 ml et +1,28 s à 9 h 48 ;
  43,4 ml et +0,98 s le 8/12).
- **8 bar à 22,15 s, +3,93 s** après le début de la montée, **3,4 g** en
  tasse (1,9 g à 10 h 20, 3,4 g à 14 h 07, 1,9 g à 9 h 48). Pression
  maximale **8,78 bar** à 25,69 s, au début du déclin. Montée finie à 8 g
  en **7,23 s** (9,02 ; 6,37 ; 8,47 ; 7,69 ; 7,11 ; 7,54 et 8,88 s).
- **Infusion** : déclin de 8,77 à 5,46 bar, pompe à 34–40 % sur le
  plateau du script. Régulation au script : pression 5,5 s, débit en
  tasse 1,8 s (4,6 s à 10 h 20, 1,8 s à 14 h 07, 3,2 s à 9 h 48).
- **Galette sur le déclin** (script, 27,60 à 33,48 s, 6,43 ± 0,82 bar,
  1,42 g/s, 1,30 ml/s) : **4,52 bar·s/g** (7,42 à 10 h 20, 4,75 à
  14 h 07, 5,26 à 9 h 48, 5,03 le 9/12, 4,75 le 8/12, 5,28 deux fois le
  7/12) ; fenêtres de 2 s de **5,08** à la première (maximum 5,23 à
  28,73 s) à **4,04 bar·s/g** en fin, perte de 23 % : la galette
  **s'ouvre** sur le déclin, comme le 8/12 (5,36 → 4,16) et le 10/12
  (6,15 → 4,55 ; 5,44 → 4,05), et non comme à 10 h 20 (7,24 → 12,76),
  soit ≈ 1,35 g/s à 5,46 bar en fin.
- Temps à ≥ 8 bar : 5,45 s (7,90 ; 5,56 ; 7,75 ; 7,14 ; 6,02 ; 6,33 et
  7,70 s). Depuis 8 bar : **11,52 s, 1,41 g/s** en tasse, 1,36 ml/s
  d'amont (18,95 s, 0,93 g/s à 10 h 20 ; 12,01 s, 1,35 g/s à 14 h 07 ;
  15,11 s, 1,17 g/s à 9 h 48 ; 12,33 s, 1,36 g/s le 8/12).
- **19,7 g à l'arrêt** (33,67 s, `weight >= 20 (anticipation)`),
  **20,1 g en poids final**, **0,4 g de gouttes**. **Ratio 2,69** sur
  7,5 g. Du début du remplissage à l'arrêt : **25,56 s** (32,30 ; 25,02 ;
  27,93 ; 26,78 ; 25,41 ; 26,93 et 28,33 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **11/12 14 h 42, puck screen, guide** | **2,1 s** | **5,2 s** | **8,6 s** | **14,4 s** |
  | 11/12 10 h 20, sans puck screen, sans guide, panier froid | 2,3 s | 6,3 s | 10,7 s | 19,2 s |
  | 10/12 14 h 07, sans puck screen, galette dégradée | 1,0 s | 4,1 s | 7,8 s | 13,7 s |
  | 10/12 9 h 48, sans puck screen, « excellent » | 2,0 s | 5,9 s | 9,9 s | 16,7 s |
  | 08/12 14 h 17, sans puck screen, « excellent » | 1,7 s | 5,0 s | 8,4 s | 14,4 s |

**Thermique.** NTC à 90,01 °C au départ, 90,12 °C à la fin de la
précharge, **90,70 °C à la fin du remplissage** (92,02 °C à 10 h 20,
92,21 °C à 14 h 07, 92,97 °C à 9 h 48), **+1,65 °C pendant la montée**
(+0,14 °C à 10 h 20, −0,69 °C à 14 h 07, −0,08 °C à 9 h 48), 92,35 °C au
début de l'infusion. Pompe en marche, 90,12 à 92,74 °C (89,78 à
92,26 °C à 10 h 20) ; 91,55 °C à l'arrêt. **Tasse : 92,04 °C,
+2,04 °C sur la consigne** (+1,73 °C à 10 h 20, +1,79 °C à 14 h 07,
+2,82 °C à 9 h 48, +0,47 °C le 9/12, +2,83 °C le 8/12).

Énergie SSR par phase (table du rapport) : précharge 8,42 kJ,
remplissage 10,74 kJ, montée 0,00 kJ, infusion 0,83 kJ, purge 0,00 kJ,
soit **20,0 kJ** (22,5 kJ à 10 h 20, 19,2 kJ à 14 h 07) ; **19,2 kJ avant
la montée** (19,5 et 19,1 kJ). Commande : 718 %·s à la précharge, 894 au
remplissage, 0 à la montée, 58 à l'infusion (235 à 10 h 20, 0 à 14 h 07).

**Routine** : guide ouvert à **88,67 °C, sous la consigne** ; rinçage de
5,0 s, 30,5 ml, 26,4 g, 0,20 bar, NTC 88,6 → 88,8 °C. Retour à la
consigne en 42,2 s (minimum de 85,1 °C). Porte-filtre en place
**248,2 s** après la consigne (536,4 s le 10/12 à 14 h 07, 977,3 s à
9 h 48) ; préparation de 102,1 s. Tasse de 117,9 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; profil de la capture identique au fichier ; trois phases | 1.2.2 / 1.2.2 ; identique @ `f0a8d87` ; trois phases : atteint |
| Moulin, dose | chiffre 27 ; grains et mouture pesés, 7,5 g (écart grains − mouture noté) ; ratio = poids final / dose pesée | 27 ; 7,5 g de mouture ; **poids des grains non rapporté**, écart non noté ; ratio 2,69 |
| Préparation | WDT, **puck screen** ; guide utilisé ou non, panier préchauffé ou non, noté | **puck screen posé** : atteint ; guide, porte-filtre rincé |
| Routine | si guide : NTC à l'ouverture (à la consigne ou non), retour à la consigne et durée sur le groupe notés | **88,67 °C**, sous la consigne ; 42,2 s ; 248,2 s |
| Précharge | phase de 7,9 à 8,2 s ; SSR 8,3 à 9,0 kJ | 8,11 s ; 8,42 kJ : atteint |
| Remplissage | 3,9 ± 0,3 ml/s ; fin à 10 s, 37 à 41 ml ; pression de fin et repères 1 et 2 bar notés (sans puck screen : 1,63 à 2,62 bar, 2 bar à 36,5 à 41,4 ml) | 3,74 ml/s ; 10,10 s ; 37,8 ml : atteint ; **1,60 bar**, 1 bar à 33,3 ml, 2 bar à 40,2 ml : dans la plage sans puck screen pour les repères, fin juste dessous |
| Mouillage | goutte : volume d'amont et temps dans la montée notés (sans puck screen : 39,0 à 47,0 ml, +0,0 à +1,9 s) | 43,0 ml ; +1,42 s : dans la plage sans puck screen |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,95 bar ; 8 g entre 6,3 et 9,5 s | +3,93 s ; 8,78 bar ; 7,23 s : atteint |
| Déclin | fenêtres de 2 s notées, et leur sens ; 0,4 à 1,4 g/s à 5,4 bar | **5,08 → 4,04** bar·s/g, la galette s'ouvre ; ≈ 1,35 g/s : atteint |
| Infusion | phase de 8 à 13,5 s ; depuis 8 bar, 12 à 19 s | 8,23 s : atteint ; **11,52 s** : juste sous la plage |
| Durée | du remplissage à l'arrêt : 25 à 32,5 s | 25,56 s : atteint, en bas de la plage |
| Arrêt | 19,5 à 19,6 g gagnés ; gouttes sous 1,2 g ; final 19,8 à 20,8 g ; ratio 2,64 à 2,77 | **19,7 g** ; 0,4 g ; 20,1 g ; 2,69 : arrêt 0,1 g au-dessus, le reste atteint |
| Chauffe | tasse entre +2,3 et +3,8 °C si le guide s'ouvre à la consigne et le porte-filtre reste ≥ 800 s ; sinon ≈ +1,5 à +2,5 °C | guide sous la consigne, 248 s ; **+2,04 °C** : dans la seconde plage |
| Mesures | si échantillon : TDS et extraction, au regard de 7,62 % et 21,0 % (10/12 à 14 h 07) et de 7,65 % et 20,5 % (7/12 à 9 h 46) | **7,95 %, 21,3 %** : les plus hauts des trois |
| Tasse | au regard des deux « excellent » et des deux « très bon » sans puck screen : ce que le puck screen change | « très plaisant, un peu plus acide », apprécié |

**Lecture.**

- *Galette dans la plage des « excellent », mesuré.* 4,52 bar·s/g sur le
  déclin, qui s'ouvre de 5,08 à 4,04 bar·s/g ; 18 g à 14,4 s de la
  montée, comme le 8/12 à 14 h 17 (14,4 s, 4,75 bar·s/g). La galette
  resserrée de 10 h 20 (7,42 bar·s/g, résistance qui monte) ne se
  reproduit pas.
- *Effet du puck screen sur la galette, non séparé.* Face au 10/12 à
  9 h 48 et au 8/12 à 14 h 17, seul le puck screen change, et la
  résistance (4,52 contre 5,26 et 4,75 bar·s/g) reste dans les ± 18 % que
  le tassage donne à mouture égale (mesuré en octobre). Le remplissage
  (1,60 bar) et la goutte (43,0 ml) sont ceux des infusions sans lui :
  l'estimation de 2,0 à 2,5 bar avec lui ne se vérifie pas. Face à 10 h 20,
  puck screen et guide changent ensemble, et rien dans la capture ne
  sépare leurs effets sur la galette.
- *Extraction plus haute, mesuré sur un échantillon.* 21,3 % pour 21,0 %
  (10/12 à 14 h 07) et 20,5 % (7/12 à 9 h 46), avec une infusion parmi
  les plus rapides. Le TDS (7,95 contre 7,62 %) monte davantage que
  l'extraction, le poids final étant plus bas (20,1 contre 20,6 g) : une
  tasse plus concentrée peut rendre l'acidité plus présente (hypothèse non
  testée). Une seule mesure par infusion : l'écart de 0,3 point
  d'extraction n'a pas de répétabilité connue.
- *Chauffe, mesuré ; répartition non expliquée.* +2,04 °C après 248 s sur
  le groupe et un guide ouvert sous la consigne, dans la plage attendue
  hors routine longue. La même énergie avant la montée (19,2 kJ) ne fait
  monter la NTC que de 0,58 °C au remplissage (≈ 1,8 à 2,9 °C aux trois
  précédentes) et de 1,65 °C à la montée : la hausse arrive plus tard.
  Une chaudière moins longtemps stabilisée à la consigne (42 s de retour,
  248 s ensuite) peut absorber davantage au début (hypothèse non testée).

### 15 décembre, 9 h 11 — `261215-091337`

**Contexte.** Neuvième infusion avec **Dark Chocolate**. Le profil de
l'en-tête est celui de `profiles/dark-chocolate.json` @ `f0a8d87`, sauf
**l'arrêt de « Lever Decline », à 17 g au lieu de 20 g** (réglé à
l'écran, fichier non exporté). C'est le seul réglage changé depuis le 11/12
à 14 h 42. Précharge de 8 s à 90 %, puck screen comme le 11/12 à 14 h 42
(non mentionné, donc inchangé). Écran et sensors 1.2.2. MPB015, ViCafé,
Philos 27, **7,5 g de mouture** (dose de l'extraction ; poids des grains
non rapporté). **Avec le guide**, balance à 0,0 g au début du
remplissage. Boîtier de l'écran à 34,9 °C et 34,1 %. **TDS 8,95 %**
(indice 1,34890, prisme 23,3 °C, échantillon 23,7 °C), **extraction
20,6 %** (8,95 % × 17,3 g / 7,5 g).

**Observé par David.** Cible baissée à 17 g « pour avoir un peu plus
d'acidité » ; « très content du résultat ».

**Définitions.** Celles du 11/12 à 14 h 42. Avec l'arrêt à 17 g, le
déclin est encore en cours à l'arrêt : les fenêtres de 2 s couvrent sa
partie haute, à pression moyenne plus élevée (6,74 contre 6,43 bar).

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,12 s | — | 0,70 → 0,80 bar |
| Remplissage (Soft Soak) | 8,12 s | 9,98 s | 38,2 ml (3,82 ml/s) | 0,80 → **1,77 bar** |
| Montée (Cocoa Peak) | 18,10 s | **7,76 s** | 14,5 ml (1,86 ml/s) | 1,77 → 8,73 bar |
| Infusion (Lever Decline) | 25,86 s | **6,86 s** | 7,2 ml (1,05 ml/s) | 8,73 → 5,52 bar (max 8,77) |

- **Remplissage** fini à l'échéance de 10 s, à 1,77 bar (1,69 bar au
  dernier échantillon de la phase ; 1,60 bar le 11/12 à 14 h 42). Repères
  depuis son début : 1 bar à **8,38 s et 32,9 ml** (8,54 s, 33,3 ml),
  2 bar à **10,36 s et 39,4 ml**, déjà dans la montée (10,71 s, 40,2 ml).
- **Goutte** (0,3 g) à 19,50 s, **+1,41 s** dans la montée, à **42,6 ml**
  d'amont et 3,94 bar (43,0 ml et +1,42 s le 11/12 à 14 h 42).
- **8 bar à 21,95 s, +3,85 s** après le début de la montée, 3,2 g en
  tasse (+3,93 s, 3,4 g). Pression maximale **8,79 bar** à 25,50 s.
  Montée finie à 8 g en **7,76 s** (7,23 s).
- **Infusion** : la consigne passe de 8,8 à 5,5 bar en 6 s. L'arrêt tombe
  0,86 s après la fin de la transition, à 5,52 bar. Pompe à 33–39 % sur le
  plateau du script. Régulation au script : pression pendant 5,3 s, débit
  en tasse pendant 0,7 s.
- **Galette sur le déclin** (script, 27,86 à 32,56 s, 6,74 ± 0,79 bar,
  1,23 g/s, 1,02 ml/s) : **5,50 bar·s/g** (4,52 le 11/12 à 14 h 42).
  Fenêtres de 2 s de **6,01** (maximum, à 28,89 s) à **4,89 bar·s/g** en
  fin, perte de 19 % : la galette **s'ouvre**, comme le 11/12 à 14 h 42
  (5,23 au maximum, puis 4,04). Les fenêtres de même rang sont environ 15 %
  plus hautes qu'au 11/12.
- Temps à ≥ 8 bar : 5,91 s (5,45 s). Depuis 8 bar : **10,77 s,
  1,24 g/s** en tasse, 1,16 ml/s d'amont (11,52 s, 1,41 g/s).
- **16,6 g à l'arrêt** (32,72 s, `weight >= 17 (anticipation)`, soit
  17 − 0,5 g), **17,3 g en poids final**, 0,6 g de gouttes. **Ratio
  2,30** sur 7,5 g (2,69 le 11/12). Du début du remplissage à l'arrêt :
  **24,60 s** (25,56 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g | 18 g |
  | --- | ---: | ---: | ---: | ---: |
  | **15/12 9 h 11, cible 17 g** | **1,9 s** | **5,4 s** | **9,3 s** | — |
  | 11/12 14 h 42, cible 20 g, puck screen | 2,1 s | 5,2 s | 8,6 s | 14,4 s |
  | 10/12 9 h 48, « excellent » | 2,0 s | 5,9 s | 9,9 s | 16,7 s |

**Thermique.** NTC à 90,01 °C au départ, 90,03 °C à la fin de la
précharge, **92,69 °C à la fin du remplissage** (+2,49 °C au script ;
90,70 °C le 11/12 à 14 h 42), −0,17 °C pendant la montée, 92,52 °C au
début de l'infusion. Pompe en marche, de 90,03 à 92,91 °C ; 92,81 °C à
l'arrêt. **Tasse : 92,45 °C, +2,45 °C sur la consigne** (+2,04 °C le 11/12
à 14 h 42). Énergie SSR : précharge 8,36 kJ, remplissage 10,65 kJ,
montée 0,20 kJ, infusion 0 ; **19,0 kJ avant la montée** (19,2 kJ).
Commande : 713 %·s à la précharge, 897 au remplissage, 10 à la montée,
0 à l'infusion.

**Routine** : guide ouvert à **86,91 °C, sous la consigne** ; rinçage de
5,0 s, 30,1 ml, 28,9 g, 0,17 bar, NTC de 87,2 à 86,9 °C. Retour à la
consigne en 74,2 s (minimum de 79,6 °C). Porte-filtre en place
**1 269,6 s** après la consigne (248,2 s le 11/12) ; préparation de
139,7 s. Tasse de 117,8 g.

**Attendus vérifiés.** L'entrée du 11/12 à 14 h 42 ne fixe pas de
prochaine infusion. Tout est donc comparé à elle, seul l'arrêt ayant
changé.

| Point | Au 11/12 à 14 h 42 (20 g) | Mesuré (17 g) |
| --- | --- | --- |
| Remplissage | 10,10 s, 37,8 ml, 1,60 bar | 9,98 s, 38,2 ml, 1,77 bar : identique |
| Goutte | 43,0 ml, +1,42 s | 42,6 ml, +1,41 s : identique |
| Montée | 8 bar à +3,93 s ; 8 g en 7,23 s | +3,85 s ; 7,76 s |
| Déclin | 5,08 → 4,04 bar·s/g (max 5,23) | 6,01 → 4,89 bar·s/g, la galette s'ouvre aussi |
| Arrêt | 19,7 g ; final 20,1 g ; ratio 2,69 | 16,6 g ; 17,3 g ; 2,30 |
| Durée | du remplissage à l'arrêt : 25,56 s | 24,60 s |
| Chauffe | +2,04 °C, 248 s sur le groupe | +2,45 °C, 1 270 s sur le groupe |
| Mesures | TDS 7,95 %, extraction 21,3 % | **TDS 8,95 %, extraction 20,6 %** |
| Tasse | « très plaisant, un peu plus acide » | « très content », plus d'acidité recherchée |

**Lecture.**

- *L'arrêt plus tôt retire 3 g d'une queue très diluée, estimé sur deux
  infusions.* Le 11/12, 7,5 g × 21,3 % donnaient 1,60 g de solides ;
  aujourd'hui, 7,5 g × 20,6 % en donnent 1,55 g. Les 2,8 g de plus du
  11/12 n'apportaient donc que ≈ 0,05 g de solides : leur TDS est
  d'environ 1,9 %. La tasse gagne 1 point de TDS (8,95 contre 7,95 %) pour
  0,7 point d'extraction en moins. Ce calcul compare deux galettes
  différentes (5,50 contre 4,52 bar·s/g) avec une seule mesure de TDS
  chacune. L'écart d'extraction est du même ordre que ce que deux galettes
  peuvent donner.
- *Galette un peu plus serrée que le 11/12, mesuré.* Les fenêtres de 2 s
  sont environ 15 % plus hautes, et 10 g arrivent 0,7 s plus tard dans la
  montée. Le tassage fait ± 18 % à mouture égale. Remplissage et goutte
  sont identiques au 11/12.
- *Chauffe, mesuré.* +2,45 °C avec un porte-filtre resté 1 270 s sur le
  groupe et un guide ouvert sous la consigne. C'est le bas de la plage
  « routine longue » (+2,3 à +3,8 °C). Cette fois, la NTC monte au
  remplissage (+2,49 °C), comme aux infusions avant le 11/12 à 14 h 42.

**Décision (David).** Répéter cette infusion à l'identique, pour mesurer
de nouveau le TDS et confirmer qu'à 17 g la tasse est plus concentrée.
L'infusion d'après se fera au **porte-filtre à bec**, pour voir son effet
sur la télémétrie.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), arrêt à **17 g** réglé à l'écran, anticipation 0,5 g,
précharge de 8 s ; Philos 27, 7,5 g de ViCafé, puck screen, porte-filtre
sans fond ; TDS sur un échantillon.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 17 g ; trois phases |
| Remplissage | fin à l'échéance de 10 s, 37 à 41 ml ; 1,5 à 2,7 bar en fin |
| Goutte | 39 à 47 ml d'amont, de +0,0 à +1,9 s dans la montée |
| Montée | 8 bar entre +2,5 et +4 s ; pression maximale de 8,7 à 8,95 bar ; 8 g entre 6,3 et 9,5 s |
| Déclin | 4,5 à 7,4 bar·s/g (plage des Dark Chocolate) ; fenêtres de 2 s notées, avec leur sens |
| Arrêt | 16,5 à 16,7 g ; gouttes sous 1,2 g ; final de 16,9 à 17,6 g ; ratio de 2,25 à 2,35 |
| Durée | du remplissage à l'arrêt : 22,5 à 30 s |
| Chauffe | +2,3 à +3,8 °C si le guide s'ouvre à la consigne et que le porte-filtre reste ≥ 800 s sur le groupe ; sinon ≈ +1,5 à +2,5 °C |
| Mesures | **TDS de 8,5 à 9,4 %**, au-dessus des 7,62 à 7,95 % des infusions à 20 g : la concentration est confirmée ; extraction de 20,0 à 21,3 % |
| Tasse | au regard de ce matin : même acidité, ou non |

**Infusion d'après (bec), à lire.** Même profil, même arrêt. Attendus
tirés des infusions au bec d'octobre : rien en tasse avant ≈ 8 bar ; la
goutte et les 8 g arrivent 1 à 2 s plus tard dans la montée, et la montée
s'allonge d'autant ; ≈ 2 g de gouttes après l'arrêt, d'où ≈ 18 à 19 g en
final. Ces trois chiffres fixeront la fin de la montée (poids abaissé, ou
sortie `pumped`) et l'anticipation d'arrêt.

### 15 décembre, 15 h 46 — `261215-154827`

**Contexte.** Répétition de l'infusion de 9 h 11 : Dark Chocolate
(`profiles/dark-chocolate.json` @ `f0a8d87`). Arrêt à **17 g** réglé à
l'écran, anticipation de 0,5 g, précharge de 8 s ; en-tête identique à
celui de 9 h 11. Écran et sensors 1.2.2. MPB015, ViCafé, Philos 27, puck
screen, porte-filtre sans fond. **Dose un peu légère, plus près de
7,45 g que de 7,55 g** (David) : 7,45 g retenus pour le ratio et
l'extraction. **Avec le guide**, balance à 0,0 g au début du remplissage.
Boîtier de l'écran à 35,8 °C et 30,9 %. **TDS 8,63 %** (indice 1,34833,
prisme 26,0 °C, échantillon 26,2 °C), **extraction 20,2 %** sur 7,45 g
(20,1 % sur 7,5 g, chiffre de coffeetool : 8,63 % × 17,4 g / 7,5 g).

**Observé par David.** « Le débit était plus élevé. » Goût « moins bon que
ce matin, mais bon ».

**Définitions.** Celles du 15/12 à 9 h 11. Le déclin s'arrête avant la
fin de sa transition. La fenêtre de résistance du script couvre
seulement 2,2 s, à 7,45 bar en moyenne, et ne se compare qu'à la partie
haute du déclin des autres infusions.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,66 → 0,72 bar |
| Remplissage (Soft Soak) | 8,01 s | 10,01 s | 39,0 ml (3,89 ml/s) | 0,72 → **1,92 bar** |
| Montée (Cocoa Peak) | 18,02 s | **5,20 s** | 16,5 ml (3,17 ml/s) | 1,92 → 8,87 bar |
| Infusion (Lever Decline) | 23,22 s | **4,41 s** | 7,6 ml (1,73 ml/s) | 8,87 → **6,75 bar** |

- **Remplissage** fini à l'échéance de 10 s, à 1,92 bar (1,77 bar à
  9 h 11). Repères depuis son début : 1 bar à **7,83 s et 30,1 ml**
  (8,38 s, 32,9 ml), 2 bar à **10,19 s et 39,8 ml**, dans la montée
  (10,36 s, 39,4 ml).
- **Goutte** (0,3 g) à 18,65 s, **+0,63 s** dans la montée, à **41,4 ml**
  d'amont et 2,60 bar (+1,41 s, 42,6 ml à 9 h 11).
- **8 bar à 21,15 s, +3,13 s**, déjà **4,3 g** en tasse (+3,85 s, 3,2 g).
  Pression maximale **8,87 bar** à 23,22 s. Montée finie à 8 g en
  **5,20 s**, la plus courte des Dark Chocolate (7,76 s à 9 h 11 ; de
  6,37 à 9,02 s avant).
- **Infusion** : l'arrêt tombe 4,41 s après le début de la transition de
  6 s, à **6,75 bar** ; la pression de 5,5 bar n'est jamais atteinte.
  Régulation au script : pression pendant 3,7 s.
- **Galette** (script, 25,29 à 27,45 s, 7,45 ± 0,36 bar, 1,90 g/s,
  1,67 ml/s) : **3,93 bar·s/g**, 3,95 ramené à 7,5 g. Fenêtres de 2 s de
  3,96 à 3,95 bar·s/g, sans perte sur une fenêtre aussi courte. C'est la
  plus faible des Dark Chocolate (4,52 à 7,42 bar·s/g), 29 % sous celle
  de 9 h 11 (5,50).
- Temps à ≥ 8 bar : 4,26 s (5,91 s). Depuis 8 bar : **6,48 s,
  1,89 g/s** en tasse, 1,80 ml/s d'amont (10,77 s, 1,24 g/s).
- **16,5 g à l'arrêt** (27,63 s, `weight >= 17 (anticipation)`), **17,4 g
  en poids final**, 0,9 g de gouttes. **Ratio 2,34** sur 7,45 g. Du début
  du remplissage à l'arrêt : **19,51 s** (24,60 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **15/12 15 h 46, 17 g, ≈ 7,45 g** | **1,1 s** | **3,6 s** | **6,3 s** |
  | 15/12 9 h 11, 17 g | 1,9 s | 5,4 s | 9,3 s |
  | 11/12 14 h 42, 20 g | 2,1 s | 5,2 s | 8,6 s |

**Thermique.** NTC à 90,01 °C au départ et à la fin de la précharge,
**92,76 °C à la fin du remplissage** (+2,70 °C au script), −0,05 °C
pendant la montée. Pompe en marche, de 89,99 à 92,95 °C ; 92,67 °C à
l'arrêt. **Tasse : 92,73 °C, +2,73 °C sur la consigne** (+2,45 °C à
9 h 11). Énergie SSR : précharge 8,50 kJ, remplissage 11,06 kJ, montée
0,42 kJ, infusion 0 ; **19,6 kJ avant la montée** (19,0 kJ). Commande :
709 %·s à la précharge, 901 au remplissage, 16 à la montée, 0 à
l'infusion.

**Routine** : guide ouvert à **87,38 °C, sous la consigne** ; rinçage de
5,0 s, 29,7 ml, 32,2 g, **8,87 bar au maximum** (0,17 bar à 9 h 11),
NTC de 87,4 à 86,7 °C. Retour à la consigne en **435,1 s** (minimum de
78,4 °C ; 74,2 s à 9 h 11). Porte-filtre en place **1 445,5 s** après la
consigne ; préparation de 102,0 s. Tasse de 125,1 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 17 g ; trois phases | 1.2.2 / 1.2.2 ; arrêt à 17 g ; trois phases : atteint |
| Remplissage | fin à l'échéance de 10 s, 37 à 41 ml ; 1,5 à 2,7 bar en fin | 10,01 s ; 39,0 ml ; 1,92 bar : atteint |
| Goutte | 39 à 47 ml d'amont, de +0,0 à +1,9 s | 41,4 ml ; +0,63 s : atteint |
| Montée | 8 bar entre +2,5 et +4 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 6,3 et 9,5 s | +3,13 s ; 8,87 bar : atteint ; **8 g en 5,20 s : non atteint**, trop rapide |
| Déclin | 4,5 à 7,4 bar·s/g ; fenêtres notées | **3,93 bar·s/g : non atteint**, sous la plage ; fenêtres plates, 2,2 s seulement |
| Arrêt | 16,5 à 16,7 g ; gouttes sous 1,2 g ; final de 16,9 à 17,6 g ; ratio de 2,25 à 2,35 | 16,5 g ; 0,9 g ; 17,4 g ; 2,34 : atteint |
| Durée | du remplissage à l'arrêt : 22,5 à 30 s | **19,51 s : non atteint** |
| Chauffe | guide sous la consigne : ≈ +1,5 à +2,5 °C | **+2,73 °C**, au-dessus ; dans la plage d'une routine longue (+2,3 à +3,8 °C), avec 1 446 s sur le groupe |
| Mesures | TDS de 8,5 à 9,4 % ; extraction de 20,0 à 21,3 % | **8,63 %** ; **20,2 %** : atteint |
| Tasse | même acidité, ou non | « moins bon que ce matin, mais bon » |

**Lecture.**

- *La concentration à 17 g est confirmée, mesuré.* Le TDS est de 8,63 %,
  contre 8,95 % à 9 h 11 et 7,62 à 7,95 % à 20 g. Il reste au-dessus des
  infusions à 20 g, alors que cette galette est la plus rapide des Dark
  Chocolate. L'extraction (20,2 %) n'est qu'à 0,4 point de celle de
  9 h 11, avec une infusion de 5 s plus courte.
- *Galette beaucoup plus rapide, mesuré ; cause estimée.* Sa résistance
  est 29 % sous celle de 9 h 11, alors que la dose n'a que ≈ 1 % de
  moins (7,45 contre 7,5 g). La dose ne suffit pas à l'expliquer. Le
  tassage ou la répartition (± 18 % à mouture égale) et la variabilité du
  moulin restent possibles ; rien dans la capture ne les sépare. Le
  remplissage et la goutte sont dans la plage : l'écart se voit dès que
  la galette est sous pression.
- *Avec un arrêt au poids, la galette rapide raccourcit le déclin,
  mesuré.* L'arrêt tombe à 6,75 bar, avant la fin de la transition : à
  17 g, le profil ne parcourt tout le déclin que si la galette est assez
  lente. Le temps passé en déclin dépend donc de la galette.
- *Rinçage à 8,87 bar, mesuré, sans cause établie.* Comme les rinçages
  au-dessus de 0,7 bar d'octobre et de novembre. Le retour à la consigne
  (435 s, minimum de 78,4 °C) est le plus long récemment.
- *Goût en retrait, rapproché de la galette rapide (hypothèse non
  testée).* La tasse est moins bonne que celle de 9 h 11 avec 0,3 point de
  TDS et 0,4 point d'extraction en moins. Elle a passé 5 s de moins sous
  pression et a quitté le déclin à 6,75 bar. Rien ne dit lequel de ces
  écarts se goûte.

**Décision (David), déjà prise à 9 h 11.** L'infusion suivante se fera au
**porte-filtre à bec**, pour voir son effet sur la télémétrie.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), arrêt à 17 g réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; Philos 27, 7,5 g de ViCafé, puck screen ;
**porte-filtre à bec**, même tassage (pas sur le support troué) ; TDS si
David garde un échantillon. Les plages ci-dessous partent des deux
infusions du 15/12, décalées par ce que le bec a montré en octobre.

| Point | Attendu |
| --- | --- |
| Remplissage | inchangé : fin à 10 s, 37 à 41 ml, 1,5 à 2,7 bar |
| Goutte | 0,3 g pas avant ≈ 8 bar : de +3 à +5 s dans la montée (au lieu de +0,6 à +1,4 s) ; volume d'amont noté |
| 8 bar | entre +2,5 et +4 s ; **0 à 2 g en tasse** (3,2 à 4,3 g sans fond) |
| Montée | 8 g de 1 à 2 s plus tard qu'à galette égale, soit 6,5 à 11 s ; volume pompé noté (14,5 et 16,5 ml sans fond) |
| Arrêt | 16,5 à 16,7 g ; **gouttes de 1,5 à 2,5 g** ; final de 18 à 19 g |
| Galette | à lire contre les 3,9 à 5,5 bar·s/g du 15/12 ; son effet est mêlé au retard du bec sur le poids |
| Tasse | au regard de 9 h 11 et 15 h 46 |

### 16 décembre, 9 h 11 — `261216-091348`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 16 g** réglé à l'écran au lieu de 17 g, anticipation
de 0,5 g, précharge de 8 s ; en-tête identique au fichier sauf l'arrêt.
Écran et sensors 1.2.2. MPB015, ViCafé, Philos 27, 7,5 g, puck screen,
**porte-filtre sans fond** : l'essai au bec prévu n'est pas fait. Avec le
guide, balance à 0,0 g au début du remplissage. Boîtier de l'écran à
35,9 °C et 32,6 %. **TDS 9,22 %** (indice 1,34938, prisme 24,6 °C,
échantillon 24,6 °C), **extraction 20,2 %** (9,22 % × 16,4 g / 7,5 g).

**Observé par David.** Il ne reste que 2 ou 3 cafés dans le sachet. Il
fait varier le poids cible d'une infusion à l'autre, en « salami TDS sur
plusieurs cafés », pour mesurer à quel point la queue de l'infusion est
de l'eau qui dilue. Goût « un peu plus amer » ; il préfère 17 g pour
l'instant.

**Définitions.** Celles du 15/12 ; seuil de 8 bar par
`--target-pressure-bar 9`. L'arrêt tombe à 6,31 bar, 5,14 s après le
début de la transition de 6 s : comme à 15 h 46 le 15/12, la fenêtre de
résistance (7,20 bar en moyenne) ne se compare qu'à la partie haute du
déclin.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,05 s | — | 0,59 → 0,68 bar |
| Remplissage (Soft Soak) | 8,05 s | 10,11 s | 36,5 ml (3,62 ml/s) | 0,68 → **1,42 bar** |
| Montée (Cocoa Peak) | 18,16 s | **8,09 s** | 19,7 ml (2,43 ml/s) | 1,42 → 8,76 bar |
| Infusion (Lever Decline) | 26,25 s | **5,14 s** | 6,8 ml (1,33 ml/s) | 8,76 → **6,18 bar** |

- **Remplissage** fini à l'échéance de 10 s, à 1,42 bar, la plus basse
  des Dark Chocolate récentes (1,60 à 1,92 bar du 11/12 à 14 h 42 au 15/12). Repères
  depuis son début : 1 bar à **8,48 s et 30,9 ml** (8,38 s, 32,9 ml à
  9 h 11 le 15/12), 2 bar à **11,19 s et 40,2 ml**, dans la montée.
- **Goutte** (0,3 g) à 20,37 s, **+2,20 s** dans la montée, à **45,0 ml**
  d'amont et 3,78 bar (+1,41 s et 42,6 ml à 9 h 11 le 15/12).
- **8 bar à 22,36 s, +4,20 s**, 2,9 g en tasse (+3,85 s, 3,2 g). Pression
  maximale **8,78 bar** à 25,63 s. Montée finie à 8 g en **8,09 s**
  (7,76 s ; 5,20 s à 15 h 46).
- **Infusion** : arrêt 5,14 s après le début de la transition, à 6,31 bar
  au dernier échantillon de la phase. Régulation au script : pression
  pendant 4,6 s. Pompe à 35–40 % sur le plateau du script.
- **Galette** (script, 28,30 à 31,23 s, 7,20 ± 0,47 bar, 1,43 g/s,
  1,23 ml/s) : **5,04 bar·s/g**, entre les deux du 15/12 (5,50 et 3,93).
  Fenêtres de 2 s de **5,13** (maximum, à 29,31 s) à **4,82 bar·s/g**,
  perte de 6 % sur une fenêtre courte.
- Temps à ≥ 8 bar : 5,71 s (5,91 et 4,26 s le 15/12). Depuis 8 bar :
  **9,02 s, 1,42 g/s** en tasse, 1,34 ml/s d'amont.
- **15,7 g à l'arrêt** (31,39 s, `weight >= 16 (anticipation)`), **16,4 g
  en poids final**, 0,7 g de gouttes. **Ratio 2,19.** Du début du
  remplissage à l'arrêt : **23,34 s** (24,60 et 19,51 s le 15/12).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **16/12 9 h 11, 16 g** | **2,7 s** | **5,8 s** | **9,3 s** |
  | 15/12 15 h 46, 17 g, ≈ 7,45 g | 1,1 s | 3,6 s | 6,3 s |
  | 15/12 9 h 11, 17 g | 1,9 s | 5,4 s | 9,3 s |
  | 11/12 14 h 42, 20 g | 2,1 s | 5,2 s | 8,6 s |

**Thermique.** NTC à 89,96 °C au départ, 89,97 °C à la fin de la
précharge, **92,13 °C à la fin du remplissage** (+2,28 °C au script),
+0,11 °C pendant la montée, 92,25 °C au début de l'infusion. Pompe en
marche, de 89,97 à 92,51 °C ; 91,89 °C à l'arrêt. **Tasse : 92,13 °C,
+2,13 °C sur la consigne** (+2,45 et +2,73 °C le 15/12). Énergie SSR :
précharge 8,66 kJ, remplissage 10,35 kJ, montée 0,36 kJ, infusion 0 ;
**19,0 kJ avant la montée** (19,0 et 19,6 kJ). Commande : 712 %·s à la
précharge, 888 au remplissage, 26 à la montée, 0 à l'infusion.

**Routine** : guide ouvert à **87,90 °C, sous la consigne** ; rinçage de
5,0 s, 29,7 ml, 29,9 g, 0,17 bar, NTC de 89,3 à 89,2 °C. Le rapport
compte le retour à la consigne à 0,0 s (consigne marquée atteinte à la fin
du rinçage, NTC à 89,2 °C ; minimum de 82,9 °C ensuite). Cause non
vérifiée. Porte-filtre en place **1 291,8 s** après la consigne ;
préparation de 109,0 s. Tasse de 125,2 g.

**Attendus vérifiés.** L'infusion prévue (porte-filtre à bec) n'est pas
faite : ses attendus propres (goutte vers 8 bar, 1,5 à 2,5 g de gouttes)
sont sans objet. La comparaison se fait sur les plages sans fond fixées le
15/12 à 9 h 11, l'arrêt ramené de 17 à 16 g.

| Point | Attendu (sans fond, arrêt ramené à 16 g) | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt ; trois phases | 1.2.2 / 1.2.2 ; arrêt à 16 g ; trois phases : atteint |
| Remplissage | fin à 10 s, 37 à 41 ml, 1,5 à 2,7 bar | 10,11 s ; **36,5 ml ; 1,42 bar : juste sous la plage** |
| Goutte | 39 à 47 ml, de +0,0 à +1,9 s | 45,0 ml : atteint ; **+2,20 s : juste au-dessus** |
| Montée | 8 bar entre +2,5 et +4 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 6,3 et 9,5 s | **+4,20 s : juste au-dessus** ; 8,78 bar ; 8,09 s : atteint |
| Déclin | 4,5 à 7,4 bar·s/g | 5,04 bar·s/g : atteint ; 5,13 → 4,82 |
| Arrêt | 15,5 à 15,7 g ; gouttes sous 1,2 g ; final de 15,9 à 16,6 g ; ratio de 2,12 à 2,21 | 15,7 g ; 0,7 g ; 16,4 g ; 2,19 : atteint |
| Durée | du remplissage à l'arrêt : 22,5 à 30 s | 23,34 s : atteint |
| Chauffe | guide sous la consigne : ≈ +1,5 à +2,5 °C | +2,13 °C : atteint |
| Mesures | à solides égaux à ceux du 15/12 (≈ 1,52 g), TDS ≈ 9,3 % ; extraction de 20,0 à 20,6 % | **9,22 %** ; **20,2 %** : atteint |
| Tasse | — | « un peu plus amer » ; 17 g préféré |

**Salami TDS sur six infusions.** Les six Dark Chocolate à 7,5 g avec un
TDS, Philos 27 et ViCafé. Solides dissous = TDS × poids final (poids de
l'extraction de chaque entrée).

| Infusion | Poids final | TDS | Solides | Extraction | Galette |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7/12 9 h 46, sans puck screen | 20,1 g | 7,65 % | 1,54 g | 20,5 % | 5,29 bar·s/g |
| 10/12 14 h 07, sans puck screen, ≈ 7,45 g | 20,6 g | 7,62 % | 1,57 g | 21,0 % | 4,75 bar·s/g |
| 11/12 14 h 42 | 20,1 g | 7,95 % | 1,60 g | 21,3 % | 4,52 bar·s/g |
| 15/12 9 h 11 | 17,3 g | 8,95 % | 1,55 g | 20,6 % | 5,50 bar·s/g |
| 15/12 15 h 46, ≈ 7,45 g | 17,4 g | 8,63 % | 1,50 g | 20,1 % | 3,93 bar·s/g |
| **16/12 9 h 11** | **16,4 g** | **9,22 %** | **1,51 g** | **20,2 %** | **5,04 bar·s/g** |

Droite des solides en fonction du poids final, sur les six points :
**+0,015 g de solides par gramme en tasse** (± 0,007, écart-type de la
pente), soit une queue à **≈ 1,5 % de TDS** (de 0,8 à 2,1 % à un
écart-type). Les points s'écartent de la droite de ± 0,03 g (écart-type
des résidus). Les extractions sont toutes rapportées à 7,5 g.

**Lecture.**

- *Au-delà de 16 g, la tasse se dilue surtout, estimé sur six
  infusions.* De 16,4 à 20,6 g, les solides ne passent que de ≈ 1,51 à
  ≈ 1,57 g, alors que le poids croît de 25 %. Les grammes au-delà de 16 g
  sont environ six fois moins concentrés que la tasse. À solides
  constants (1,55 g), le TDS serait de 9,4 % à 16,4 g, 8,9 % à 17,3 g et
  7,7 % à 20,1 g ; les mesures (9,22, 8,63 à 8,95 et 7,62 à 7,95 %) en
  sont proches.
- *Le gramme de 16 à 17 g ne se mesure pas au TDS, estimé.* Il apporterait
  ≈ 0,015 g de solides ; l'écart d'une galette à l'autre est de ± 0,03 g.
  La tasse de 15 h 46 le 15/12, à 17,4 g, a même moins de solides que
  celle d'aujourd'hui, à 16,4 g. Sur ces mesures, la différence entre 16
  et 17 g est d'abord une différence de concentration (≈ 9,3 contre
  ≈ 8,8 %).
- *Une amertume plus marquée à 16 g, rapprochée de la concentration
  (hypothèse non testée).* Rien ne dit si l'amertume vient de la
  concentration plus forte ou de ce que contient le dernier gramme : le TDS
  ne mesure pas la composition.
- *Les points à 20 g sont plus anciens, à noter.* Ils datent du 7 au
  11/12, ceux à 16–17 g du 15 et du 16/12. Le vieillissement du sachet et
  le puck screen (absent le 7 et le 10/12) se confondent avec le poids :
  rien dans ces six mesures ne les sépare.
- *Galette dans la plage, mesuré.* 5,04 bar·s/g, entre les deux du 15/12.
  Le remplissage finit à 1,42 bar et la goutte arrive à +2,20 s, au bord
  de la plage : la galette résiste un peu moins au remplissage, sans
  écart au déclin. L'arrêt à 16 g coupe le déclin à 6,31 bar, comme à
  15 h 46 le 15/12.
- *Chauffe, mesuré.* +2,13 °C avec un guide ouvert sous la consigne et
  1 292 s sur le groupe, dans la plage attendue.

**Décision (David).** Poursuivre le salami TDS avec **un arrêt à 15 g**.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 15 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; Philos 27, 7,5 g de ViCafé, puck screen, porte-filtre
sans fond ; TDS sur un échantillon. Les plages partent des trois
infusions du 15 et du 16/12 ; celles du TDS partent de la droite des six
solides.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 15 g ; trois phases |
| Remplissage | fin à l'échéance de 10 s, 36 à 41 ml ; 1,4 à 2,7 bar en fin |
| Goutte | 39 à 47 ml d'amont, de +0,0 à +2,3 s dans la montée |
| Montée | 8 bar entre +2,5 et +4,3 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 5 et 9,5 s |
| Déclin | arrêt environ 1 s plus tôt qu'aujourd'hui dans la transition, vers 6,5 à 7,5 bar ; fenêtre de résistance de 2 s au plus, ou absente : à noter, sans plage |
| Arrêt | 14,5 à 14,8 g ; gouttes sous 1,2 g ; final de 15,0 à 15,9 g ; ratio de 2,00 à 2,12 |
| Durée | du remplissage à l'arrêt : 18,5 à 29 s |
| Chauffe | guide sous la consigne : ≈ +1,5 à +2,5 °C ; guide à la consigne et ≥ 800 s sur le groupe : +2,3 à +3,8 °C |
| Mesures | sur la droite (≈ 1,50 g de solides à 15,4 g) : **TDS ≈ 9,7 %**, de 9,4 à 10,0 % avec l'écart entre galettes ; à solides constants (1,55 g), ≈ 10,1 %. Extraction de 19,5 à 20,5 % |
| Tasse | au regard de 16 g (« un peu plus amer ») et de 17 g |

### 16 décembre, 9 h 37 — `261216-093958`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 11 g** réglé à l'écran au lieu des 15 g prévus,
anticipation de 0,5 g, précharge de 8 s ; en-tête identique au fichier
sauf l'arrêt. Écran et sensors 1.2.2. MPB015, ViCafé, Philos 27, 7,5 g,
puck screen, porte-filtre sans fond. Avec le guide, **26 min après
l'infusion de 9 h 11**. Boîtier de l'écran à 35,1 °C et 34,6 %. **TDS
11,84 %** (indice 1,35409, prisme 23,6 °C, échantillon 23,7 °C),
**extraction 18,0 %** (11,84 % × 11,4 g / 7,5 g).

**Observé par David.** 11 g plutôt que 15 g, pour chercher le coude de la
courbe des solides (un « local top ») : une partie utile où chaque gramme
extrait beaucoup, puis un régime de dilution. Goût « passablement
acide ».

**Définitions.** Celles du 16/12 à 9 h 11. L'arrêt tombe 1,89 s après le
début du déclin, à 8,06 bar : le script ne trouve **pas de plateau
mesurable**, ni résistance ni fenêtres de 2 s. La galette se lit sur les
arrivées en tasse.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,01 s | — | 0,32 → 0,38 bar |
| Remplissage (Soft Soak) | 8,01 s | 10,05 s | 39,4 ml (3,92 ml/s) | 0,38 → **1,07 bar** |
| Montée (Cocoa Peak) | 18,06 s | **7,02 s** | 17,3 ml (2,46 ml/s) | 1,07 → 8,79 bar |
| Infusion (Lever Decline) | 25,08 s | **1,89 s** | 2,4 ml (1,28 ml/s) | 8,79 → **8,06 bar** |

- **Remplissage** fini à l'échéance de 10 s, à **1,07 bar**, la plus basse
  des Dark Chocolate récentes (1,42 bar à 9 h 11). Repères depuis son
  début : 1 bar à **9,99 s et 39,0 ml** (8,48 s, 30,9 ml à 9 h 11), 2 bar
  à **11,07 s et 43,8 ml**, dans la montée.
- **Goutte** (0,3 g) à 19,59 s, **+1,53 s** dans la montée, à **46,2 ml**
  d'amont et 3,25 bar (+2,20 s, 45,0 ml à 9 h 11).
- **8 bar à 21,66 s, +3,60 s**, 3,7 g en tasse (+4,20 s, 2,9 g). Pression
  maximale **8,83 bar** à 24,82 s. Montée finie à 8 g en **7,02 s**
  (8,09 s).
- Temps à ≥ 8 bar : 5,31 s. Depuis 8 bar : **5,31 s, 1,29 g/s** en tasse,
  1,29 ml/s d'amont.
- **10,5 g à l'arrêt** (26,97 s, 11 − 0,5 g), **11,4 g en poids final**,
  0,9 g de gouttes. **Ratio 1,52.** Du début du remplissage à l'arrêt :
  **18,96 s**.
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **16/12 9 h 37, 11 g** | **1,9 s** | **4,6 s** | **8,6 s** |
  | 16/12 9 h 11, 16 g | 2,7 s | 5,8 s | 9,3 s |
  | 15/12 15 h 46, 17 g | 1,1 s | 3,6 s | 6,3 s |
  | 15/12 9 h 11, 17 g | 1,9 s | 5,4 s | 9,3 s |
  | 11/12 14 h 42, 20 g | 2,1 s | 5,2 s | 8,6 s |

**Thermique.** NTC à 89,99 °C au départ, 90,10 °C à la fin de la
précharge, **90,05 °C à la fin du remplissage** (+0,34 °C au script ;
92,13 °C à 9 h 11), +0,39 °C pendant la montée, 90,45 °C au début de
l'infusion. Pompe en marche, de 89,95 à 91,14 °C ; 91,09 °C à l'arrêt.
**Tasse : 90,25 °C, +0,25 °C sur la consigne** (+2,13 °C à 9 h 11).
Énergie SSR : précharge 8,34 kJ, remplissage 11,00 kJ, montée 0,32 kJ,
infusion 0 ; **19,3 kJ avant la montée** (19,0 kJ à 9 h 11). Commande :
694 %·s à la précharge, 904 au remplissage, 9 à la montée, 0 à
l'infusion.

**Routine** : guide ouvert à **75,70 °C** (après l'infusion de 9 h 11) ;
rinçage de 5,0 s, 29,3 ml, 27,0 g, 0,27 bar, NTC de 88,2 à 88,3 °C.
Retour à la consigne en 76,9 s (minimum de 83,3 °C). Porte-filtre en place
**50,7 s** après la consigne (1 291,8 s à 9 h 11) ; préparation de
217,2 s. Tasse de 115,6 g.

**Attendus vérifiés.** Les attendus de l'entrée précédente visaient 15 g.
Ceux de l'arrêt et du TDS sont donc sans objet ; le TDS se compare aux deux
modèles tirés des six infusions précédentes.

| Point | Attendu (15 g) | Mesuré (11 g) |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt ; trois phases | 1.2.2 / 1.2.2 ; arrêt à 11 g ; trois phases : atteint |
| Remplissage | fin à 10 s, 36 à 41 ml ; 1,4 à 2,7 bar | 10,05 s ; 39,4 ml ; **1,07 bar : sous la plage** |
| Goutte | 39 à 47 ml, de +0,0 à +2,3 s | 46,2 ml ; +1,53 s : atteint |
| Montée | 8 bar entre +2,5 et +4,3 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 5 et 9,5 s | +3,60 s ; 8,83 bar ; 7,02 s : atteint |
| Déclin | fenêtre de 2 s au plus, ou absente | absente (1,89 s de déclin) |
| Arrêt, durée | sans objet à 11 g | 10,5 g ; 0,9 g de gouttes ; 11,4 g ; 18,96 s |
| Chauffe | guide sous la consigne : ≈ +1,5 à +2,5 °C | **+0,25 °C : non atteint** ; 51 s sur le groupe |
| TDS à 11,4 g | droite : 12,6 % ; log : 12,4 % (tirés des six points) | **11,84 %, sous les deux** |
| Tasse | — | « passablement acide » |

**Courbe des solides sur sept infusions.** Solides de la tasse : **1,35 g**
à 11,4 g ; 1,51 g à 16,4 g ; 1,50 à 1,55 g à 17,3–17,4 g ; 1,54 à 1,60 g à
20,1–20,6 g.

- Le gramme ajouté entre 11,4 et 16,4 g est à **≈ 3,2 % de TDS** en
  moyenne (0,16 g de solides en 5 g) ; entre 16,4 et ≈ 20 g, à ≈ 1,5 %.
- Courbe de saturation, solides = 1,65 g × (1 − e^(−poids / 6,6 g)) :
  écart-type des résidus de 0,025 g, comme l'écart entre galettes. Le log
  (0,45 + 0,374 × ln(poids)) fait presque aussi bien (0,027 g) ; la droite
  un peu moins (0,031 g). Tirés de la saturation :

  | Poids | Solides | TDS de la tasse | TDS du gramme ajouté | Extraction |
  | ---: | ---: | ---: | ---: | ---: |
  | 8 g | 1,16 g | 14,4 % | 7,4 % | 15,4 % |
  | 11,4 g | 1,35 g | 11,9 % | 4,4 % | 18,0 % |
  | 15 g | 1,48 g | 9,8 % | 2,6 % | 19,7 % |
  | 17 g | 1,52 g | 9,0 % | 1,9 % | 20,3 % |
  | 20 g | 1,57 g | 7,8 % | 1,2 % | 20,9 % |

**Lecture.**

- *La courbe des solides s'infléchit, estimé sur sept infusions.* Le
  gramme ajouté passe de ≈ 3,2 % de TDS entre 11 et 16 g à ≈ 1,5 % au-delà.
  La courbe ne montre pas de coude franc : la concentration du gramme
  ajouté baisse continûment. Le seul point sous 16 g fixe toute la
  courbure ; le poids caractéristique de 6,6 g de la saturation n'est
  qu'une estimation.
- *Ce point est aussi plus froid, mesuré ; son effet sur les solides est
  estimé.* La tasse est à +0,25 °C au lieu de +2,1 à +2,7 °C, avec 51 s
  sur le groupe au lieu de 1 290 à 1 450 s, et une énergie de chauffe
  égale. Deux réglages changent donc à la fois : le poids et la
  température en tasse. Rien dans cette infusion ne sépare leurs effets
  sur les solides. Une tasse ≈ 2 °C plus froide extrait un peu moins :
  une part des 0,06 à 0,09 g manquants par rapport aux modèles à six
  points peut en venir (hypothèse non testée).
- *Acidité, rapprochée de l'extraction de 18,0 % (hypothèse non
  testée).* C'est la plus basse des Dark Chocolate mesurées (20,0 à
  21,3 % avant), à 1,52 de ratio. La tasse plus froide va dans le même
  sens.
- *Galette dans la plage, mesuré sur les arrivées.* 10 g arrivent en
  8,6 s, comme le 11/12 à 14 h 42 ; goutte et montée dans la plage. Le
  remplissage finit à 1,07 bar, sous la plage : avec un groupe moins
  chaud, la NTC ne monte pas pendant le remplissage. Le lien avec la
  pression basse n'est pas établi.

**Décision (David).** Revenir à **17 g** pour garder une référence de goût
avant le changement de grains (nouveau café). Pour David, le meilleur
point est entre 16 et 18 g.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 17 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; Philos 27, 7,5 g de ViCafé, puck screen, porte-filtre
sans fond ; TDS si David garde un échantillon. Les plages partent des
quatre infusions du 15 et du 16/12 ; le TDS, de la courbe de saturation à
sept points.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 17 g ; trois phases |
| Remplissage | fin à l'échéance de 10 s, 36 à 41 ml ; 1,0 à 2,7 bar en fin |
| Goutte | 39 à 47 ml d'amont, de +0,0 à +2,3 s dans la montée |
| Montée | 8 bar entre +2,5 et +4,3 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 5 et 9,5 s |
| Déclin | arrêt dans la transition, vers 5,5 à 6,8 bar ; 3,9 à 5,5 bar·s/g (15 et 16/12), fenêtres notées |
| Arrêt | 16,5 à 16,7 g ; gouttes sous 1,2 g ; final de 16,9 à 17,6 g ; ratio de 2,25 à 2,35 |
| Durée | du remplissage à l'arrêt : 19,5 à 30 s |
| Chauffe | porte-filtre ≥ 800 s sur le groupe : +2,1 à +3,8 °C ; ≈ 1 min sur le groupe : ≈ +0,3 °C, comme à 9 h 37 |
| Mesures | **TDS ≈ 9,0 %**, de 8,6 à 9,4 % (8,95 et 8,63 % le 15/12) ; extraction de 20,0 à 20,7 % |
| Tasse | référence de goût du ViCafé avant le nouveau café, au regard de 16 g (« un peu plus amer ») et du 15/12 à 9 h 11 (« très content ») |

### 16 décembre, 14 h 18 — `261216-142000`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 17 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; en-tête identique au fichier sauf l'arrêt (17 g au lieu
de 20 g). Écran et sensors 1.2.2. MPB015, ViCafé, Philos 27, 7,5 g, puck
screen, porte-filtre sans fond. Avec le guide, ouvert à la consigne.
Boîtier de l'écran à 36,9 °C et 31,2 %. **TDS 9,27 %** (indice 1,34948,
prisme 24,5 °C, échantillon 24,3 °C), **extraction 21,3 %** (9,27 % ×
17,3 g / 7,5 g).

**Observé par David.** Retour à 17 g comme référence de goût. Il trouve
cette tasse « un peu plus forte (corsée) », mais « dans l'ensemble dans la
bonne zone » ; 18 g serait peut-être mieux. Il change de café à
l'infusion suivante.

**Définitions.** Celles du 16/12 à 9 h 11. L'arrêt tombe 0,35 s après la
fin de la transition de 6 s, à 5,69 bar au dernier échantillon de la
phase : la fenêtre de résistance couvre presque tout le déclin, comme le
15/12 à 9 h 11.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,08 s | — | 0,56 → 0,67 bar |
| Remplissage (Soft Soak) | 8,08 s | 10,09 s | 39,4 ml (3,90 ml/s) | 0,67 → **2,17 bar** |
| Montée (Cocoa Peak) | 18,17 s | **7,26 s** | 15,3 ml (2,10 ml/s) | 2,17 → 8,81 bar |
| Infusion (Lever Decline) | 25,43 s | **6,35 s** | 7,2 ml (1,14 ml/s) | 8,81 → **5,62 bar** |

- **Remplissage** fini à l'échéance de 10 s, à **2,17 bar** (2,06 bar au
  dernier échantillon de la phase), la plus haute des Dark Chocolate
  récentes (1,07 à 1,92 bar du 11/12 à 14 h 42 au 16/12 à 9 h 37).
  Repères depuis son début : 1 bar à **7,71 s et 30,1 ml** (8,38 s,
  32,9 ml le 15/12 à 9 h 11), 2 bar à **9,84 s et 38,6 ml**, encore dans
  le remplissage.
- **Goutte** (0,3 g) à 19,19 s, **+1,02 s** dans la montée, à **43,4 ml**
  d'amont et 4,06 bar (+1,41 s, 42,6 ml le 15/12 à 9 h 11).
- **8 bar à 20,90 s, +2,73 s**, 2,4 g en tasse (+3,85 s, 3,2 g). Pression
  maximale **8,81 bar** à 25,43 s. Montée finie à 8 g en **7,26 s**
  (7,76 s).
- **Infusion** : arrêt 0,35 s après la fin de la transition. Régulation au
  script : pression pendant 4,9 s, débit en tasse pendant 0,1 s. Pompe à
  33–39 % sur le plateau du script.
- **Galette sur le déclin** (script, 27,57 à 31,64 s, 6,80 ± 0,70 bar,
  1,32 g/s, 1,09 ml/s) : **5,16 bar·s/g** (5,50 le 15/12 à 9 h 11, 5,04
  le 16/12 à 9 h 11). Fenêtres de 2 s de **5,54** (maximum, à 28,74 s) à
  **4,80 bar·s/g** en fin, perte de 13 % (19 % le 15/12 à 9 h 11).
- Temps à ≥ 8 bar : 6,68 s (5,91 s). Depuis 8 bar : **10,88 s,
  1,30 g/s** en tasse, 1,18 ml/s d'amont (10,77 s, 1,24 g/s).
- **16,5 g à l'arrêt** (31,78 s, `weight >= 17 (anticipation)`), **17,3 g
  en poids final**, 0,7 g de gouttes. **Ratio 2,30.** Du début du
  remplissage à l'arrêt : **23,70 s** (24,60 s le 15/12 à 9 h 11).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **16/12 14 h 18, 17 g** | **1,5 s** | **5,0 s** | **8,7 s** |
  | 16/12 9 h 37, 11 g | 1,9 s | 4,6 s | 8,6 s |
  | 16/12 9 h 11, 16 g | 2,7 s | 5,8 s | 9,3 s |
  | 15/12 15 h 46, 17 g, ≈ 7,45 g | 1,1 s | 3,6 s | 6,3 s |
  | 15/12 9 h 11, 17 g | 1,9 s | 5,4 s | 9,3 s |

**Thermique.** NTC à 89,98 °C au départ, 90,01 °C à la fin de la
précharge, **92,25 °C à la fin du remplissage** (+2,68 °C au script),
+0,44 °C pendant la montée, 92,69 °C au début de l'infusion. Pompe en
marche, de 90,01 à 93,36 °C ; 93,26 °C à l'arrêt. **Tasse : 92,72 °C,
+2,72 °C sur la consigne** (+2,45 °C le 15/12 à 9 h 11, +2,73 °C à
15 h 46). Énergie SSR : précharge 8,68 kJ, remplissage 11,19 kJ, montée
0,26 kJ, infusion 0 ; **19,9 kJ avant la montée** (19,0 à 19,6 kJ).
Commande : 710 %·s à la précharge, 908 au remplissage, 10 à la montée, 0
à l'infusion.

**Routine** : guide ouvert à **89,95 °C, à la consigne** ; rinçage de
5,1 s, 30,5 ml, 29,5 g, NTC de 90,0 à 88,3 °C. Retour à la consigne en
45,2 s (minimum de 83,4 °C). Porte-filtre en place **1 125,4 s** après la
consigne ; préparation de 234,6 s. Tasse de 114,8 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 17 g ; trois phases | 1.2.2 / 1.2.2 ; seul l'arrêt diffère ; trois phases : atteint |
| Remplissage | fin à 10 s, 36 à 41 ml ; 1,0 à 2,7 bar | 10,09 s ; 39,4 ml ; 2,17 bar : atteint |
| Goutte | 39 à 47 ml, de +0,0 à +2,3 s | 43,4 ml ; +1,02 s : atteint |
| Montée | 8 bar entre +2,5 et +4,3 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 5 et 9,5 s | +2,73 s ; 8,81 bar ; 7,26 s : atteint |
| Déclin | arrêt vers 5,5 à 6,8 bar ; 3,9 à 5,5 bar·s/g | 5,69 bar ; 5,16 bar·s/g, fenêtres 5,54 → 4,80 (−13 %) : atteint |
| Arrêt | 16,5 à 16,7 g ; gouttes sous 1,2 g ; final de 16,9 à 17,6 g ; ratio de 2,25 à 2,35 | 16,5 g ; 0,7 g ; 17,3 g ; 2,30 : atteint |
| Durée | du remplissage à l'arrêt : 19,5 à 30 s | 23,70 s : atteint |
| Chauffe | ≥ 800 s sur le groupe : +2,1 à +3,8 °C | 1 125 s ; +2,72 °C : atteint |
| Mesures | TDS ≈ 9,0 %, de 8,6 à 9,4 % ; extraction de 20,0 à 20,7 % | 9,27 % : atteint ; **21,3 % : au-dessus** |
| Tasse | référence de goût avant le nouveau café | « un peu plus forte (corsée) », dans la bonne zone ; 18 g peut-être mieux |

**Courbe des solides sur huit infusions.** Solides de la tasse : **1,60 g**
à 17,3 g. Les trois tasses de 17,3–17,4 g ont 1,50, 1,55 et 1,60 g de
solides : à poids égal, ± 0,05 g d'une galette à l'autre (écart-type),
deux fois l'écart-type des résidus estimé sur sept points (0,025 g).
Saturation refaite sur les huit points, solides = 1,655 g × (1 − e^(−poids
/ 6,6 g)) : écart-type des résidus de 0,038 g ; ce point est le plus
éloigné (+0,07 g). Tirés de la saturation :

| Poids | Solides | TDS de la tasse | TDS du gramme ajouté | Extraction |
| ---: | ---: | ---: | ---: | ---: |
| 16 g | 1,51 g | 9,4 % | 2,2 % | 20,1 % |
| 17 g | 1,53 g | 9,0 % | 1,9 % | 20,4 % |
| 18 g | 1,55 g | 8,6 % | 1,6 % | 20,6 % |
| 20 g | 1,58 g | 7,9 % | 1,2 % | 21,0 % |

**Lecture.**

- *Une tasse plus concentrée à 17 g, mesuré.* 9,27 % contre 8,95 % le
  15/12 à 9 h 11, au même poids final de 17,3 g : 0,06 g de solides en
  plus (+ 4 %). C'est le TDS de la tasse de 16 g du 16/12 à 9 h 11
  (9,22 %, « un peu plus amer »). Le « plus corsé » de David va dans le
  sens de la mesure.
- *L'écart vient de la galette, pas du poids, estimé.* À 17,3–17,4 g, les
  solides vont de 1,50 à 1,60 g, soit ± 0,05 g à poids égal ; la
  saturation ne donne que 0,02 g de 17 à 18 g, et 0,07 g de 17 à 20 g. La chauffe ne l'explique pas :
  +2,72 °C, comme le 15/12 à 15 h 46 (+2,73 °C, 1,50 g). La galette non
  plus, sur ses chiffres : 5,16 bar·s/g, entre 5,04 et 5,50. Fin du
  sachet, mouture ou distribution : rien dans la capture ne les sépare
  (hypothèse non testée).
- *18 g, estimé sur la courbe.* Le gramme de 17 à 18 g serait à ≈ 1,6 %
  de TDS : la tasse passerait de ≈ 9,0 à ≈ 8,6 % (− 0,4 point) et
  l'extraction de 20,4 à 20,6 %. Cette baisse est plus petite que l'écart
  entre galettes à 17 g (8,63 à 9,27 %) : à 18 g, une tasse comme
  celle-ci tomberait vers 8,9 %, celle du 15/12 à 9 h 11 vers 8,6 %.
- *Remplissage et montée les plus rapides des quatre dernières, mesuré.*
  2,17 bar en fin de remplissage, 2 bar atteints dès 38,6 ml, goutte à
  +1,02 s et 8 bar à +2,73 s : la galette se met en pression plus tôt.
  Le déclin, lui, est dans la plage. Le lien avec les solides en plus
  n'est pas établi.
- *Chauffe, mesuré.* +2,72 °C avec 1 125 s sur le groupe et un guide ouvert
  à la consigne, dans la plage.

**Décision (David).** **Arrêt à 18 g**, et **nouveau café** : ViCafé
Finca Los Nogales, 100 % Colombie (Huila, Oscar Hernandez, 1 750 m),
Caturra, Colombia, Typica et Bourbon, lavé, torréfaction moyenne ; corps
moyen, acidité élevée annoncés. **Torréfié le 20/11/2026**
(DDM du 20/08/2027 − 9 mois), soit 26 jours au 16/12. David prévoit une ou deux infusions de réglage hors
journal (mouture, dose) ; la prochaine entrée sera la première infusion
après réglage. À noter pour la dose : 0,1 g de mouture en plus (+ 1,3 %)
ne donnerait, en proportion, que ≈ 0,02 g de solides ; les 0,10 g d'écart
à 17,3 g entre galettes ne viennent donc pas de la seule dose pesée
(estimé).

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 18 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; **Finca Los Nogales**, **7,5 g**, cran du Philos choisi
par David pour **≈ 1,4 g/s en tasse** (le rapporter),
puck screen, porte-filtre sans fond ; TDS si David garde un échantillon.
Nouveau café : les plages hydrauliques et le TDS du ViCafé ne valent plus
que comme repères ; celles qui ne dépendent que du profil restent.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 18 g ; trois phases |
| Remplissage | fin à l'échéance de 10 s, ≈ 40 ml ; pression de fin à noter (1,1 à 2,2 bar avec le ViCafé) |
| Goutte, montée | à noter ; repères ViCafé : goutte de +1,0 à +2,2 s, 8 bar de +2,7 à +4,2 s ; maximum de 8,7 à 8,95 bar (profil) |
| Débit | depuis 8 bar, ≈ 1,4 g/s en tasse, visé par le cran (1,30 g/s le 16/12 à 14 h 18, 1,24 g/s le 15/12 à 9 h 11, 1,42 g/s le 16/12 à 9 h 11) |
| Déclin | arrêt après la fin de la transition, vers 5,5 bar ; résistance à noter (3,9 à 5,5 bar·s/g avec le ViCafé) |
| Arrêt | 17,5 à 17,7 g ; gouttes sous 1,2 g ; final de 17,9 à 18,6 g ; ratio de 2,39 à 2,48 à 7,5 g |
| Chauffe | porte-filtre ≥ 800 s sur le groupe : +2,1 à +3,8 °C ; ≈ 1 min sur le groupe : ≈ +0,3 °C |
| Mesures | premier point de la courbe du nouveau café ; repère ViCafé à 18 g : TDS ≈ 8,6 % (8,3 à 9,0 % avec l'écart entre galettes), extraction ≈ 20,6 % |
| Tasse | au regard de la référence ViCafé à 17 g (16/12 à 14 h 18, « un peu plus corsée ») ; acidité attendue plus marquée (description du torréfacteur) |

### 17 décembre, 14 h 00 — `261217-140209`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 17 g** réglé à l'écran (18 g prévus), anticipation
de 0,5 g, précharge de 8 s ; en-tête identique au fichier sauf l'arrêt
(17 g au lieu de 20 g). Écran et sensors 1.2.2. MPB015, **Finca Los
Nogales, première infusion au journal**, **Philos au chiffre 23**, 7,5 g,
puck screen, porte-filtre sans fond. Avec le guide. Boîtier de l'écran à
35,8 °C et 37,0 %. **TDS 8,95 %** (indice 1,34890, prisme 24,7 °C,
échantillon 25,6 °C), **extraction 20,5 %** (8,95 % × 17,1 g / 7,5 g ;
20,5 % aussi avec les 17,2 g du script).

**Observé par David.** Infusions de réglage hors journal : au chiffre 27
(celui du ViCafé), **plus de 5,5 g/s** en tasse ; il est passé au
**chiffre 23**. En tasse : « très acide, mais intéressant ». Prochain essai
à 20 g.

**Définitions.** Celles du 16/12 à 14 h 18 ; seuil de 8 bar par
`--target-pressure-bar 9` (sans l'option, le script lit 4,5 bar dans le
profil v4). L'arrêt tombe 0,42 s après la fin de la transition de 6 s, à
5,63 bar au dernier échantillon de la phase.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,04 s | — | 0,45 → 0,53 bar |
| Remplissage (Soft Soak) | 8,04 s | 10,04 s | 39,8 ml (3,96 ml/s) | 0,53 → **1,29 bar** |
| Montée (Cocoa Peak) | 18,08 s | **8,00 s** | 16,9 ml (2,11 ml/s) | 1,29 → 8,74 bar |
| Infusion (Lever Decline) | 26,08 s | 6,42 s | 7,2 ml (1,13 ml/s) | 8,74 → 5,59 bar |

- **Remplissage** fini à l'échéance de 10 s, à **1,29 bar** (1,22 bar au
  dernier échantillon de la phase ; 2,17 bar le 16/12 à 14 h 18, 1,07 à
  2,17 bar avec le ViCafé). Repères depuis son début : 1 bar à **9,54 s et
  37,8 ml** (7,71 s, 30,1 ml), 2 bar à **10,83 s et 43,0 ml**, dans la
  montée (9,84 s, 38,6 ml, encore dans le remplissage).
- **Goutte** (0,3 g) à 19,99 s, **+1,91 s** dans la montée, à **47,8 ml**
  d'amont et 5,77 bar (+1,02 s, 43,4 ml, 4,06 bar).
- **8 bar à 21,12 s, +3,04 s**, 1,9 g en tasse (+2,73 s, 2,4 g). Pression
  maximale **8,75 bar** à 26,25 s. Montée finie à 8 g en **8,00 s**
  (7,26 s).
- **Infusion** : arrêt 0,42 s après la fin de la transition. Régulation au
  script : pression pendant 5,2 s, débit en tasse pendant 0,4 s. Pompe à
  33–39 % sur le plateau du script.
- **Galette sur le déclin** (script, 28,16 à 32,44 s, 6,77 ± 0,74 bar,
  1,31 g/s, 1,13 ml/s) : **5,17 bar·s/g** (5,16 le 16/12 à 14 h 18).
  Fenêtres de 2 s de **5,64** (maximum, à 29,18 s) à **4,77 bar·s/g** en
  fin, perte de 15 % (13 %).
- Temps à ≥ 8 bar : 6,93 s (6,68 s). Depuis 8 bar : **11,38 s,
  1,29 g/s** en tasse, 1,17 ml/s d'amont (10,88 s, 1,30 g/s, 1,18 ml/s).
- **16,6 g à l'arrêt** (32,50 s, `weight >= 17 (anticipation)`), **17,2 g
  en poids final**, 0,6 g de gouttes. **Ratio 2,29.** Du début du
  remplissage à l'arrêt : **24,46 s** (23,70 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **17/12 14 h 00, Finca Los Nogales, 17 g** | **2,3 s** | **5,8 s** | **9,5 s** |
  | 16/12 14 h 18, ViCafé, 17 g | 1,5 s | 5,0 s | 8,7 s |
  | 16/12 9 h 11, ViCafé, 16 g | 2,7 s | 5,8 s | 9,3 s |
  | 15/12 9 h 11, ViCafé, 17 g | 1,9 s | 5,4 s | 9,3 s |

**Thermique.** NTC à 90,08 °C au départ, 90,15 °C à la fin de la
précharge, **89,93 °C à la fin du remplissage** (+0,28 °C au script ;
92,25 °C le 16/12 à 14 h 18), +0,50 °C pendant la montée, 90,43 °C au début
de l'infusion. Pompe en marche, de 89,54 à 91,88 °C ; 91,58 °C à l'arrêt.
**Tasse : 90,67 °C, +0,67 °C sur la consigne** (+2,72 °C le 16/12 à
14 h 18). Énergie SSR : précharge 8,45 kJ, remplissage 10,75 kJ, montée
0,17 kJ, infusion 0 ; **19,2 kJ avant la montée** (19,9 kJ). Commande :
706 %·s à la précharge, 904 au remplissage, 0 à la montée et à
l'infusion.

**Routine** : guide ouvert à **89,76 °C** ; rinçage de 5,0 s, 29,7 ml,
34,2 g, 7,59 bar, NTC de 89,4 à 89,1 °C. Retour à la consigne en 0,0 s
(minimum de 83,7 °C au rapport). Porte-filtre en place **167,9 s** après
la consigne (1 125,4 s le 16/12 à 14 h 18) ; préparation de 163,7 s.
Tasse de 117,7 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 18 g ; trois phases | 1.2.2 / 1.2.2 ; seul l'arrêt diffère, **à 17 g** (choix de David) ; trois phases |
| Remplissage | fin à 10 s, ≈ 40 ml ; pression de fin à noter | 10,04 s ; 39,8 ml : atteint ; 1,29 bar |
| Goutte, montée | repères ViCafé : goutte de +1,0 à +2,2 s, 8 bar de +2,7 à +4,2 s ; maximum de 8,7 à 8,95 bar | +1,91 s ; +3,04 s ; 8,75 bar : dans les repères |
| Débit | ≈ 1,4 g/s en tasse depuis 8 bar | **1,29 g/s : en dessous**, au niveau du ViCafé du 16/12 à 14 h 18 (1,30) |
| Déclin | arrêt après la fin de la transition, vers 5,5 bar ; résistance à noter | 0,42 s après, 5,63 bar : atteint ; 5,17 bar·s/g, perte de 15 % |
| Arrêt | 17,5 à 17,7 g, final de 17,9 à 18,6 g (pour 18 g) | sans objet à 17 g ; contre les plages ViCafé à 17 g (16,5 à 16,7 g, 16,9 à 17,6 g, 2,25 à 2,35) : 16,6 g ; 0,6 g ; 17,2 g ; 2,29, dedans |
| Chauffe | ≥ 800 s : +2,1 à +3,8 °C ; ≈ 1 min : ≈ +0,3 °C | 168 s : **+0,67 °C**, entre les deux repères |
| Mesures | premier point du nouveau café | 8,95 % ; 20,5 % ; 1,54 g de solides |
| Tasse | acidité plus marquée attendue | « très acide, mais intéressant » |

**Lecture.**

- *Même galette qu'avec le ViCafé, quatre chiffres plus fin, mesuré.*
  5,17 bar·s/g et 1,29 g/s depuis 8 bar, contre 5,16 et 1,30 le 16/12 à
  14 h 18 ; la perte sur le déclin (15 %) est dans celles du ViCafé (13 à
  19 %). Le chiffre 23 donne au Finca Los Nogales la résistance que le 27
  donnait au ViCafé ; le 27 laissait passer plus de 5,5 g/s (rapporté par
  David, hors capture).
- *Mise en pression plus lente, mesuré.* 1,29 bar en fin de remplissage,
  2 bar à 43,0 ml, goutte à 47,8 ml (au-dessus des 39 à 47 ml du ViCafé),
  montée de 8,00 s. Le café prend l'eau plus lentement au début, puis
  résiste autant sur le déclin. Cause (mouture plus fine qui mouille
  moins vite, autre densité de grain) : non testée.
- *Concentration au niveau du ViCafé, mesuré.* 1,54 g de solides à
  17,2 g, 8,95 % ; la courbe du ViCafé donnait 1,53 g et ≈ 9,0 % à 17 g.
  L'acidité forte n'est donc pas une sous-extraction au sens du TDS : à
  extraction égale, c'est le café (acidité élevée annoncée par le
  torréfacteur). Qu'un ratio plus long l'adoucisse est une hypothèse non
  testée ; l'infusion à 20 g la teste.
- *Chauffe plus basse, liée au porte-filtre, estimé.* 19,2 kJ avant la
  montée, comme d'habitude, mais la NTC ne monte pas pendant le
  remplissage (89,93 °C contre 92,25 °C) : avec 168 s sur le groupe au lieu
  de 1 125 s, le groupe et le porte-filtre prennent la précharge. Tasse à
  +0,67 °C, entre les repères de ≈ 1 min et de ≥ 800 s. Le changement de
  café et le temps sur le groupe changent ensemble : le remplissage a pompé le
  même volume (39,8 ml contre 39,4 ml) et la même énergie : le temps sur
  le groupe reste la cause la plus probable de la chauffe (estimé) ; sur le goût, rien ne sépare l'acidité du café de 2 °C de moins
  en tasse.

**Décision (David).** **Arrêt à 20 g**, **Philos 23** gardé (24 écarté :
un chiffre vaut ≈ 30 % de résistance avec le ViCafé, et changer cran et
poids ensemble ne séparerait plus leurs effets). But : diluer la tasse et
voir si les grammes ajoutés apportent de l'amertume ou baissent
seulement l'acidité.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 20 g** (celui du fichier), anticipation de
0,5 g, précharge de 8 s ; Finca Los Nogales, **7,5 g**, **Philos 23**,
puck screen, porte-filtre sans fond ; TDS si David garde un échantillon.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier ; trois phases |
| Remplissage | fin à l'échéance de 10 s, ≈ 40 ml ; 1,0 à 2,2 bar |
| Goutte, montée | goutte de +1,0 à +2,5 s, 44 à 50 ml ; 8 bar de +2,7 à +3,8 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 7 et 9 s |
| Déclin | transition finie vers 32 s, puis maintien à 5,5 bar ≈ 2,5 s de plus ; arrêt vers 5,5 bar ; 4,6 à 5,6 bar·s/g |
| Débit | depuis 8 bar, 1,20 à 1,30 g/s sur 13 à 15 s (le maintien à 5,5 bar fait baisser la moyenne) |
| Arrêt | 19,5 à 19,7 g ; gouttes sous 1,2 g ; final de 19,9 à 20,6 g ; ratio de 2,65 à 2,75 |
| Durée | du remplissage à l'arrêt : 26 à 29 s |
| Chauffe | dépend du temps sur le groupe : ≈ 3 min, +0,4 à +1,0 °C ; ≥ 800 s, +2,1 à +3,8 °C |
| Mesures | en appliquant la pente de la courbe ViCafé (+ 0,05 g de 17 à 20 g) : ≈ 1,59 g de solides, **TDS ≈ 7,9 %** (7,6 à 8,2 % avec l'écart entre galettes), **extraction ≈ 21,2 %** (estimé) |
| Tasse | au regard de la tasse de 17 g (« très acide, mais intéressant ») : acidité seulement atténuée (dilution, ≈ − 1 point de TDS) ou amertume apportée par les grammes de fin (TDS du gramme ajouté ≈ 1,2 % sur la courbe ViCafé) |

### 18 décembre, 10 h 30 — `261218-103233`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 20 g** (celui du fichier), anticipation de 0,5 g,
précharge de 8 s ; en-tête identique au fichier. Écran et sensors 1.2.2.
MPB015, Finca Los Nogales, **Philos 23**, 7,5 g, puck screen,
porte-filtre sans fond. Avec le guide. Boîtier de l'écran à 36,6 °C et
31,5 %. **TDS 7,68 %** (indice 1,34663, prisme 25,2 °C, échantillon
25,1 °C) sur 20,2 g pesés par David, **extraction 20,7 %** (7,68 % ×
20,2 g / 7,5 g ; 20,6 % avec les 20,1 g du script), **1,55 g de solides**.

**Observé par David.** « Débit un peu faible », goût « un peu
fade/amer » : « les 20 g dissolvent des goûts pas forcément souhaités ».

**Définitions.** Celles du 17/12 à 14 h 00 (`--target-pressure-bar 9`,
`--dose-g 7.5`). La transition de 6 s finit à 33,24 s ; l'arrêt tombe
3,66 s plus tard, sur le maintien à 5,5 bar.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,05 s | — | 0,65 → 0,74 bar |
| Remplissage (Soft Soak) | 8,05 s | 10,07 s | 39,0 ml (3,87 ml/s) | 0,74 → **2,49 bar** |
| Montée (Cocoa Peak) | 18,12 s | **9,12 s** | 12,9 ml (1,41 ml/s) | 2,49 → 8,70 bar |
| Infusion (Lever Decline) | 27,24 s | 9,67 s | 10,8 ml (1,12 ml/s) | 8,70 → 5,42 bar |

- **Remplissage** fini à l'échéance de 10 s, à **2,49 bar** (1,29 bar le
  17/12). Depuis son début : 1 bar à 7,06 s et 27,7 ml (9,54 s, 37,8 ml),
  2 bar à 9,57 s et 37,3 ml (10,83 s, 43,0 ml).
- **Goutte** (0,3 g) à 19,71 s, **+1,59 s** dans la montée, à 44,2 ml
  d'amont et 7,02 bar (+1,91 s, 47,8 ml, 5,77 bar).
- **8 bar à 20,48 s, +2,36 s**, 1,1 g en tasse (+3,04 s, 1,9 g). Pression
  maximale **8,70 bar** à 27,24 s. Montée finie à 8 g en **9,12 s**
  (8,00 s).
- **Infusion** : régulation au script, pression pendant 5,7 s, débit en
  tasse pendant 2,9 s. Pompe à 33–39 % sur le plateau du script.
- **Galette sur le déclin** (script, 29,27 à 36,72 s, 6,29 ± 0,87 bar,
  1,17 g/s, 1,08 ml/s) : **5,36 bar·s/g** (5,17 le 17/12). Fenêtres de
  2 s de **6,34** (maximum, à 30,33 s) à **4,72 bar·s/g** en fin, perte de
  **26 %** (15 %).
- Temps à ≥ 8 bar : 8,79 s (6,93 s). Depuis 8 bar : **16,43 s,
  1,13 g/s** en tasse, 1,05 ml/s d'amont (11,38 s, 1,29 g/s, 1,17 ml/s).
- **19,6 g à l'arrêt** (36,90 s, `weight >= 20 (anticipation)`),
  **20,1 g en poids final**, 0,6 g de gouttes. **Ratio 2,69.** Du début
  du remplissage à l'arrêt : **28,85 s** (24,46 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **18/12 10 h 30, Philos 23, 20 g** | **2,4 s** | **6,8 s** | **10,8 s** |
  | 17/12 14 h 00, Philos 23, 17 g | 2,3 s | 5,8 s | 9,5 s |

**Thermique.** NTC à 89,97 °C au départ, 90,01 °C à la fin de la
précharge, **92,40 °C à la fin du remplissage** (+2,39 °C ; 89,93 °C le
17/12), +1,32 °C pendant la montée, 93,72 °C au début de l'infusion.
Pompe en marche, de 90,01 à 93,87 °C ; 92,78 °C à l'arrêt. **Tasse :
93,27 °C, +3,27 °C sur la consigne** (+0,67 °C le 17/12). Énergie SSR :
précharge 7,97 kJ, remplissage 10,73 kJ, montée 0,37 kJ, infusion
0,44 kJ ; **18,7 kJ avant la montée** (19,2 kJ). Commande : 679 %·s à
la précharge, 906 au remplissage, 8 à la montée, 29 à l'infusion.

**Routine** : guide ouvert à **88,69 °C** ; rinçage de 5,0 s, 30,1 ml,
30,0 g, 0,17 bar, NTC à 88,7 °C. Retour à la consigne en 49,8 s
(minimum de 83,9 °C au rapport). Porte-filtre en place **897,8 s** après
la consigne (167,9 s le 17/12) ; préparation de 210,4 s. Tasse de
125,2 g.

**Attendus vérifiés.**

| Point | Attendu | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier ; trois phases | 1.2.2 / 1.2.2 ; identique ; trois phases : atteint |
| Remplissage | fin à 10 s, ≈ 40 ml ; 1,0 à 2,2 bar | 10,07 s ; 39,0 ml ; **2,49 bar : au-dessus** |
| Goutte, montée | goutte de +1,0 à +2,5 s, 44 à 50 ml ; 8 bar de +2,7 à +3,8 s ; maximum de 8,7 à 8,95 bar ; 8 g entre 7 et 9 s | +1,59 s, 44,2 ml : dedans ; **8 bar à +2,36 s : plus tôt** ; 8,70 bar : dedans ; **8 g à 9,12 s : juste au-dessus** |
| Déclin | transition finie vers 32 s, puis ≈ 2,5 s à 5,5 bar ; arrêt vers 5,5 bar ; 4,6 à 5,6 bar·s/g | finie à 33,24 s (montée plus longue), puis 3,66 s ; 5,42 bar ; 5,36 bar·s/g : dedans ; perte de 26 % |
| Débit | 1,20 à 1,30 g/s sur 13 à 15 s depuis 8 bar | **1,13 g/s sur 16,43 s : en dessous et plus long** |
| Arrêt | 19,5 à 19,7 g ; gouttes sous 1,2 g ; final de 19,9 à 20,6 g ; ratio de 2,65 à 2,75 | 19,6 g ; 0,6 g ; 20,1 g ; 2,69 : atteint |
| Durée | 26 à 29 s du remplissage à l'arrêt | 28,85 s : dedans |
| Chauffe | ≥ 800 s : +2,1 à +3,8 °C | 898 s : +3,27 °C, dedans |
| Mesures | ≈ 1,59 g de solides, TDS ≈ 7,9 % (7,6 à 8,2 %), extraction ≈ 21,2 % | 1,55 g ; 7,68 %, dans le bas de la plage ; **20,7 % : en dessous** |
| Tasse | acidité seulement atténuée, ou amertume apportée | « un peu fade/amer » : dilution et amertume |

**Lecture.**

- *Les grammes ajoutés n'apportent presque pas de solides, mesuré.*
  1,55 g à 20,1 g contre 1,54 g à 17,2 g le 17/12 : + 0,01 g sur 2,9 g,
  soit un gramme ajouté à ≈ 0,4 % de TDS (1,2 % attendus sur la courbe
  ViCafé). L'écart entre galettes (± 0,05 g) est plus grand que ce gain :
  une seule paire ne fixe pas la pente, mais le Finca Los Nogales
  n'apporte pas plus que le ViCafé au-delà de 17 g. La tasse se dilue ;
  la fadeur va dans ce sens (mesuré pour le TDS, le goût est de David).
- *Galette un peu plus résistante et qui cède davantage, mesuré.*
  5,36 bar·s/g (5,17), maximum à 6,34, perte de 26 % (15 %) ; 1,13 g/s
  depuis 8 bar, le « débit un peu faible » de David. Le maintien à 5,5 bar
  sur 3,7 s abaisse aussi la moyenne, comme prévu. Écart d'une galette à
  l'autre au même cran : cause non testée.
- *Tasse 2,6 °C plus chaude que le 17/12, estimé lié au porte-filtre.*
  898 s sur le groupe contre 168 s ; même énergie avant la montée
  (18,7 contre 19,2 kJ), NTC +2,39 °C au remplissage contre ≈ 0. Le poids
  (20 g contre 17 g) et la température (+3,3 °C contre +0,7 °C) changent
  ensemble : rien ne sépare leur part dans l'amertume.
- *Remplissage sous pression plus haute, hypothèse.* 2,49 bar en fin de
  remplissage (1,29 bar le 17/12, au même cran) ; les fins les plus hautes
  vont avec les porte-filtres restés longtemps sur le groupe (2,17 bar à
  1 125 s le 16/12). Non testé.

**Décision (David).** **Philos 24** et **arrêt à 18 g**, les deux dans
le sens d'un peu moins d'extraction : moins de volume, mouture plus
grosse. Rien ne sépare leurs effets sur le goût ; la résistance au
plateau, elle, ne dépend que du cran (le poids d'arrêt la change peu).

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 18 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; Finca Los Nogales, 7,5 g, **Philos 24**, puck screen,
porte-filtre sans fond. Infusion tirée avant l'écriture de cette entrée :
pas d'attendus chiffrés à l'avance. L'entrée suivante la compare à la
règle vue avec le ViCafé (un chiffre ≈ 30 % de résistance).

### 18 décembre, 14 h 18 — `261218-141854`

**Contexte.** Dark Chocolate (`profiles/dark-chocolate.json` @
`f0a8d87`), **arrêt à 18 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; en-tête identique au fichier sauf l'arrêt (18 g au
lieu de 20 g). Écran et sensors 1.2.2. MPB015, Finca Los Nogales,
**Philos 24**, 7,5 g, puck screen, porte-filtre sans fond. Avec le
guide. Boîtier de l'écran à 37,4 °C et 30,4 %. **TDS 8,59 %** (indice
1,34825, prisme 25,3 °C, échantillon 25,4 °C), **extraction 20,9 %**
(8,59 % × 18,3 g / 7,5 g, 18,3 g au script aussi), **1,57 g de solides**.

**Observé par David.** « Je préfère le goût » ; « 18 g semble se
confirmer comme le sweet spot pour une dose de 7,5 g ».

**Définitions.** Celles du 18/12 à 10 h 30. L'arrêt tombe à 29,62 s,
5,78 s après le début de l'infusion : **avant la fin de la transition de
6 s**, à 5,92 bar. Le script ne lit pas la fin de la montée (« — ») ; le
poids y est à 8,0 g, celui de la règle.

**Hydraulique.**

| Phase | Début | Durée | Volume | Pression |
| --- | ---: | ---: | ---: | --- |
| Précharge | 0,00 s | 8,08 s | — | 0,53 → 0,63 bar |
| Remplissage (Soft Soak) | 8,08 s | 10,10 s | 39,0 ml (3,86 ml/s) | 0,63 → **2,78 bar** |
| Montée (Cocoa Peak) | 18,18 s | **5,66 s** | 11,2 ml (1,99 ml/s) | 2,78 → 8,60 bar |
| Infusion (Lever Decline) | 23,84 s | 5,78 s | 8,4 ml (1,46 ml/s) | 8,60 → 5,92 bar |

- **Remplissage** fini à l'échéance de 10 s, à **2,78 bar** (2,49 bar à
  10 h 30). Depuis son début : 1 bar à 6,68 s et 26,5 ml, 2 bar à 8,94 s
  et 35,3 ml.
- **Goutte** (0,3 g) à 18,58 s, **+0,40 s** dans la montée, à 40,2 ml
  d'amont et **3,89 bar** (+1,59 s, 44,2 ml, 7,02 bar).
- **8 bar à 21,43 s, +3,25 s**, **4,0 g** en tasse (+2,36 s, 1,1 g).
  Pression maximale **8,61 bar** à 23,99 s. Montée finie à 8 g en
  **5,66 s** (9,12 s).
- **Infusion** : régulation à la pression pendant 4,8 s. Pompe à 36–42 %
  sur le plateau du script.
- **Galette sur le déclin** (script, 25,86 à 29,44 s, 6,94 ± 0,59 bar,
  1,67 g/s, 1,46 ml/s) : **4,16 bar·s/g** (5,36 à 10 h 30, − 22 %).
  Fenêtres de 2 s de **4,40** (maximum, à 26,92 s) à **3,90 bar·s/g** en
  fin, perte de **11 %** (26 %). Maximum − 31 % (6,34). La fenêtre ne
  couvre que le haut du déclin (arrêt avant 5,5 bar).
- Temps à ≥ 8 bar : 4,37 s (8,79 s). Depuis 8 bar : **8,19 s,
  1,67 g/s** en tasse, 1,52 ml/s d'amont (16,43 s, 1,13 g/s, 1,05 ml/s).
- **17,7 g à l'arrêt** (29,62 s, `weight >= 18 (anticipation)`),
  **18,3 g en poids final**, 0,5 g de gouttes. **Ratio 2,44.** Du début
  du remplissage à l'arrêt : **21,54 s** (28,85 s).
- Arrivée en tasse, depuis le début de la montée :

  | Infusion | 1 g | 5 g | 10 g |
  | --- | ---: | ---: | ---: |
  | **18/12 14 h 18, Philos 24, 18 g** | **1,0 s** | **3,9 s** | **6,9 s** |
  | 18/12 10 h 30, Philos 23, 20 g | 2,4 s | 6,8 s | 10,8 s |
  | 17/12 14 h 00, Philos 23, 17 g | 2,3 s | 5,8 s | 9,5 s |

**Thermique.** NTC à 90,07 °C au départ, 90,03 °C à la fin de la
précharge, **93,05 °C à la fin du remplissage** (+3,02 °C), +0,19 °C
pendant la montée, 93,23 °C au début de l'infusion. Pompe en marche, de
90,03 à 93,37 °C ; 93,30 °C à l'arrêt. **Tasse : 93,25 °C, +3,25 °C sur
la consigne** (+3,27 °C à 10 h 30). Énergie SSR : précharge 8,46 kJ,
remplissage 10,99 kJ, montée 0,10 kJ, infusion 0 ; **19,5 kJ avant la
montée** (18,7 kJ). Commande : 715 %·s à la précharge, 909 au
remplissage, 0 ensuite.

**Routine** : guide ouvert à **89,99 °C** ; rinçage de 5,0 s, 29,7 ml,
27,2 g, **8,44 bar**, NTC de 90,0 à 89,6 °C. Retour à la consigne en
0,0 s (minimum de 84,2 °C au rapport). Porte-filtre en place **965,4 s**
après la consigne (897,8 s) ; préparation de 187,0 s. Tasse de 115,5 g.

**Attendus vérifiés.** Aucun chiffré à l'avance (voir l'entrée de
10 h 30) ; repères en regard :

| Point | Repère | Mesuré |
| --- | --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 18 g | 1.2.2 / 1.2.2 ; seul l'arrêt diffère, à 18 g |
| Résistance | un chiffre ≈ 30 % avec le ViCafé : ≈ 3,8 bar·s/g depuis 5,36 | 4,16 bar·s/g (− 22 %) ; maximum − 31 % |
| Arrêt | 18 g | 17,7 g à l'arrêt, 18,3 g final, ratio 2,44 |
| Tasse | un peu moins d'extraction, en volume et en mouture (David) | **20,9 % : pas moins** (20,7 % à 10 h 30) ; goût préféré |

**Lecture.**

- *Un chiffre de Philos vaut ≈ 22 à 31 % de résistance avec ce café,
  mesuré.* 4,16 contre 5,36 bar·s/g au plateau, 4,40 contre 6,34 au
  maximum des fenêtres. La fenêtre de 14 h 18 ne couvre que le haut du
  déclin, où la galette a moins cédé : l'écart au plateau est plutôt
  sous-estimé. La règle du ViCafé (≈ 30 %) tient.
- *Extraction pas plus basse, mesuré.* 1,57 g de solides à 18,3 g, plus
  que les 1,55 g à 20,1 g et les 1,54 g à 17,2 g au chiffre 23. La mouture
  plus grosse et l'arrêt plus court n'ont pas baissé l'extraction (20,9 %
  contre 20,7 et 20,5 %) : les trois points tiennent dans l'écart entre
  galettes (± 0,05 g). Ce qui change, c'est la concentration : 8,59 %
  contre 7,68 %, au niveau attendu à 18 g sur la courbe ViCafé (8,6 %).
- *Courte, mesuré.* 21,54 s du remplissage à l'arrêt (28,85 s),
  goutte à 3,89 bar dès +0,40 s, 4,0 g en tasse à 8 bar, arrêt pendant le
  déclin à 5,92 bar : l'infusion ne voit pas le bas du profil (5,5 bar).
  Que cette fin plus haute en pression compte dans le goût : non testé.
- *Tasse aussi chaude qu'à 10 h 30, mesuré.* +3,25 °C et +3,27 °C, avec
  ≈ 900 s sur le groupe les deux fois : entre les deux tasses du jour, la
  température ne sépare rien. Face au 17/12 (+0,67 °C, « très acide »),
  la préférence à 18 g peut tenir au poids, au cran ou aux 2,6 °C de
  plus : rien ne les sépare.
- *Remplissage à 2,78 bar, rinçage à 8,44 bar.* La fin de remplissage
  monte encore (2,49 puis 2,78 bar) alors que la mouture est plus grosse :
  elle ne suit pas le cran ici (mesuré) ; le lien avec le temps sur le
  groupe reste une hypothèse. Le rinçage sous pression (8,44 bar, comme
  7,59 bar le 17/12 ; 0,17 bar à 10 h 30) dépend de ce qui est monté au
  rinçage, sans effet visible sur l'infusion.

**Observé par David, après coup.** Ce café met beaucoup plus longtemps à
se montrer sous le porte-filtre, comme une galette plus dense ; le débit
est ensuite plus rapide (la température ?). Au regard des mesures : la
goutte en tasse (0,3 g) arrive à 47,8 ml d'amont le 17/12, au-dessus des
39 à 47 ml du ViCafé, mais à 44,2 et 40,2 ml le 18/12, dedans. Ce que
l'œil voit sous le porte-filtre avant la goutte, la capture ne le mesure
pas. Les deux infusions du 18/12 ont la même température en tasse
(+3,3 °C) et des débits de 1,13 et 1,67 g/s : l'écart vient du cran
(mesuré). À cran égal, la tasse chaude du 18/12 à 10 h 30 coulait moins
vite (1,13 g/s) que la tasse fraîche du 17/12 (1,29 g/s) : les mesures ne
montrent pas que la température accélère le débit.

**Décision (David).** **Sans changement** : Philos 24, arrêt à 18 g,
pour une deuxième mesure au même réglage. La température reste à
≈ +3,3 °C, celle de l'attente habituelle du porte-filtre ; baisser la
précharge viendra plus tard. Ensuite : agir sur le cran ou sur la
température, un seul à la fois.

**Prochaine infusion.** Dark Chocolate (`profiles/dark-chocolate.json`
@ `f0a8d87`), **arrêt à 18 g** réglé à l'écran, anticipation de 0,5 g,
précharge de 8 s ; Finca Los Nogales, 7,5 g, **Philos 24**, puck screen,
porte-filtre sans fond ; TDS si David garde un échantillon.

| Point | Attendu |
| --- | --- |
| Profil | 1.2.2 ; en-tête identique au fichier sauf l'arrêt à 18 g ; trois phases |
| Remplissage | fin à l'échéance de 10 s, ≈ 39 ml ; 2,2 à 3,0 bar avec ≈ 900 s sur le groupe |
| Goutte, montée | goutte de +0,2 à +1,6 s, 39 à 45 ml ; 8 bar de +2,4 à +3,6 s ; maximum de 8,55 à 8,75 bar ; 8 g entre 5 et 7 s |
| Déclin | arrêt avant la fin de la transition, vers 5,8 à 6,1 bar ; **3,9 à 4,6 bar·s/g** (± 10 % autour de 4,16) ; perte sous 20 % |
| Débit | depuis 8 bar, 1,5 à 1,8 g/s sur 7 à 10 s |
| Arrêt | 17,6 à 17,8 g ; gouttes sous 1 g ; final de 18,1 à 18,6 g ; ratio de 2,41 à 2,48 |
| Durée | du remplissage à l'arrêt : 20 à 24 s |
| Chauffe | ≈ 900 s sur le groupe : +2,8 à +3,8 °C |
| Mesures | 1,52 à 1,62 g de solides (± 0,05 g entre galettes), TDS de 8,3 à 8,9 %, extraction de 20,3 à 21,6 % |
| Tasse | au regard du 18/12 à 14 h 18 (goût préféré) : même tasse attendue ; un écart de goût hors de ces plages de mesure dirait la part de la galette |
