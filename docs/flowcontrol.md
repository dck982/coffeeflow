# Régulation en débit

Ce document garde l'analyse du 31 octobre 2026 sur un mode « flow control »,
alternative à la régulation en pression, et décrit sa mise en œuvre du
20 novembre 2026 (écran 0.5.10, anticipation de la pente en 0.5.11, seuils
de départ et plancher en 0.5.14), une fois la pompe à engrenage en service
([pompe-engrenage.md](pompe-engrenage.md)). Il dit ensuite ce que la cible
débit a montré en service jusqu'au 1er décembre 2026, date où David l'a
désactivée, et ce qu'un contrôle du débit peut apporter ailleurs : café
clair, profil de levier, turbo shots. Les infusions citées sont dans
[journal-infusions.md](journal-infusions.md).

**Depuis le 6 décembre 2026, la régulation est celle du moteur de phases**
(crate `brew`, [profils.md](profils.md)) : les seuils de 0.5.14 et la cible
débit globale n'existent plus. Ce qui reste valable (cascade, filtre
complémentaire, anticipation de la pente) est repris plus bas ; ce qui est
remplacé est marqué *remplacé*.

## Régulation actuelle (moteur de phases)

Chaque phase du profil a une **consigne** et une **limite**, l'une en
pression, l'autre en débit (ou `off`, pompe arrêtée). Chacune a sa boucle ; la
commande de pompe est le **minimum** des deux, puis ramenée entre le plancher
et le plafond de pompe.

| Boucle | Réglage |
| --- | --- |
| Pression | PI de 6 %/bar et 4,5 %/bar·s ; terme dérivé 0,75 %/(bar/s) sur la pente mesurée, actif à l'entrée d'une phase dont la pression visée dépasse la mesure de plus de 1 bar, jusqu'au premier sommet de pression |
| Débit, Digmesa | anticipation de 1 % par 0,112 ml/s, plus 0,4 ml/s par bar mesuré (fuite interne de la pompe, au-delà de celle que contient la loi sous 1 bar), Kp 3 %/(ml/s), intégrale de 1 s bornée à ± 30 % ; la mesure est ignorée pendant la première seconde où la pompe démarre depuis l'arrêt et pendant la première seconde d'une phase (retard du Digmesa) |
| Débit, en tasse | la cascade de cette page, **en phases `ramp` et `brew` seulement**, et après la première goutte (0,3 g en tasse) ; avant, et dans les phases `filling` et `preinfusion`, le débit est celui du Digmesa. Sa consigne de pression va de 0 à la limite de pression de la phase |
| Plancher de pompe | 15 % : une commande plus basse est ramenée là ; seules `off` et une consigne de débit nulle arrêtent la pompe |
| Plafond de pompe | réglable, 60 % par défaut (`brew.pump_max_pct`, 15 à 100 par 5) |

