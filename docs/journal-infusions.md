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
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 23** avec le Finca Los Nogales à partir du 17/12 à 14 h 00 (27 aux infusions de réglage : plus de 5,5 g/s) ; **27** avec le ViCafé à partir de l'infusion qui suit le 30/11 à 7 h 58 (28 depuis le 27/11 à 14 h 41, moulin nettoyé avant le 30/11 à 7 h 58 et avant le 6/12 à 9 h 28 ; 27 le 26/11 à 15 h 01 et le 27/11 à 10 h 22, 26 le 26/11 à 14 h 03, 32 par erreur à 14 h 12, 28 le 25/11 à 9 h 07, 30 et 32 avant) ; ViCafé depuis le 25/11 à 14 h 12, Cozy Chocolate avant. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | **8 s à 90 %** depuis le 10/12 à 9 h 48 (5 s réglées après le 9/12 à 15 h 11, jamais infusées) ; 7 s le 9/12 à 15 h 11 ; 5 s le 9/12 à 8 h 41 ; 8 s à 90 % avant | 4 octobre (8 s) |
| Consigne | **90 °C** à partir de l'infusion qui suit le 30/11 à 14 h 04 | 30 novembre (92 °C du 17 novembre ; 90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | **Dark Chocolate : 4 ml/s au Digmesa limités à 3 bar, fin à 1 g en tasse (10 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 4,5 ml/s, fin à 0,8 bar (10 s au plus), le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 40 % (MPB015), fin à 0,8 bar (10 s au plus) | 2 décembre (100 % avec la MPB003 depuis le 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | **Dark Chocolate : aucune, montée à la pression, 8,8 bar sans rampe, limitée à 5 ml/s, finie à 8 g en tasse (30 s au plus)** à partir de l'infusion qui suit le 8/12 à 10 h 55, comme le 7/12 ; single espresso : 2,8 ml/s limités à 2,75 bar, 6 s, puis montée de 2,8 à 9 ml/s en 2,5 s limitée à 9 bar, finie à 8 bar, le 8/12 à 10 h 55 et le 6/12 à 13 h 16 ; avant, pompe à 25 % (MPB015, 50 % avec la MPB003 jusqu'au 1/12), **6 s**, fin au temps, sans fin sur le poids | 6 s à partir de l'infusion qui suit le 4/12 à 14 h 15 (désactivée, mode « aucun », à 14 h 15 ; 8 s du 3/12 à 13 h 38 au 4/12 à 9 h 43 ; 6 s depuis l'infusion qui suit le 29/11 à 13 h 19 ; fin à 4 s ou au premier poids en tasse depuis le 5 octobre, 7 h 59) |
| Infusion | **Dark Chocolate : de 8,8 à 5,5 bar en 6 s, linéaire, limitée à 3 ml/s, arrêt à 20 g (30 s au plus), anticipation 0,5 g** à partir de l'infusion qui suit le 17/12 à 14 h 00 (celui du fichier) ; arrêt à 17 g le 17/12 à 14 h 00 (18 g prévus, non infusés) ; arrêt à 17 g le 16/12 à 14 h 18 ; arrêt à 11 g le 16/12 à 9 h 37 (15 g prévus, non infusés) ; arrêt à 16 g le 16/12 à 9 h 11 ; arrêt à 17 g le 15/12 à 9 h 11 et à 15 h 46 ; arrêt à 20 g depuis le 10/12 à 9 h 48, et de l'infusion qui suit le 8/12 à 10 h 55 au 9/12 à 8 h 41, comme le 7/12 ; Classic LM1 (1,2 → 1,1 g/s en tasse, ratio 1:2, 15 g) chargé le 9/12, jamais infusé ; Adaptive LM1 (Extraction au débit d'entrée, 20 g) le 9/12 à 15 h 11 ; single espresso avec déclin : plateau à 9 bar limité à 9 ml/s jusqu'à 8 g, puis déclin linéaire de 9 à 5,5 bar en 6 s, limité à 9 ml/s, arrêt à 20 g (30 s au plus par phase), le 8/12 à 10 h 55 ; single espresso : 9 bar limités à 9 ml/s, arrêt à 20 g (60 s au plus), anticipation 0,5 g, plafond de pompe global 60 %, le 6/12 à 13 h 16 ; avant, pompe jusqu'à 60 % (MPB015, 100 % avec la MPB003 jusqu'au 1/12), cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **0,5 g** avant la cible à partir de l'infusion qui suit le 29/11 à 13 h 19 (1,0 g depuis le 4 novembre après 9 h 44, 1,5 g du 31 octobre) ; **sans cible débit** à partir de l'infusion qui suit le 01/12 à 9 h 38 (1,30 g/s depuis l'infusion qui suit le 27/11 à 14 h 41 ; aucune du 24/11 à 14 h 18 au 27/11 à 14 h 41) | cible depuis le 1er novembre, 13 h 31 |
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
pour celles du 26 au 30 novembre à 7 h 58, `git show d263886:docs/journal-infusions.md`
pour celles du 30 novembre à 14 h 04 au 4 décembre. Les chiffres de chaque infusion restent dans la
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

## Entrées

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

**Décision (David).** **Arrêt à 20 g**, le reste inchangé.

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
| Tasse | acidité au regard de la tasse de 17 g (« très acide, mais intéressant ») |
