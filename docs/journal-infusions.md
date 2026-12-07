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

Profil actif **« single espresso » avec déclin** (`profiles/single-espresso.json` @ `f0e6956`) à partir de l'infusion qui suit le 7/12 à 14 h 17 ; « Dark Chocolate » (`profiles/dark-chocolate.json` @ `f0a8d87`) le 7/12 à 9 h 46 et à 14 h 17 ; « single espresso » sans déclin avant. **ViCafé neuf** à partir de l'infusion qui suit le 25 novembre à 9 h 07 (Cozy Chocolate du 15 au 25 novembre,
ViCafé du 29 octobre au 11 novembre), panier LM1 41 mm, **porte-filtre
sans fond**. Dernière configuration sauvegardée : `configs/261202-104419.json`
(schéma 14 ; `configs/261201-102721.json` et `configs/261129-133741.json` avant) ; les changements suivants sont lus dans les captures. Le profil
« turbo shot » et ses essais sont dans [turboshot.md](turboshot.md).
L'historique des réglages avant le 4 novembre est dans
`git show 7c17133:docs/journal-infusions.md`.

| Réglage | Valeur | Depuis |
| --- | --- | --- |
| Firmware | **écran et sensors 1.2.1** (boucle de débit du Digmesa de 1.1.1, plus le mode vapeur) à partir de l'infusion qui suit le 6/12 à 13 h 16 ; écran et sensors 1.1.0 (moteur de phases, profil `profiles/single-espresso.json`) le 6/12 à 13 h 16 ; écran et sensors 1.0.0 le 2/12 après 14 h 00 (machine terminée ; l'écran accepte une majeure 1) ; écran et sensors 0.5.21 le 2/12 (consigne de la MPB015) ; écran et sensors 0.5.20 le 30/11 à 7 h 58 (poids de la cellule moyenné sur ses quatre dernières conversions) ; écran et sensors 0.5.19 le 28/11 à 8 h 02 (pile de l'écran, `DESK_WITHOUT_SENSORS`) ; écran 0.5.18 et sensors 0.5.17 depuis le 27/11 à 10 h 22, sensors laissé en 0.5.17 (0.5.18 corrige surtout la pile de l'écran) (départ du guide sur une balance stable à zéro, goutte de pré-infusion comptée depuis la pré-infusion) ; à 15 h 01 le 26/11, écran 0.5.16 et sensors 0.5.17, l'écran 0.5.17 flashé étant revenu à 0.5.16 | 26 novembre, 14 h 03 pour 0.5.16 (écran 0.5.15 et sensors 0.5.14 le 25 novembre à 14 h 12, écran 0.5.14 le 25 novembre à 9 h 07, 0.5.8 le 17 novembre à 14 h 30 ; écran 0.5.4 et sensors 0.5.3 le 14 novembre, écran 0.4.28 au 11 novembre) |
| Pompe | **à engrenage MPB015** (0,36 ml/tour, 100 % = 2 500 tr/min), fuite interne ≈ 5,5 ml/s à 9 bar, plateau de 9 bar vers 46 à 47 % pour ≈ 1,5 ml/s ; aspiration plafonnée vers 7,4 ml/s, d'où 50 % au plus à basse pression. MPB003 du 14/11 au 1/12 (fuite ≈ 3,2 ml/s à 9 bar, plateau vers 66 à 71 %). Digmesa à 2 490 imp/L. Voir [pompe-engrenage.md](pompe-engrenage.md) | 2 décembre (MPB003 depuis le 14 novembre, vibratoire OLAB avant) |
| Balance | **cellule du bac** (NAU7802, 1 kg), voir [tray-with-scale.md](tray-with-scale.md) ; Acaia Lunar avant | 26 novembre, 14 h 03 |
| Dose | **7,5 g**, pesée à chaque infusion | 30 octobre ; pesée depuis le 2 novembre |
| Moulin et mouture | **Mazzer Philos** (single dose), bague au **chiffre 27** à partir de l'infusion qui suit le 30/11 à 7 h 58 (28 depuis le 27/11 à 14 h 41, moulin nettoyé avant le 30/11 à 7 h 58 et avant le 6/12 à 9 h 28 ; 27 le 26/11 à 15 h 01 et le 27/11 à 10 h 22, 26 le 26/11 à 14 h 03, 32 par erreur à 14 h 12, 28 le 25/11 à 9 h 07, 30 et 32 avant) ; ViCafé depuis le 25/11 à 14 h 12, Cozy Chocolate avant. Avant : ancien moulin, ≈ deux crans plus serré que le cran ViCafé du 10 novembre le 15, desserré de deux crans ensuite | 18 novembre, 14 h 42 (ancien moulin jusqu'à 8 h 16) |
| Offset NTC | **−14 °C** (écran 0.4.4), mesuré au panier avec la SCACE ; −10,5 °C avant. Consigne bornée à 95 °C, coupure à 100 °C utilisateur (114 °C sonde) | 10 octobre |
| Sonde de pression | XDB401 lu sur J10 de la carte sensors avec la calibration de A2, loi de chauffe inchangée | 23 octobre (A2 de l'écran depuis le 7 octobre) |
| Précharge | 8 s à 90 % | 4 octobre |
| Consigne | **90 °C** à partir de l'infusion qui suit le 30/11 à 14 h 04 | 30 novembre (92 °C du 17 novembre ; 90 °C du 29 octobre ; 91 °C du 24 octobre ; 92 °C du 13 octobre ; 90 °C avant) |
| Remplissage | **single espresso : 4,5 ml/s, fin à 0,8 bar (10 s au plus)** à partir de l'infusion qui suit le 7/12 à 14 h 17, comme le 6/12 à 13 h 16 ; Dark Chocolate : 4 ml/s au Digmesa limités à 3 bar, fin à 1 g en tasse (10 s au plus), le 7/12 ; avant, pompe à 40 % (MPB015), fin à 0,8 bar (10 s au plus) | 2 décembre (100 % avec la MPB003 depuis le 16 novembre, 15 h 02 (70 % du 24 octobre ; 75 % avant) |
| Pré-infusion | **single espresso : 2,8 ml/s limités à 2,75 bar, 6 s, puis montée de 2,8 à 9 ml/s en 2,5 s limitée à 9 bar, finie à 8 bar**, à partir de l'infusion qui suit le 7/12 à 14 h 17, comme le 6/12 à 13 h 16 ; Dark Chocolate : aucune, montée à la pression, 8,8 bar sans rampe, limitée à 5 ml/s, finie à 8 g en tasse (30 s au plus), le 7/12 ; avant, pompe à 25 % (MPB015, 50 % avec la MPB003 jusqu'au 1/12), **6 s**, fin au temps, sans fin sur le poids | 6 s à partir de l'infusion qui suit le 4/12 à 14 h 15 (désactivée, mode « aucun », à 14 h 15 ; 8 s du 3/12 à 13 h 38 au 4/12 à 9 h 43 ; 6 s depuis l'infusion qui suit le 29/11 à 13 h 19 ; fin à 4 s ou au premier poids en tasse depuis le 5 octobre, 7 h 59) |
| Infusion | **single espresso : plateau à 9 bar limité à 9 ml/s jusqu'à 8 g, puis déclin linéaire de 9 à 5,5 bar en 6 s, limité à 9 ml/s, arrêt à 20 g** (30 s au plus par phase), anticipation 0,5 g, à partir de l'infusion qui suit le 7/12 à 14 h 17 ; Dark Chocolate : de 8,8 à 5,5 bar en 6 s, linéaire, limitée à 3 ml/s, arrêt à 20 g (30 s au plus), le 7/12 ; single espresso : 9 bar limités à 9 ml/s, arrêt à 20 g (60 s au plus), anticipation 0,5 g, plafond de pompe global 60 %, le 6/12 à 13 h 16 ; avant, pompe jusqu'à 60 % (MPB015, 100 % avec la MPB003 jusqu'au 1/12), cible 9 bar, arrêt à **20 g** ou 27 s, pompe arrêtée **0,5 g** avant la cible à partir de l'infusion qui suit le 29/11 à 13 h 19 (1,0 g depuis le 4 novembre après 9 h 44, 1,5 g du 31 octobre) ; **sans cible débit** à partir de l'infusion qui suit le 01/12 à 9 h 38 (1,30 g/s depuis l'infusion qui suit le 27/11 à 14 h 41 ; aucune du 24/11 à 14 h 18 au 27/11 à 14 h 41) | cible depuis le 1er novembre, 13 h 31 |
| Purge | pompe à **50 %** (MPB015), 10 s au plus (lu dans `configs/261202-104419.json`) | 2 décembre (100 % avec la MPB003) ; 15 s depuis la configuration du 25/11 ; 100 % et 30 s dans celle du 20/11 ; 80 % et 10 s au plus du 24 octobre, 10 h 22 |
| Puck screen | **aucun** à partir du 6/12 à 13 h 16 (oublié, puis laissé de côté) ; avant, **58 mm** posé sur la galette, **trous espacés face à la douche, mesh face au café** depuis le 5/12 à 10 h 24 (l'inverse le 4/12 à 14 h 15) | 4 décembre, 14 h 15 |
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
pour celles du 18 novembre à 14 h 42 au 20 novembre à 14 h 27, `git show 6d27cf2:docs/journal-infusions.md`
pour celles du 21 au 25 novembre à 14 h 12. Les chiffres de chaque infusion restent dans la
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

## Entrées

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