- Une boucle non retenue suit la commande appliquée, pour reprendre sans
  à-coup. À 0,01 % près, les deux boucles sont à égalité et la boucle de
  consigne garde la main (et l'étiquette de régulation). La boucle de limite de pression garde son intégrale au moins au
  plancher de pompe ; ce point est à confirmer à l'infusion (voir
  [profils.md](profils.md#régulation)).
- Capteur de pression invalide : les boucles de pression se mettent au
  plancher et le débit en tasse n'est pas calculable. Sans balance, il n'y a
  pas d'infusion.
- Une phase au débit en tasse est une phase `ramp` ou `brew` dont la consigne
  est un débit, limitée en pression : c'est ainsi qu'un profil retrouve la
  cible débit de 0.5.10, mais dans la phase où il la veut.

## Décisions de 0.5.10 à 0.5.14 (historique)

| Sujet | Décision |
| --- | --- |
| Architecture | **Cascade** : la boucle de débit déplace la consigne du PI de pression existant, entre un plancher (2/3 du plafond depuis 0.5.14, 1 bar avant) et `brew.target_pressure_bar`, qui devient le plafond. *Remplacé : le plancher est 0, le plafond est la limite de pression de la phase* |
| Départ | **À la première goutte** (0,3 g en tasse) **et**, depuis 0.5.14, à 90 % de la cible pression ; avant, consigne à la cible pression, montée inchangée, Digmesa ignoré. *Remplacé : première goutte seulement, la prise en main à 90 % n'existe plus* |
| Mesure | **Filtre complémentaire** : débit balance sur 1,5 s (2 s en 0.5.10), plus ce que le Digmesa a vu changer depuis (voir plus bas) |
| Suivi | **Second ordre** (0.5.11) : la consigne suit la pression voulue en 2 s et apprend sa pente en 6 s ; une galette qui s'ouvre ne laisse plus la consigne en retard |
| Désactivation | `brew.target_flow_g_s` à 0 : la consigne reste à la cible pression, comportement d'avant 0.5.10. *Remplacé : le profil choisit, phase par phase* |
| Sans balance | Pas de première goutte : régulation à la pression seule. *Remplacé : pas de balance, pas d'infusion* |
| Arrêt | Inchangé : poids cible moins `brew.stop_lead_g`. *Aujourd'hui : poids cible et anticipation du profil* |
| Réglage | Tuile « cible débit » en page 1, à côté de la cible pression ; 0 s'affiche « aucune ». *Remplacé : consigne de débit d'une phase du profil* |

Les seuils de 0.5.14 sont supprimés : le plancher de pression aux 2/3 du
plafond, la prise en main de la régulation au débit à 90 % de la cascade, la
rampe de démarrage en pourcentage (pas de 5 % sur 2,5 s) et la prise en main
du PI aux 2/3 de la consigne. Un profil qui veut compacter la galette avant
de réguler au débit le déclare par une phase en pression.

## Pourquoi : la galette varie plus que la mouture

À réglages identiques, la résistance au plateau a varié de 6,0 bar·s/g
(30/10 14 h 44) à 5,2 bar·s/g (31/10 10 h 16), soit −14 %, dans les
± 18 % que le journal attribue au tassage. En pression, cette variation se
retrouve entière dans le débit, la durée et donc l'extraction : 1,47 g/s
puis 1,69 g/s. En débit, la durée et le ratio ne dépendent plus de la
galette ; c'est la pression qui varie.

## Le cas du 31 octobre à 10 h 16

Galette mesurée à 5,2 bar·s/g, régulée à 8,8 bar. Avec une consigne de
1,2 g/s (le débit qui a plu à David), en supposant une loi linéaire et un
arrêt vers 21 g :

| | Mesuré, en pression | Estimé, à 1,2 g/s |
| --- | ---: | ---: |
| Pression au plateau | 8,8 bar | **≈ 6,2 bar** (5,5 à 6,5) |
| Goutte → arrêt de la pompe | 13,4 s | **≈ 17 s** |
| Pompe en marche | 21,0 s | **≈ 25 s** |
| En tasse avant le plateau | 6,3 g | ≈ 2 à 3 g |

- Une galette se tasse moins à basse pression ; sa résistance baisse un
  peu, et la pression réelle serait plutôt dans le bas de la fourchette.
- La durée tombe dans les 25 à 27 s de pompe visées. La recette du
  torréfacteur, ramenée au panier LM1, donne ≈ 16 s de la goutte à
  l'arrêt pour 17,6 g : à 21 g, ≈ 17 s, comme ici.

## Ce que le débit corrige, et ce qu'il ne corrige pas

Estimation, non mesurée : une galette à 5,2 bar·s/g tenue à 1,2 g/s
s'approche du goût d'une galette à 7,4 bar·s/g qui coule à 1,2 g/s sous
9 bar, sans l'égaler.

- **Corrigé** : le temps de contact et l'eau par gramme de café sont les
  mêmes. C'est ce qui manquait à l'infusion « légère » du 31.
- **Pas corrigé** : la mouture plus grosse a moins de surface ; à temps
  égal, l'intérieur des particules s'extrait moins.
- **Peu d'effet de la pression elle-même** au-delà de ≈ 6 bar. Cameron
  et al. (2020, voir [turboshot.md](turboshot.md)) obtiennent même des
  extractions plus homogènes à 6 bar qu'à 9 bar, avec moins de colmatage.

Le débit rattrape un écart de galette ou une mouture un peu grosse ; il ne
remplace pas le réglage du moulin. *Ce que le service a montré depuis* :
l'estimation ci-dessus ne s'est pas vérifiée au goût, voir
[Bilan en service](#bilan-en-service-jusquau-1er-décembre-2026). Une consigne de débit qui fait tomber la
pression sous ≈ 5 bar dit que la mouture est trop grosse.

## Mise en œuvre (0.5.10)

### Pourquoi en cascade

Le PI de pression est réglé et éprouvé ; la boucle de débit ne fait que
déplacer sa consigne. Le plafond est une simple borne de cette consigne : il
n'y a pas deux boucles qui se disputent la pompe, ni d'intégrale qui
s'emballe dans celle qui n'est pas retenue. À 0, la consigne ne bouge pas.

La consigne tend vers **résistance × débit visé**, la résistance étant lue
comme pression mesurée / débit en tasse estimé, avec un temps de réponse de
2 s et, depuis 0.5.11, l'anticipation de sa pente (plus bas). Sous 0,3 g/s estimés, la résistance se lit mal : la consigne remonte vers
le plafond.

### Pourquoi pas le Digmesa seul

Après la première goutte, la galette absorbe encore. Débit amont (ml/s) et en
tasse (g/s), par tranches de 2 s depuis la goutte :

| Capture | 0–2 s | 2–4 s | 4–6 s | 6–8 s |
| --- | --- | --- | --- | --- |
| 20/11 7 h 47 | 3,03 / 1,11 | 1,34 / 1,28 | 1,54 / 1,37 | 1,31 / 1,42 |
| 18/11 8 h 16 | 2,73 / 0,78 | 4,70 / 1,11 | 3,09 / 1,43 | 1,48 / 1,42 |
| 17/11 8 h 08 | 3,10 / 0,51 | 4,17 / 1,35 | 2,19 / 1,47 | 1,56 / 1,50 |
| 16/11 11 h 29 | 4,02 / 1,11 | 1,86 / 1,18 | 2,16 / 1,07 | 1,90 / 1,21 |

La correction de compliance (0,45 ml/bar × pente de pression) ne couvre
qu'une partie de l'écart : il persiste à 8,5 bar. Le Digmesa seul fait croire
à une galette très perméable ; en simulation, la consigne tombait à 2,2 à
2,5 bar sur les galettes du 17 et du 18/11 pour 1,2 g/s visés.

### Filtre complémentaire

```
débit tasse = débit balance (fenêtre)
            + débit Digmesa courant − débit Digmesa moyen (même fenêtre)
```

- **Fenêtre** : 1,5 s depuis 0.5.11 (2 s avant), de points pris toutes les 250 ms dès l'entrée en
  infusion ; au moins 1 s pour une estimation. Les débits lents se lisent sur
  des cumuls (poids, volume, pression) : le bruit des gouttes et la résolution
  de 0,1 g s'y diluent.
- **Débit Digmesa courant** : sur les 3 dernières impulsions (≈ 1,2 ml,
  une valeur toutes les ≈ 0,3 s à 1,4 ml/s), datées à la milliseconde par la
  sensors, et borné par le temps écoulé depuis la dernière : une impulsion qui
  tarde fait baisser la lecture sans l'attendre.
- **Compliance** retirée des deux débits Digmesa : 0,45 ml/bar × variation de
  pression.

La balance donne la valeur juste, eau absorbée comprise ; le Digmesa apporte
la réactivité entre deux fenêtres.

### Simulation

`firmware/analysis/simulate_flow_control.py` rejoue la résistance des
infusions faites à la pompe à engrenage, à partir de `261115-214106` (pompe
remontée le 14/11 ; les captures antérieures sont à la pompe vibratoire), en
boucle fermée avec un portage de la machine. Le modèle de pompe est optimiste
à basse pression : les durées de la goutte à 19 g y sont trop courtes de 0,6 à
4,4 s.

Moyennes sur les 10 captures, temps de réponse de 2 s, 3 impulsions :

| Cible | Écart au débit visé | σ débit | Pression moyenne | σ pompe | Consigne minimale | Plafond atteint |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,0 g/s | 0,09 g/s | 0,13 g/s | 7,5 bar | 3,6 % | 6,2 bar | 0 % du plateau |
| 1,2 g/s | 0,12 g/s | 0,12 g/s | 8,1 bar | 2,2 % | 7,0 bar | 11 % |
| 1,4 g/s | 0,18 g/s | 0,11 g/s | 8,5 bar | 1,5 % | 7,5 bar | 38 % |

- **Le filtre complémentaire supprime l'effondrement** : à 1,2 g/s, la
  consigne minimale passe de 2,2–2,5 à 4,2–4,9 bar sur les galettes ouvertes
  du 17 et du 18/11, l'écart-type de pression de 1,1–1,3 à 0,4–0,75 bar.
- **Biais restant** : sur galette ouverte, le débit finit 5 à 10 % au-dessus
  de la cible. La balance, lue sur 2 s, a ≈ 1 s de retard sur la galette ;
  le Digmesa n'en corrige que la partie rapide.
- **Temps de réponse** : 1 s fait battre la pompe (σ 5,8 %) pour peu de gain ;
  3 à 4 s n'améliorent plus l'écart. **2 s retenues.** La fenêtre de 2 à
  5 impulsions change peu ; **3 retenues**.
- À 1,4 g/s, les galettes lentes (15/11, 16/11 à 15 h, les deux du 19/11)
  restent au plafond : c'est le cas prévu, la capture le montre.

### Anticipation de la pente (0.5.11)

Le 20/11 à 14 h 27, première infusion à 1,25 g/s, la galette s'ouvrait
pendant l'infusion : pression / débit en tasse de ≈ 3,6 bar·s/g à la montée,
≈ 2,2 bar·s/g à la fin. La consigne descendait de 8,3 à 3,0 bar, mais restait
≈ 0,8 bar au-dessus de la pression voulue : un premier ordre de 2 s suit une
rampe de 0,4 bar/s avec 2 × 0,4 bar de retard. Le débit a fini à 1,68 g/s.
Le PI de pression, lui, suivait sa consigne à 0,1 à 0,25 bar près.

La consigne suit désormais un filtre du second ordre :

```
écart    = pression voulue − consigne
pente   += écart × dt / (τ × τ_pente)       bornée à ± 2 bar/s
consigne += écart × dt / τ + pente × dt     bornée à [1 bar, plafond]
```

(*remplacé pour les bornes* : le moteur borne la consigne à [0, limite de
pression de la phase] ; τ, τ_pente et la borne de pente sont inchangés.)

avec τ = 2 s et τ_pente = 6 s (amortissement ζ ≈ 0,87). En butée, la pente
qui y pousse est remise à zéro. Sur une rampe, le retard s'annule.

Simulation des 12 infusions à la pompe à engrenage (jusqu'à 261120-142711),
cible 1,25 g/s :

| Réglage | Écart moyen au débit visé | 20/11 14 h 27 | σ pompe | Dépassement du plafond |
| --- | ---: | ---: | ---: | ---: |
| 0.5.10 : τ 2 s, fenêtre 2 s | 0,16 g/s | 1,81 g/s | 2,3 % | +0,40 bar |
| τ 1 s, fenêtre 2 s | 0,17 g/s | 1,67 g/s | 5,1 % | +0,40 bar |
| **0.5.11 : τ 2 s, τ_pente 6 s, fenêtre 1,5 s** | **0,13 g/s** | **1,47 g/s** | 2,8 % | +0,17 bar |
| τ_pente 4 s | 0,12 g/s | 1,41 g/s | 2,9 % | +0,17 bar |

- **Réduire τ ne suffit pas** : 14 h 27 gagne 0,14 g/s, mais l'écart moyen
  s'aggrave et la pompe bat deux fois plus.
- **Le prix est un creux sur un échelon.** À la goutte, si la pression voulue
  tombe d'un coup de 9 à 5,9 bar, la consigne descend 0,5 bar trop bas et ne
  revient qu'en ≈ 16 s (0,65 bar avec τ_pente 4 s, d'où les 6 s retenues).
  Une galette de résistance constante finit donc un peu sous son débit visé
  pendant les premières secondes.
- **N'apprendre la pente que près de la pression voulue** (à 0,5 ou 1 bar)
  supprime le creux, mais aussi le gain : la consigne n'est jamais à moins de
  0,8 bar pendant la rampe. Écarté.
- Le modèle reste optimiste : en réel, 14 h 27 coulait à 1,68 g/s, simulé à
  1,81 g/s. L'infusion suivante dira ce que vaut le gain en vrai.

## Bilan en service, jusqu'au 1er décembre 2026

Cible de 1,25 g/s du 20 au 24 novembre, puis de **1,30 g/s** du 28 novembre
au 1er décembre, MPB003, ViCafé et Mazzer Philos. Désactivée par David le
1er décembre 2026 : retour à la pression seule, plafond de 9 bar.

### Ce que la régulation a fait

Une cible fixe en g/s rencontre des galettes qui varient beaucoup. Au même
cran et à préparation égale, la résistance au plateau a un écart-type de
**20 à 25 %** (chiffres 27 et 28 du Philos), à peine moins que l'écart
entre deux crans. Avec 1,30 g/s visés et 9 bar de plafond, le seuil passe
vers **6,9 bar·s/g** :

| Galette | Ce que fait la régulation | Exemple |
| --- | --- | --- |
| Au-dessus de ≈ 6,9 bar·s/g | **rien** : consigne au plafond, le débit naturel est sous la cible et monte à mesure que la galette s'érode | 1/12 9 h 38 : 8,76 bar au plus bas, 1,04 → 1,21 g/s |
| Un peu en dessous | descend la consigne dès le départ ; le débit tient la cible | 30/11 14 h 04 : 8,3 → 6,97 bar, 1,30 g/s pendant 12,4 s |
| Bien en dessous | descend jusqu'au plancher, puis laisse filer le débit | 30/11 7 h 58 : plancher de 6 bar pendant 4,8 s, 1,6 à 2,0 g/s |

Elle n'a donc jamais tracé le profil des machines à levier (pression au
plafond, puis qui baisse pendant que le débit reste stable). Sur les
galettes résistantes, elle est restée au plafond. Sur les autres, elle a
baissé la pression dès le départ pour compenser une galette faible.

### Difficultés relevées

- **La galette se comprime.** Sous une pression plus basse, sa résistance
  baisse : le 24/11, la consigne est descendue de 7 à 4,4 bar et la
  résistance de 4,4 à 3,3 bar·s/g. D'où le plancher à 2/3 du plafond
  (0.5.14, *supprimé le 6 décembre* : la limite de pression de la phase
  borne seule la consigne). Conséquence : la régulation **amplifie** l'écart entre deux
  galettes, et une résistance mesurée à 6 bar ne se compare pas à une
  résistance mesurée à 9 bar.
- **Toutes les galettes s'érodent** : 12 à 37 % de résistance perdus entre
  le maximum et la fin, sur neuf infusions depuis le 20/11 (mesure ajoutée
  à `describe_hf_capture.py` le 1er décembre). La pression seule laisse
  cette perte passer dans le débit. La cible débit la reporte sur la
  pression.
- **Compenser n'a pas rendu le café meilleur.** Les deux infusions jugées
  un peu amères (29/11 13 h 19, 30/11 7 h 58) sont celles où la régulation a
  le plus agi : 6,51 et 5,86 bar au plateau, moins de 4 s à ≥ 8 bar. Les
  deux north stars (20/11 7 h 47, sans cible ; 1/12 9 h 38, cible sans
  effet) ont passé **toute l'infusion à ≥ 8 bar**. La note « très bon » du
  27/11 à 14 h 41, sans cible, aussi.
- **Le seuil de prise en main se confond avec la montée** (*supprimé le
  6 décembre*). La régulation démarre à la goutte et à 90 % du plafond : avec une galette faible, ces
  deux conditions tombent pendant la rampe, et la consigne descend avant
  qu'un plateau existe.

Lecture de David : pour un café foncé, la cible débit cache un tassage ou
un moulin irrégulier, elle ne rend pas le café meilleur. Une pompe
vibratoire avec une pause de pré-infusion, qui tient 9 bar le plus
longtemps possible, suffirait à ce café. Les données vont dans ce sens,
sur deux north stars.

## Ce qu'un contrôle du débit apporte ailleurs

Sur les machines à groupe E61, le « flow control » est une vanne à
pointeau réglée à la main pendant l'infusion. Les retours d'usage
convergent sur trois emplois :

1. **Pré-infusion lente et longue, pour les cafés clairs.** Ces cafés se
   dissolvent mal. Pour en tirer plus, on moud plus fin, et à 9 bar
   d'emblée la galette se colmate. Mouiller à faible débit pendant
   longtemps permet une mouture bien plus fine et allonge le contact. Il
   faut un moulin capable d'une mouture très fine et régulière. Pour un
   café foncé, la même recette surextrait et donne de l'amertume.
2. **Pression qui baisse en fin d'infusion, comme un levier à ressort.**
   On empêche le débit d'accélérer quand la galette s'érode ; plusieurs
   y voient plus de douceur, ou moins de dureté en fin de café, y compris
   avec un café foncé. D'autres, avec un café foncé, ont retiré le
   dispositif et reviennent à la pleine pression.
3. **Turbo shots et extractions rapides.** La pression n'y est qu'un
   plafond ; la vraie consigne est le débit en tasse. Voir
   [turboshot.md](turboshot.md#avec-la-pompe-à-engrenage).

La vanne manuelle n'est pas reproductible d'une infusion à l'autre ; c'est
ce qu'une régulation pilotée apporte. Le consensus place le gain sur les
cafés clairs et moyens-clairs ; sur les cafés foncés, il est discuté.

Ce que CoffeeFlow sait déjà faire, et ce qui manque :

| Emploi | Aujourd'hui | Manque |
| --- | --- | --- |
| Pré-infusion lente | pré-infusion à **puissance** fixe (50 %, ≈ 1,7 ml/s sur la MPB003), durée ou première goutte | une pré-infusion à **débit** fixe (ml/s, au Digmesa), indépendante de la pompe ; une pause (pompe arrêtée) avant la rampe |
| Levier | cible débit fixe | tenir le débit atteint (ci-dessous) |
| Turbo | cible débit de 0,5 à 3,0 g/s | une cible jusqu'à ≈ 5 à 10 g/s ; une pompe qui la livre |

## Piste : tenir le débit atteint à ≥ 8 bar

Plutôt qu'une cible en g/s choisie avant l'infusion, **mémoriser le débit
en tasse que la galette donne au plafond**, puis le tenir jusqu'à l'arrêt.
La pression part de 9 bar et descend au rythme de l'érosion : c'est le
profil d'un levier, réglé par la galette elle-même.

- **Déclenchement** : 2 s après le passage à 8 bar, comme le début du
  plateau de `describe_hf_capture.py`. Le débit mémorisé est la lecture du
  filtre complémentaire à cet instant, ou le débit à la résistance maximale
  sur fenêtre de 2 s (P / R_max).
- **Suite** : la cascade actuelle, inchangée, avec ce débit pour cible. Le
  plancher à 2/3 du plafond est supprimé depuis le 6 décembre : la piste
  se décrirait par une phase `brew` en débit, limitée en pression.
- **Ce que la piste ne fait pas** : une galette faible donne un débit
  élevé au plafond, et elle le garde ; rien n'est compensé. C'est voulu :
  la préparation se lit dans la capture au lieu d'être masquée.

Estimé sur deux captures, en supposant que la résistance suit sa baisse
mesurée et ne dépend pas de la pression (la compression la ferait
descendre un peu plus) :

| Infusion | Débit au déclenchement | Résistance en fin | Pression en fin | Durée depuis 8 bar |
| --- | ---: | ---: | ---: | ---: |
| 1/12 9 h 38 | ≈ 1,04 g/s | 6,86 bar·s/g | **≈ 7,1 bar** (8,74 mesurés) | ≈ 17,8 s (16,68 mesurés) |
| 30/11 14 h 04 | ≈ 1,22 g/s (P / R_max) | 5,33 bar·s/g | **≈ 6,5 bar** (7,00 mesurés) | proche de la mesure |

La différence avec la pression seule est modeste : environ 1,5 à 2 bar de
moins en fin d'infusion, et une seconde de plus. C'est la variante à
essayer si David veut goûter un profil de levier sur ce café, contre la
pression seule.

Variantes : un débit qui **baisse** lui aussi lentement (ressort de levier),
ou une baisse de pression imposée dans le temps, sans boucle de débit (la
pompe à engrenage suit une consigne de pression qui descend, ce que la
cascade sait déjà faire).

**Mesure de débit à soigner.** Au déclenchement, la balance lue sur 1,5 s
a ≈ 1 s de retard sur la galette, et le Digmesa compte encore l'eau que la
galette absorbe (voir [Pourquoi pas le Digmesa seul](#pourquoi-pas-le-digmesa-seul)).
Un débit mémorisé trop tôt serait trop bas : la consigne descendrait d'un
coup.

## Choix de la pompe

Les besoins de chaque emploi en débit, en pression et en résolution de
commande, et ce qu'en tirent la MPB003, la MPB010 et la MPB015, sont dans
[pompe-engrenage.md](pompe-engrenage.md#choix-selon-les-usages).

## Mesures disponibles

Relevé sur le plateau du 31/10 10 h 16 :

| Mesure | Qualité | Limite |
| --- | --- | --- |
| Débitmètre amont (3450 imp/L, ≈ 0,29 ml par impulsion, débit calculé d'un front à l'autre) | 1,63 ml/s, écart-type 0,03 ml/s ; ≈ 4 impulsions/s à 1,2 ml/s | Pendant la montée, il lit 3,5 ml/s quand la tasse reçoit ≈ 1,5 g/s : l'eau remplit la chambre au-dessus de la galette et la galette. Au plateau, tasse / amont = 1,00 à 1,04 |
| Balance | ± 6 % sur une fenêtre de 2 s | Muette avant la goutte ; retard des gouttes et des jets ; balance perdue possible |
