# Régulation en débit

Ce document garde l'analyse du 31 octobre 2026 sur un mode « flow control »,
alternative à la régulation en pression, et décrit sa mise en œuvre du
20 novembre 2026 (écran 0.5.10, anticipation de la pente en 0.5.11), une fois la pompe à engrenage en service
([pompe-engrenage.md](pompe-engrenage.md)). Les infusions citées sont dans
[journal-infusions.md](journal-infusions.md).

## Décisions

| Sujet | Décision |
| --- | --- |
| Architecture | **Cascade** : la boucle de débit déplace la consigne du PI de pression existant, entre 1 bar et `brew.target_pressure_bar`, qui devient le plafond |
| Départ | **À la première goutte** (0,3 g en tasse) ; avant, consigne à la cible pression, montée inchangée, Digmesa ignoré |
| Mesure | **Filtre complémentaire** : débit balance sur 1,5 s (2 s en 0.5.10), plus ce que le Digmesa a vu changer depuis (voir plus bas) |
| Suivi | **Second ordre** (0.5.11) : la consigne suit la pression voulue en 2 s et apprend sa pente en 6 s ; une galette qui s'ouvre ne laisse plus la consigne en retard |
| Désactivation | `brew.target_flow_g_s` à 0 : la consigne reste à la cible pression, comportement d'avant 0.5.10 |
| Sans balance | Pas de première goutte : régulation à la pression seule |
| Arrêt | Inchangé : poids cible moins `brew.stop_lead_g` |
| Réglage | Tuile « cible débit » en page 1, à côté de la cible pression ; 0 s'affiche « aucune » |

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
remplace pas le réglage du moulin. Une consigne de débit qui fait tomber la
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

## Mesures disponibles

Relevé sur le plateau du 31/10 10 h 16 :

| Mesure | Qualité | Limite |
| --- | --- | --- |
| Débitmètre amont (3450 imp/L, ≈ 0,29 ml par impulsion, débit calculé d'un front à l'autre) | 1,63 ml/s, écart-type 0,03 ml/s ; ≈ 4 impulsions/s à 1,2 ml/s | Pendant la montée, il lit 3,5 ml/s quand la tasse reçoit ≈ 1,5 g/s : l'eau remplit la chambre au-dessus de la galette et la galette. Au plateau, tasse / amont = 1,00 à 1,04 |
| Balance | ± 6 % sur une fenêtre de 2 s | Muette avant la goutte ; retard des gouttes et des jets ; balance perdue possible |
