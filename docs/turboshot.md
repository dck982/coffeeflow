# Turbo shot

Ce document rassemble ce que l'on sait du turbo shot : l'étude dont il vient,
ce que les baristas en ont fait depuis, et ce que cela veut dire sur
CoffeeFlow. Le suivi des infusions reste dans
[journal-infusions.md](journal-infusions.md).

## Définition courte

Un turbo shot est un espresso **moins dosé**, moulu **beaucoup plus gros**,
extrait à **basse pression** (6 bar au plus) en **moins de 15 à 20 s**, à un
ratio d'environ **1:2,5 à 1:3**. Il vise une extraction plus homogène et plus
reproductible qu'un espresso classique, au prix d'une concentration plus
faible (≈ 8 à 9,5 % TDS au lieu de 10 à 12 %) et d'une texture plus légère.
L'écoulement est rapide et « moche » (jets, giclures) : c'est normal.

## L'étude d'origine

Cameron, Morisco, Hofstetter, Uman, Wilkinson, Kennedy, Fontenot, Lee,
Hendon et Foster, « Systematically Improving Espresso: Insights from
Mathematical Modeling and Experiment », *Matter* 2(3), 631–648, mars 2020,
[doi:10.1016/j.matt.2019.12.019](https://doi.org/10.1016/j.matt.2019.12.019)
(PDF librement accessible sur la page des publications de C. Hendon,
Université de l'Oregon).

### Montage expérimental

| Élément | Valeur |
| --- | --- |
| Machine | San Remo Opera 3 groupes (pression, température et temps contrôlés) |
| Paniers | 20 g, sans nervure |
| Moulin | Mahlkönig EK43, meules « coffee » ; réglage espresso usuel 1,3 à 2,3 |
| Tassage | Puqpress, 98 N ; la force de tassage ne changeait ni le temps ni l'EY de façon notable (le goût, si, non quantifié) |
| Recette de référence | 20,0 g → 40,0 g, ± 1 g toléré, **92 °C**, **6 bar statiques**, profil plat |
| Mesure | réfractomètre, TDS → EY ; n = 20 pour l'étalonnage, puis séries de 5 |

Pourquoi 6 bar : à 9 bar, la galette se colmatait aux moutures fines et
l'expérience ne couvrait pas toute la plage de mouture. À 6 bar, le temps de
shot est linéaire avec le réglage (R² = 0,995).

### Résultats

- **Effet volcan.** Le modèle, qui suppose un écoulement homogène, prédit
  une EY qui monte toujours quand on moud plus fin. Mesurée, l'EY passe par
  un **maximum vers le réglage 1,7** puis **baisse** aux réglages plus fins :
  des zones de la galette sont colmatées et peu extraites, d'autres
  surextraites. La moyenne mesurée cache ce mélange, qu'on goûte comme
  amer et acide à la fois.
- **Deux EY de 22 % ne se valent pas.** Le même 20 g → 40 g donne 22 %
  d'EY au réglage 1,3 (lent, colmaté) et 2,0 (rapide, homogène), avec une
  chimie forcément différente : il faut goûter, pas seulement mesurer.
- **Le temps n'est pas une variable indépendante.** Une mouture plus grosse
  peut extraire autant ou plus en moins de temps. Les 20–30 s de la
  définition SCA poussent à moudre dans la zone colmatée.
- **Moins de café extrait mieux.** À ratio constant, baisser la dose monte
  l'EY maximale ; la pression plus basse aussi (modèle, figure 3).

### Protocole proposé (figure 6)

1. Trouver un « point savoureux » avec la recette habituelle.
2. Soit (A) moudre plus gros jusqu'à l'EY maximale, puis **réduire le
   poids en tasse** pour retrouver l'EY du point savoureux : boisson plus
   courte, plus concentrée, plus reproductible ;
3. soit (B) **réduire la dose** (20 → 15 g, en gardant 40 g en tasse) et
   moudre **beaucoup plus gros** : même EY, 25 % de café en moins,
   **shots très rapides (< 15 s)**, concentration plus basse, profil
   aromatique différent.

C'est la voie B, **15 g → 40 g à 6 bar en 7 à 15 s** (ratio 1:2,7), que
l'on appelle aujourd'hui turbo shot. Le papier ne lui donne pas ce nom.

### Ce que l'étude dit elle-même de ses limites

- Les shots rapides ont moins de « complexité » qu'un 22 % obtenu en zone
  colmatée ; les auteurs proposent, sans y croire pour un usage courant, de
  mélanger un shot fort dosé peu extrait et un shot faible dosé très
  extrait.
- Un seul café testé ; les auteurs extrapolent à tous les arabicas parce
  qu'ils moulent de façon semblable.
- Mise en œuvre réelle : un café d'Eugene (Oregon) a baissé ses doses de
  25 % à partir de 2017 ; ses shots tombaient **couramment à 14 s**.

## Lectures postérieures

### James Hoffmann (2020, à la sortie du papier)

Réplication à Square Mile avec un EK43, 20 g → 40 g à 6 bar plat :

- le maximum d'EY est bien là, au réglage 1,8 à 1,85, avec un shot
  d'environ 15 s ; ce shot n'était pas bon tel quel, il a fallu ajuster la
  recette ensuite, comme le papier le demande ;
- les meilleurs shots : propres, sucrés, clairs, **≈ 9,5 % TDS**, texture
  correcte sans plus ;
- critiques : un seul café ; sur une Decent, l'écoulement passe souvent
  d'homogène à hétérogène en cours de shot (hausse brutale du débit à
  pression fixe), et même à 6 bar la galette finit par se défaire ;
- ce n'est **pas une recette d'automatisation** : il faut un barista qui
  goûte. Il faut aussi un moulin assez homogène.

(Il situe le café d'essai à Portland ; le papier dit Eugene.)

### Lance Hedrick, « Turbo shots » (2021)

Vidéo relue par Cameron et Hendon. Ce qui précise le papier :

- recette courante de Cameron : **15 g, ratio ≈ 1:3, 12 à 18 s**, plutôt
  sous 20 s ; au-delà de 20 s, des composés désagréables masquent le fruit
  et le chocolat ;
- **la pression est un leurre** : 6 bar est un **plafond**, pas une cible.
  La galette s'érode pendant le shot et ne tient pas la pression ; ce qui
  compte est le **débit, ≈ 4,5 à 5 g/s** ;
- utiliser un **panier adapté à la dose** (il fait 17 g → 51 g en 19 s à
  6 bar, sans pré-infusion, faute de panier de 15 g) ;
- le shot est laid, gicle, et c'est correct ; nettoyage pénible sans bec
  ou papier sous la galette ;
- variante pour torréfactions très claires (« blooming turbo », Decent) :
  ≈ 3 s à plein débit pour mouiller, fermeture jusqu'à ≈ 2 bar, puis
  ≈ 5 ml/s, toujours sous 20 s à 1:3.

### Lance Hedrick, tendances actuelles (vidéo récente)

Trois cafés réputés qui poussent la logique plus loin, vers des extractions
**basses** (10 à 16 % d'EY), des températures **basses** et des ratios
**longs**. La pression n'y joue plus aucun rôle.

| Programme | Dose → tasse | Ratio | Temps | Température | Particularités |
| --- | --- | --- | --- | --- | --- |
| SEY (Brooklyn) | 18 → 42 g | 1:2,3 | 9 à 12 s | 90 °C | 6 bar, papier sous la galette, débit d'origine de la machine ; ≈ 14 % d'EY mesurés |
| Big Sur « soup » (Shanghai) | 17 → 80 g | 1:4,7 | 15 à 18 s | 83 °C (88 °C à la maison) | mouture plus grosse que du filtre, sans tassage, papiers dessus et dessous ; ≈ 2 % TDS, 10 % d'EY |
| Motors (Paris) | 16 → 96–100 g | 1:6 | ≈ 16 s | < 90 °C (88 °C) | tasse changée à mi-poids, plein débit ≈ 9–10 g/s, bec recommandé |

Règle pratique qu'il donne pour régler le temps selon sa machine : mesurer
le débit libre du groupe sur 10 s. **Sous 7 g/s, viser 11 à 14 s** ; au-
dessus, 9 à 12 s. En mouture très grosse, le temps ne descend plus : il est
borné par la pompe, et on dispose d'une grande plage de mouture au même
temps. Prévoir une grille ou un papier sur la galette contre les cratères
de la douche, surtout avec beaucoup d'espace libre.

### Lance Hedrick, machine à pompe rotative (vidéo récente)

Machine d'Alibaba (≈ 300 $) : pompe rotative avec bouton de débit,
manomètre au groupe, **sans chauffe** ; l'eau chaude vient d'un réservoir
externe. Ce qui intéresse CoffeeFlow :

- le bouton règle le **débit** ; la pression n'est que le produit du débit
  et de la résistance de la galette. Remplissage rapide, puis débit
  réduit, ≈ 8 bar, pression laissée décliner comme sur un levier
  (20 g → 35 g) ;
- débit trop bas vers zéro : la pompe se désamorce ; un bloom à l'arrêt
  marche mal, ≈ 2 g/s en remplace un ;
- profil **« ultra low contact »** (Decent) : 15 g en panier 49 mm, eau à
  **87 °C** pour le remplissage, puis **eau froide ajoutée** au réservoir
  pendant le shot, jusqu'à **≈ 70 °C** à la fin (66 à 67 °C visés) ;
  48,7 g en 11 s, TDS juste sous 6 %, 18 % d'EY ; « bonbon à la
  framboise », fleurs blanches, corps de nectar, son meilleur shot de la
  machine.

Sur CoffeeFlow, l'eau passe par la chaudière : l'eau froide n'arrive pas
au panier directement, et la descente se règle par la chauffe (consigne,
précharge, chauffe coupée pendant l'écoulement). Voir l'entrée du
27 octobre dans [journal-infusions.md](journal-infusions.md).

## Repères de recette

| Grandeur | Papier (2020) | Turbo courant | Tendance « soupe » |
| --- | --- | --- | --- |
| Dose | 15 g en panier de 20 g | 15 à 17 g, panier adapté | 16 à 18 g, panier plus grand |
| Ratio | 1:2,7 | 1:2,5 à 1:3 | 1:4,5 à 1:6 |
| Temps | 7 à 15 s | 12 à 18 s, < 20 s | 9 à 18 s, borné par la pompe |
| Pression | 6 bar statiques | 6 bar au plus | sans importance |
| Débit en tasse | — | 4,5 à 5 g/s | 5 à 10 g/s |
| Température | 92 °C | 90 à 93 °C | 83 à 90 °C |
| TDS / EY | ≈ 22 à 24 % d'EY | 8 à 9,5 % TDS | 2 à 5 % TDS, 10 à 16 % d'EY |

## Sur CoffeeFlow

### Ce que la machine imposait avec la pompe vibratoire

Essais du 26 octobre au 3 novembre, pompe vibratoire OLAB ; la pompe à
engrenage la remplace depuis le 14 novembre (section suivante).

- **Débit libre de 5,68 g/s à 100 %** ([purge_sans_resistance.html](purge_sans_resistance.html)),
  sous les 7 g/s de la règle de Hedrick : viser **11 à 14 s** d'écoulement.
  Le débitmètre sous-compte d'environ 1,4 à ce débit : 3,7 ml/s comptés
  valent ≈ 5,2 g/s.
- **La pression n'est pas réglable à débit élevé.** La pompe vibrante
  plafonne : avec la mouture du single espresso et 11 g dans le panier de
  58 mm, la galette est si perméable (0,38 à 0,43 bar·s/g) que 100 % ne
  donne que ≈ 2 bar. `brew.target_pressure_bar` n'agit qu'en
  plafond ; il ne devient actif que si la mouture est assez fine pour que
  la galette monte jusqu'à la cible. La pompe à 100 % tient ≈ 4,9 g/s
  sous 2 bar et **≈ 4,4 g/s sous 4,85 bar** (15 g, 26/10 à 15 h 35) ;
  le débit à 6 bar n'est pas mesuré.
- **Arrêt au poids.** Le firmware coupe la pompe à
  `target_weight_g − rampdown.lead_weight_g` (en mode `none`). Le café
  continue d'arriver pendant ≈ 0,9 s après la coupure, quel que soit le
  débit : à 1,1 g/s cela fait ≈ 1 g, à 5 g/s ≈ 4,5 g. Le décalage à
  prévoir est proportionnel au débit.
- **`brew.target_time_s` ne sert pas** quand la balance est présente : il
  ne s'applique qu'en infusion sans objectif de poids.
- **Remplissage.** Avec 11 g dans le panier de 58 mm 15 g, le remplissage
  à 70 % admet 25 à 29 ml : fin sur la pression à 25,2 ml le 26/10 à
  13 h 32, échéance de 10 s sans atteindre 0,8 bar à 9 h 34. Première
  goutte entre 26 et 32 ml (≈ 27 ml avec 8 g en LM1 41 mm). Ces 9 à 12 s
  de mouillage à basse pression avant la première goutte n'existent pas
  dans les recettes publiées, qui partent sans pré-infusion.

### Avec la pompe à engrenage

Aucun turbo shot n'a encore été tiré avec la pompe à engrenage. Ce
qu'elle change, estimé :

- **Le débit devient la consigne.** Sur une galette de turbo (0,4 à
  1,6 bar·s/g), la pression n'atteint presque jamais le plafond : une
  consigne de pression ne règle rien, et avec la pompe vibratoire c'était
  la pompe qui fixait le débit (≈ 4,9 g/s à 100 %, 3,8 g/s à 70 %). Pour
  changer la durée, il fallait ouvrir le moulin, et les moutures grosses
  ont donné le goût de carton du 4 novembre. Avec `brew.target_flow_g_s`,
  le débit se règle à mouture fixe ; c'est ce que demandait la reprise
  (« régler le débit par la pompe plutôt qu'en ouvrant le moulin »).
- **L'érosion est compensée.** À mouture grosse, la galette perdait 16 %
  de résistance pendant le shot (26/10 à 16 h 32) ; à débit tenu, la
  pression baisse au lieu que le débit monte.
- **Le « blooming turbo »** (≈ 3 s à plein débit, fermeture jusqu'à
  ≈ 2 bar, puis ≈ 5 ml/s) est un profil de débit : remplissage, pause,
  puis cible débit.
- **Le firmware borne la cible à 3,0 g/s** (schéma 14). Un turbo demande
  4,5 à 5 g/s, une « soupe » 5 à 10 g/s : la borne est à relever, et la
  régulation (fenêtre de balance de 1,5 s, Digmesa) à vérifier à ces
  débits.
- **La MPB003 n'y suffit pas.** Elle livre ≈ 4 à 4,5 ml/s entre 2 et
  6 bar (estimé), moins que la pompe vibratoire. La MPB015 en livre ≈ 18
  à 20 ml/s, et elle remplirait le circuit en 2 à 3 s au lieu de 6 à 8 s,
  ce qui raccourcit le mouillage d'≈ 10 s avant la goutte, absent des
  recettes publiées. Comparaison complète dans
  [pompe-engrenage.md](pompe-engrenage.md#choix-selon-les-usages).

Le contrôle du débit, inutile sur l'espresso au café foncé
([flowcontrol.md](flowcontrol.md#bilan-en-service-jusquau-1er-décembre-2026)),
est donc au cœur du turbo : c'est le seul usage où il fixe la recette
elle-même.

## Essais

Le détail de chaque essai est dans [journal-infusions.md](journal-infusions.md) ;
cette section ne garde que la comparaison avec les repères de recette.

### 26 octobre 2026, 9 h 34 — `261026-093443`

Profil « turbo shot » de `configs/261026-093452.json` : 11,0 g en panier
58 mm 15 g (73 % de la capacité, comme 15 g en 20 g dans le papier), cible
45 g et 6 bar, pompe à 100 %, 91 °C, remplissage 70 % / 0,8 bar / 10 s,
pré-infusion 50 % / 4 s ou goutte, `lead_weight_g` de 1,0 g. Café « Cozy
Chocolate » (Brésil, nature), **même mouture que le single espresso**,
café tassé (« mis à niveau » sur le moment, déjà un tassage maximal
selon David à 13 h 32). Écran et sensors 0.4.24.
Goût : **très intéressant, zéro amertume, notes florales**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 10,05 s (échéance), 28,7 ml, 0,77 bar | — |
| Pré-infusion | 1,92 s, 2,6 ml, finie sur la goutte, 0,80 bar | aucune |
| Première goutte → arrêt | **10,9 s** | 11 à 14 s sur cette machine |
| Pompe en marche | 22,9 s | < 20 s |
| Pression d'infusion | **2,1 bar** (2,17 max), pompe à 100 % dès 2,9 s | 6 bar au plus |
| Débit en tasse | **≈ 4,9 g/s** (10 → 40 g en 5,9 s) | 4,5 à 5 g/s |
| Résistance de la galette | 0,43 bar·s/g (7,8 pour l'espresso du 25/10) | — |
| Poids | 44,4 g à la coupure, **48,5 g final** | 45 g visés |
| Ratio | **1:4,4** | 1:2,5 à 1:3 |
| NTC tasse | 89,37 °C, −1,63 °C sous la consigne | 90 à 93 °C |

Lecture : l'hydraulique est celle d'un turbo moderne borné par la pompe
(débit, temps d'écoulement, dose relative au panier), mais à **2 bar** et
non 6, et le **ratio** est celui d'une « soupe » légère, pas d'un turbo.
Pour un turbo au sens du papier avec 11 g : 30 à 33 g en tasse, et une
mouture assez fine pour que la pression monte vers 6 bar en restant sous
15 s d'écoulement.

### 26 octobre 2026, 13 h 32 — `261026-133226`

Même profil, **cible 40 g** et **88 °C** (`configs/261026-142235.json`),
même café, même mouture, même tassage, sans puck screen. Goût : **bon,
mais très léger**, pas d'amertume, légère acidité, **pas de crema**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 7,90 s, 25,2 ml, fini sur la pression (0,89 bar) | — |
| Pré-infusion | 0,79 s, 1,2 ml, finie sur la goutte, 0,90 bar | aucune |
| Première goutte → arrêt | **9,6 s** | 11 à 14 s sur cette machine |
| Pompe en marche | 18,4 s | < 20 s |
| Pression d'infusion | **1,9 bar** (1,98 max), pompe à 100 % dès 2,7 s | 6 bar au plus |
| Débit en tasse | **≈ 4,9 g/s** (10 → 39,6 g en 5,8 s) | 4,5 à 5 g/s |
| Résistance de la galette | 0,38 bar·s/g | — |
| Poids | 39,6 g à la coupure, **44,2 g final** | 40 g visés |
| Ratio | **1:4,0** | 1:2,5 à 1:3 |
| NTC tasse | 88,74 °C, **+0,74 °C** au-dessus de la consigne | 90 à 93 °C |

Lecture : le tassage ne change pas la galette ; la pression reste à 2 bar.
La consigne baisse de 3 °C mais la tasse de 0,63 °C seulement. L'arrêt
laisse encore ≈ 1 s de débit, ≈ 5 g, arriver après le seuil.

### 26 octobre 2026, 15 h 35 — `261026-153548`

**15 g** dans le même panier, cible 45 g, `lead_weight_g` de 5,0 g, 88 °C
(`configs/261026-153711.json`) ; même mouture, même tassage. Goût :
**espresso long, crema onctueuse, goût caractéristique de l'espresso,
légère amertume** ; loin de la « soupe » fruitée des deux essais à 11 g.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 6,28 s, 19,7 ml, fini sur la pression (0,97 bar) | — |
| Pré-infusion | 4,08 s, 5,5 ml, finie à l'échéance, 1,31 bar | aucune |
| Pompe avant la goutte | **12,0 s** | 0 dans le papier |
| Première goutte → arrêt | **9,9 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pompe en marche | 21,9 s | < 20 s |
| Pression d'infusion | **4,85 bar** (4,91 max), pompe à 97–100 % | 6 bar au plus |
| Débit en tasse | **4,40 g/s** | 4,5 à 5 g/s |
| Résistance de la galette | **1,10 bar·s/g** | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 40,8 g à la coupure, **43,9 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC tasse | 89,37 °C, +1,37 °C au-dessus de la consigne | 90 à 93 °C |

Lecture : la galette, le débit, le ratio et le temps depuis la goutte
sont ceux du turbo du papier, à 4,9 bar au lieu de 6. Ce qui l'en
éloigne est le **mouillage de 12 s** avant la goutte, absent du papier, et
la mouture espresso, plus fine. Passer de 11 à 15 g a triplé la
résistance (0,38 → 1,10 bar·s/g).

### 26 octobre 2026, 16 h 32 — `261026-163228`

Même recette qu'à 15 h 35 (15 g, 45 g, 88 °C), **mouture nettement plus
grosse**. David voit du **channelling** ; goût **plat**, sans fruité,
amertume attribuée au channelling.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Pompe avant la goutte | 9,0 s (pré-infusion finie sur la goutte) | 0 dans le papier |
| Première goutte → arrêt | **10,6 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | 2,52 → **2,33 bar**, pompe à 100 % | 6 bar au plus |
| Débit en tasse | 4,30 → **4,86 g/s** | 4,5 à 5 g/s |
| Résistance de la galette | **0,58 → 0,49 bar·s/g**, −16 % | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | **44,0 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC tasse | 88,77 °C ; la NTC chute de 6,9 °C pendant l'écoulement | 90 à 93 °C |

Lecture : grossir la mouture divise la résistance par 2 sans raccourcir
l'écoulement, borné par la pompe. La galette s'érode pendant le shot, ce
qu'elle ne faisait pas à mouture espresso et à pression plus haute. La
**résistance par tranche de 10 g** est la mesure de l'érosion : constante
à 15 h 35, en baisse ici.

### 27 octobre 2026, 7 h 44 — `261027-074432`

Même recette qu'à 16 h 32 (15 g, mouture grosse, 45 g, 88 °C), **pompe à
70 %** et **puck screen**, changés ensemble. Galette qui tient mieux selon
David ; goût **moins fort qu'un espresso**, **acidité agréable, légère** ;
café jugé **trop chaud**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Pompe avant la goutte | 8,9 s (pré-infusion finie sur la goutte) | 0 dans le papier |
| Première goutte → arrêt | **12,5 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | **1,85 à 1,90 bar**, pompe à 70 % | 6 bar au plus |
| Débit en tasse | **3,78 g/s** | 4,5 à 5 g/s |
| Résistance de la galette | **0,51 → 0,52 bar·s/g**, constante | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | **43,0 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC tasse | 88,20 °C, la plus basse des cinq ; +1,83 °C au début de l'infusion, −3,7 °C pendant l'écoulement | 83 à 90 °C dans les recettes récentes |

Lecture : la galette ne s'érode plus, sans que la capture dise si c'est
la pompe ou le puck screen. Le débit tombe sous les repères du turbo,
et le temps entre dans ceux de Hedrick pour cette pompe. Prochain levier
de David : la pompe à 100 % avec le puck screen, pour savoir lequel des
deux tient la galette, et le remplissage à 100 % pour écourter le mouillage ; la température (86 °C, 2 s de précharge) ensuite.

### 27 octobre 2026, 13 h 16 — `261027-131653`

Même recette qu'à 7 h 44 (15 g, mouture grosse, puck screen, 45 g),
**pompe et remplissage à 100 %**, **86 °C et 2 s de précharge**, changés
ensemble. Goût **un peu amer**, **plus plat**, saveurs un peu plus
lisibles ; David pas convaincu, et soupçonne un **channelling massif**,
difficile à voir avec le porte-filtre low-touch.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Pompe avant la goutte | **5,8 s** (pré-infusion sautée) | 0 dans le papier |
| Première goutte → arrêt | **9,6 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | 2,34 → **2,53 bar**, pompe à 100 % | 6 bar au plus |
| Débit en tasse | 4,82 → **4,57 g/s** | 4,5 à 5 g/s |
| Résistance de la galette | **0,49 → 0,55 bar·s/g**, +12 % (+9 % corrigé de la viscosité) | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | **43,7 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC tasse | **82,52 °C** ; la NTC chute de 6,3 °C pendant l'écoulement | 83 à 90 °C dans les recettes récentes |

Lecture : aucun canal ne se creuse pendant l'écoulement (la résistance
monte) ; un canal ouvert dès le départ ne se voit pas dans la capture.
Le remplissage à 100 % fait sauter la pré-infusion. La tasse perd 5,7 °C,
surtout par la précharge courte.

### 27 octobre 2026, 13 h 49 — `261027-134905`

Comme à 13 h 16, avec la **mouture espresso** : seule la mouture change.
**Moins d'amertume**, mais **moins bon que 15 h 35 la veille**, plus
chaud.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Pompe avant la goutte | 11,0 s (pré-infusion finie à l'échéance) | — |
| Première goutte → arrêt | **10,6 s** ; 21,6 s depuis le démarrage de la pompe | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | 4,9 → **5,58 bar**, pompe bridée à 86–92 % par le PI dès 4 bar | 6 bar au plus |
| Débit en tasse | **4,03 g/s** | 4,5 à 5 g/s |
| Résistance de la galette | **1,26 à 1,39 bar·s/g** (1,25 corrigé de la viscosité) | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | **42,9 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC tasse | **83,16 °C** (89,37 °C à 15 h 35) | 83 à 90 °C dans les recettes récentes |

Lecture : hydraulique proche de 15 h 35 (mêmes temps, résistance
≈ 12 % plus haute) ; l'écart principal est la température, −6,2 °C en
tasse.

**Meilleur au goût selon David** : l'essai de **15 h 35** (15 g, mouture
espresso, plateau à 4,85 bar, 1:2,9), devant la mouture grosse de 16 h 32
et les deux essais à 11 g.

### 2 novembre 2026 — panier 49 mm

Kit Normcore « step down » 58 → 49 mm : panier, **papier au fond**, puck
screen 49 mm et **ressort** qui le tient contre la galette. Profil
« turbo shot » : cible 45 g, `stop_lead_g` de 5,0 g, 6 bar, pompe à
100 %, 88 °C, précharge de 8 s, remplissage 100 % / 0,8 bar / 10 s,
pré-infusion 50 % / 4 s ou goutte. Écran 0.4.27, sensors 0.4.24.

Dose choisie avant l'essai : avec la mouture du single espresso (LM1
7,5 g), retrouver la galette de 15 h 35 le 26/10 (≈ 1,1 bar·s/g). Par la
loi de Darcy, 15 g en 49 mm résistent comme 8 g en LM1, soit un
espresso ; la même résistance qu'à 15 h 35 demande 15 × (49/58)⁴ ≈ 7,6 g,
la même hauteur de galette 15 × (49/58)² ≈ 10,7 g. D'où **10 g**.

#### 13 h 56 — `261102-135656`

**10 g**, mouture du single espresso. Goût **pas terrible**. Le café a
peiné à sortir sous le panier, **surtout d'un côté**. Galette très mince
au fond du panier, **très dense** après l'infusion, **énormément
d'espace libre**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 8,25 s, fini sur la pression, 31,6 ml | — |
| Pré-infusion | 0,29 s, finie sur la goutte | aucune |
| Première goutte | 9,4 s après le démarrage de la pompe, **34,8 ml** | 0 dans le papier |
| Première goutte → arrêt | **14,3 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | 3,9 → **5,7 bar**, en hausse jusqu'à l'arrêt ; pompe bridée à 93 % dès 4,2 bar | 6 bar au plus |
| Débit en tasse | **3,80 g/s** (10 → 40,7 g) | 4,5 à 5 g/s |
| Résistance de la galette | **≈ 1,1 → 1,4 bar·s/g**, en hausse | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 40,7 g à l'arrêt, **44,1 g final** | 30 g à 1:3 |
| Ratio | **1:4,4** | 1:2,5 à 1:3 |
| NTC | 89,7 → 82,3 °C pendant l'infusion ; **85,8 °C** pondérée par la tasse | 83 à 90 °C dans les recettes récentes |

Lecture : la dose estimée donne la galette visée, un peu plus résistante
qu'à 15 h 35 le 26/10. La cible de 45 g, restée celle des 15 g, fait un
ratio de 1:4,4, celui des essais à 11 g jugés « très légers ». La
résistance monte pendant le shot : la galette se tasse au lieu de
s'éroder. L'écoulement d'un seul côté ne se voit pas dans la capture.

#### 14 h 08 — `261102-140827`

**15 g**, mouture **cinq crans plus grosse** que celle du single
espresso. Goût **plus doux,
plus crémeux**. David trouve la **première goutte très tardive**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 6,97 s, fini sur la pression, 26,1 ml | — |
| Pré-infusion | **4,07 s, échéance**, 5,8 ml | aucune |
| Première goutte | **13,2 s** après le démarrage de la pompe, **37,4 ml**, 1,57 bar | 0 dans le papier |
| Première goutte → arrêt | **12,8 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pression d'infusion | 3,7 → **6,0 bar**, plafond atteint vers 31 s ; pompe bridée dès 4,2 bar, **85 %** à la fin | 6 bar au plus |
| Débit en tasse | **3,71 g/s** (10 → 40,6 g) | 4,5 à 5 g/s |
| Résistance de la galette | **≈ 1,2 → 1,6 bar·s/g**, en hausse | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 40,6 g à l'arrêt, **43,4 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC | 88,5 → 82,5 °C pendant l'infusion ; **86,8 °C** pondérée par la tasse | 83 à 90 °C dans les recettes récentes |

Lecture : premier essai dans tous les repères du turbo sauf le débit :
ratio, temps depuis la goutte et pression au plus de 6 bar. Le plafond
`target_pressure_bar` agit pour la première fois. Le débit manque
≈ 0,7 g/s : la galette résiste un peu plus qu'à 10 g et qu'à 15 h 35 le
26/10, et se tasse aussi pendant le shot. Il faudrait ≈ 1,1 à
1,2 bar·s/g pour ≈ 4,4 g/s, soit une mouture un peu plus grosse. La
première goutte arrive après **37,4 ml**, contre 28,4 ml avec 15 g en
58 mm le 26/10 : le panier 49 mm, son adaptateur et le papier gardent
≈ 9 ml de plus avant la goutte (estimé). Ce volume ne dépend presque pas
de la mouture : ouvrir le moulin ne devrait guère avancer la goutte. (Le
3/11, retirer le papier l'avance de 5,8 ml.)

Prochain essai de David : **six crans** plus gros que le single espresso,
mêmes 15 g. Revenir au single espresso demandera six crans dans l'autre
sens.

### 3 novembre 2026, 7 h 54 — `261103-075424`

**15 g**, mouture **six crans** plus grosse que celle du single espresso,
**sans papier au fond du panier** (il gênait pour sortir la galette) ;
même profil qu'à 14 h 08 le 2/11. Le café arrive plus vite sous le panier.
L'écran affichait 3,5 g/s. Goût **un peu amer, trop extrait**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 7,13 s, fini sur la pression, 27,0 ml | — |
| Pré-infusion | 2,51 s, finie sur la goutte | aucune |
| Première goutte | **10,4 s** après le démarrage de la pompe, **31,6 ml**, 0,93 bar | 0 dans le papier |
| Première goutte → arrêt | **14,1 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pompe en marche | 24,5 s | < 20 s |
| Pression d'infusion | 3,9 → **5,8 bar** ; pompe à 100 % jusqu'à 4,2 bar, bridée à **84 %** à la fin | 6 bar au plus |
| Débit en tasse | **3,46 g/s** (10 → 40 g) | 4,5 à 5 g/s |
| Résistance par tranche de 10 g, de 10 à 40 g | **1,25 / 1,36 / 1,64 bar·s/g** (1,33 / 1,54 / 1,66 à 14 h 08) | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 40,6 g à l'arrêt, **43,7 g final** | 45 g visés |
| Ratio | **1:2,9** | 1:2,5 à 1:3 |
| NTC | 89,7 → 83,0 °C pendant l'infusion ; **86,8 °C** pondérée par la tasse | 83 à 90 °C dans les recettes récentes |

Lecture :

- *Papier.* Sans lui, la goutte arrive **5,8 ml et 2,8 s plus tôt** ; le
  volume du remplissage, lui, ne change pas (27,0 ml contre 26,1 ml). Le
  papier comptait donc dans les ≈ 9 ml de plus avant la goutte du panier
  49 mm.
- *Débit.* La goutte tombe pendant la montée en pression : les 10 → 20 g
  coulent à 3,9 bar en moyenne, pompe à 100 %, à 3,1 g/s. La fin du shot
  est celle de 14 h 08 : la galette se tasse jusqu'à 1,64 bar·s/g, et le
  plafond de 6 bar borne le débit à ≈ 6 / 1,64 ≈ 3,6 g/s. Le cran de plus,
  confondu avec le retrait du papier, ne retire que 9 % de résistance en
  moyenne, presque rien en fin de shot.
- *Cible.* Pour ≈ 4,5 g/s, il faut ≈ 1,0 à 1,1 bar·s/g en fin de shot,
  comme le 26/10 à 15 h 35. Sans plafond, la pompe ne donnerait que
  ≈ 4,1 g/s à la résistance actuelle : relever `target_pressure_bar` ne
  suffirait pas.
- *Temps de contact.* Entre le démarrage de la pompe et la goutte, il y a
  **≈ 10 s quels que soient la dose et la mouture** (9,4 à 13,2 s sur
  quatre essais) : c'est le volume du circuit, de l'adaptateur et de
  l'espace libre. 45 g demandent en plus ≈ 10 s d'écoulement au débit de
  la pompe, soit ≈ 20 s de contact au mieux. C'est l'hypothèse de David
  pour l'amertume : avec 45 g, le contact reste trop long sur cette pompe.
- *Arrêt.* 3,1 g arrivent après la coupure à 3,5 g/s ; `stop_lead_g` de
  5,0 g laisse 43,7 g pour 45 g visés.

Prochain essai de David : **10 g, cible 30 g** (1:3), même mouture, sans
papier, 88 °C, `stop_lead_g` ≈ 4 g (0,9 s × 4,5 g/s). Attendus, estimés
par la loi de Darcy depuis 15 g : ≈ 0,9 à 1,1 bar·s/g en fin de shot,
pompe à 100 % sous le plafond, ≈ 4,5 g/s, goutte toujours ≈ 10 s après le
démarrage, ≈ 7 s de la goutte à l'arrêt, **≈ 17 s de pompe** au lieu de
24,5 s. Le remplissage avec 10 g a fini sur la pression en 8,25 s le 2/11
(31,6 ml) : le délai de 10 s suffit. Le 10 g du 2/11 à 13 h 56, « pas
terrible », était à la mouture du single espresso et à 1:4,4 : ce n'est
pas le même essai. Si l'amertume reste avec un écoulement court : la
température (83 à 86 °C), puis le mouillage.

### 3 novembre 2026, 13 h 57 — `261103-135738`

**10 g**, cible **30 g**, `stop_lead_g` de **4,0 g**, même mouture (six
crans plus gros que le single espresso), sans papier, 88 °C. Café
**ViCafé**, celui du single espresso ; les essais du 26 et du 27/10
étaient au Cozy Chocolate. Goût **toujours assez amer**, **moins
intéressant qu'un espresso**.

| Grandeur | Mesure | Repère turbo |
| --- | ---: | --- |
| Remplissage | 8,34 s, fini sur la pression, 31,3 ml | — |
| Pré-infusion | **sautée** : la goutte est tombée pendant le remplissage | aucune |
| Première goutte | **6,4 s** après le démarrage de la pompe, **24,1 ml**, **0,53 bar** | 0 dans le papier |
| Première goutte → arrêt | **10,5 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pompe en marche | **16,9 s** (24,5 s à 7 h 54) | < 20 s |
| Pression d'infusion | 1,7 → **2,3 bar**, pompe à 100 % | 6 bar au plus |
| Débit en tasse | **3,76 g/s** (10 → 25 g) ; débitmètre 3,65 ml/s | 4,5 à 5 g/s |
| Résistance apparente | **0,46 → 0,62 bar·s/g** | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 26,3 g à l'arrêt, **30,2 g final** | 30 g visés |
| Ratio | **1:3,0** | 1:2,5 à 1:3 |
| NTC | 89,8 → 86,0 °C pendant l'infusion ; **87,8 °C** pondérée par la tasse | 83 à 90 °C dans les recettes récentes |

Lecture :

- *Temps de contact.* −31 % de pompe en marche, comme prévu ; ratio et
  arrêt au poids justes. L'amertume reste : le contact n'en est pas la
  cause principale.
- *Mouillage.* Le mouillage d'≈ 10 s supposé à 7 h 54 ne tient pas avec
  10 g : la goutte arrive 7,5 ml plus tôt, avant la fin du remplissage et
  à 0,53 bar. De l'eau traverse la galette avant qu'elle soit mouillée et
  sous pression, signe probable d'un écoulement inégal.
- *Résistance.* Moitié de l'estimation par la loi de Darcy (0,9 à 1,1) :
  comme dans le panier 58 mm (11 → 15 g, ×2,9), la dose agit bien plus
  que linéairement. C'est le régime des 11 g du 26/10, à 2 bar.
- *Débit en tasse.* À 2 bar et pompe à 100 %, le débitmètre lit 3,7 ml/s
  comme le 26/10 à 9 h 34, où la tasse recevait 4,94 g/s ; ici 3,76 g/s.
  Le rapport tasse / débitmètre vaut 1,3 à 1,4 à pression stable (26 et
  27/10) et 0,95 à 1,2 tant que la pression monte, ce qui est le cas
  pendant tout le shot dans le panier 49 mm. *Hypothèse, non vérifiée* :
  l'eau qui manque comprime l'air de l'espace libre et tasse la galette.
  La résistance apparente, calculée sur le débit en tasse, est donc
  surestimée dans ce panier.
- *Suspects restants* pour l'amertume, temps, ratio et tasse étant dans
  les repères : le café (ViCafé, foncé, quand les essais floraux étaient
  au Cozy Chocolate), la mouture grosse sous une galette peu résistante
  (goutte précoce ; amertume plate aussi le 26/10 à 16 h 32), puis la
  température.

**Manipulations avec le panier 49 mm** (David) :

- le panier profond n'entre pas dans la fourche du moulin : il faut
  moudre dans un gobelet doseur, puis transférer ;
- la galette est au fond d'un canal étroit, sous le puck screen plaqué
  par le ressort : après l'infusion, elle est si compacte qu'elle ne sort
  pas d'un bloc et doit être grattée au doigt.

**Décision** (David). Un dernier essai à **10 g pour 30 g**, mouture
**trois crans plus fine** (trois crans plus grosse que le single
espresso), pour revenir vers la galette du 26/10 à 15 h 35 (≈ 1,1
bar·s/g, pression stable vers 5 bar). Le 2/11 à 13 h 56, 10 g à la
mouture du single espresso donnaient 1,1 à 1,4 bar·s/g. Ensuite, retour
au single espresso. Les turbo shots reprendront avec le **Cozy
Chocolate** et la **pompe à engrenages** en service.

### 3 novembre 2026, 14 h 13 — `261103-141334`

Comme à 13 h 57 (ViCafé, 10 g pour 30 g, sans papier, 88 °C), mouture
**trois crans plus fine** : trois crans plus grosse que le single
espresso. Goût **bien meilleur**, **très intéressant** : **légère
acidité**, **aucune amertume**, café **plus léger qu'un espresso**. Selon
David, on **s'éloigne de l'idée d'un turbo « soupe »**, mais c'est **un
des meilleurs turbo shots**, à garder comme référence.

| Grandeur | 13 h 57 (six crans) | **14 h 13 (trois crans)** | Repère turbo |
| --- | ---: | ---: | --- |
| Remplissage | 8,34 s, 31,3 ml | 8,06 s, 29,6 ml, fini sur la pression sans goutte | — |
| Pré-infusion | aucune dans la capture | aucune dans la capture | aucune |
| Première goutte | 6,4 s, 24,1 ml, 0,53 bar | **9,3 s**, **32,2 ml**, **0,90 bar** | 0 dans le papier |
| Première goutte → arrêt | 10,5 s | **9,8 s** | 7 à 15 s (papier) ; 11 à 14 s sur cette machine |
| Pompe en marche | 16,9 s | **19,0 s** | < 20 s |
| Pression d'infusion | 1,7 → 2,3 bar | 1,5 → **2,9 bar**, pompe à 100 % | 6 bar au plus |
| Débit en tasse, 10 → 25 g | 3,71 g/s | **3,84 g/s** ; 4,19 g/s de 15 à 25 g | 4,5 à 5 g/s |
| Résistance apparente, 10 → 25 g | 0,54 bar·s/g | **0,66 bar·s/g** | ≈ 1 à 2 (estimé depuis le papier) |
| Poids | 26,3 → 30,2 g | 26,7 → **29,8 g** | 30 g visés |
| Ratio | 1:3,0 | **1:3,0** | 1:2,5 à 1:3 |
| NTC pondérée par la tasse | 87,8 °C | **86,0 °C** | 83 à 90 °C dans les recettes récentes |

Lecture :

- *Mouillage.* La goutte tombe de nouveau après le remplissage, à
  0,90 bar : la galette se mouille avant que l'eau la traverse.
- *Résistance.* Trois crans ne font que **+22 %** (0,54 → 0,66 bar·s/g) :
  la pression plafonne à 2,9 bar, loin des ≈ 5 bar du 26/10 à 15 h 35.
  La pression monte encore pendant tout le shot.
- *Deux changements.* La tasse est 1,9 °C plus froide qu'à 13 h 57 (goutte
  plus tardive, 2,1 s de pompe en plus). Le meilleur goût peut venir de la
  mouture comme de la température ; la capture ne les sépare pas.
- *Soupe.* Dans les repères, la « soupe » se définit surtout par le
  ratio (1:4,5 à 1:6, 2 à 5 % TDS) ; 1:3 est le ratio du turbo du papier.
  Les essais proches d'une soupe étaient les 11 g à 1:4,0 et 1:4,4 du
  26/10 (Cozy Chocolate), « très légers », floraux. Pour aller vers la
  soupe, le levier est le ratio, pas la mouture.

**Décision** (David, confirmée à 13 h 57). Recette de 14 h 13 gardée
comme référence du turbo dans le panier 49 mm. Retour au single
espresso ; turbo repris avec le Cozy Chocolate et la pompe à engrenages.

### 4 novembre 2026 — retour au single espresso, `261104-094440`

Single espresso au ViCafé, même moulin que les turbo shots du panier
49 mm : **très bon**, **aucune amertume**, et surtout **aucun goût de
« carton / terre / cosse de café »**, présent dans les turbo shots. Selon
David, ce goût était **très faible** dans les turbo shots à mouture plus
serrée (mouture espresso le 26 et le 27/10, trois crans le 3/11 à
14 h 13) et marqué dans ceux à mouture grosse.

Lecture :

- *Le café est hors de cause.* Tous les turbo shots du panier 49 mm
  étaient au ViCafé, comme ce single espresso. Le suspect « café » du
  3/11 à 13 h 57 tombe.
- *La mouture grosse est le suspect principal.* Les turbo shots amers ou
  plats sont tous à mouture grosse : 16 h 32 le 26/10 (channelling vu),
  13 h 16 le 27/10, six crans le 3/11 à 7 h 54 et 13 h 57 (goutte à
  0,53 bar, avant le mouillage). Un goût sec, de carton ou de bois, est
  celui d'une extraction inégale : l'eau qui passe par les chemins faciles
  surextrait leurs parois, le reste de la galette est sous-extrait (effet
  volcan du papier).
- *Le kit 49 mm reste secondaire.* L'amertume plate existait déjà dans le
  panier 58 mm (26/10 à 16 h 32) et a survécu au retrait du papier
  (3/11). Le puck screen et le ressort ne sont pas testés séparément.

Pour la reprise : partir de **trois crans au plus** au-dessus du single
espresso, pas de six, et régler le débit par la pompe à engrenages
plutôt qu'en ouvrant le moulin.

**Décision** (David). Turbo shots **en pause** jusqu'à la pompe à
engrenages.

## Pistes

Contrainte de David : **garder la mouture du single espresso**, pour faire
les deux cafés sans toucher au moulin. La résistance de la galette ne se
règle donc qu'au puck screen, à la dose et au panier ; le tassage était
déjà ferme au premier essai. La dose a été le levier décisif : 15 g
donnent 1,10 bar·s/g, dans la plage du papier.

Depuis le 2 novembre, avec le panier 49 mm, David moud **plus gros** pour
le turbo (cinq crans, puis six) : la dose de 10 g qu'imposait la mouture du single espresso
laissait une galette trop mince sous un grand espace libre. La dose est
restée à 15 g jusqu'au 3 novembre ; à six crans, la galette résiste
encore trop pour le débit de la pompe, et 45 g allongent le contact. Le
3 novembre, David passe à **10 g pour 30 g** à la même mouture : la dose
règle à nouveau la résistance, et la cible le temps d'écoulement. Le
contact raccourcit de 31 % sans ôter l'amertume du ViCafé. Trois crans
plus fin, à 2,9 bar : légère acidité, sans amertume, un des meilleurs
turbo shots. Le 4 novembre, un single espresso au même café, sans goût
de carton ni de terre, met la mouture grosse en cause plutôt que le café.
Pause jusqu'au Cozy Chocolate et à la pompe à engrenages.

| Piste | Depuis | Lecture |
| --- | --- | --- |
| Température plus basse | 88 °C le 26/10 à 13 h 32 (91 °C à 9 h 34) ; 86 °C et 2 s de précharge prévus après l'essai à 100 % | va dans le sens de toutes les recettes récentes (83 à 90 °C). La tasse est sortie à −1,63 °C puis +0,74 °C de la consigne : 3 °C de consigne en moins n'en ont retiré que 0,63 en tasse. En simulation sur l'essai du 27/10 : ≈ −0,7 °C en tasse par seconde de précharge retirée ; chauffe coupée pendant l'infusion seule, sans effet (le remboursement la coupe déjà) ; coupée dès la pompe, −2,3 °C et une température descendante |
| Tassage normal, comme pour l'espresso | essayé le 26/10 à 13 h 32 | **sans effet** : le tassage de 9 h 34 était déjà maximal ; 0,38 bar·s/g contre 0,43. La géométrie du panier de 58 mm avec 11 g donnerait ≈ 2,2 à 2,7 bar·s/g ; l'écart reste inexpliqué |
| Puck screen | posé le 27/10, avec la pompe à 70 % | protège la galette de la douche (cratères, plus marqués avec beaucoup d'espace libre). 15 g ont tenu avec. Le 27/10, plus d'érosion, sans résistance ajoutée mesurable ; le remplissage demande 6 ml de plus, cause non identifiée |
| Puissance de pompe plus basse | 70 % le 27/10 | à faible résistance, `brew.pump_pct` fixe presque le débit : 3,78 g/s mesurés à 70 % sous 1,9 bar, 12,5 s de la goutte à l'arrêt. Avec le puck screen, l'érosion de la mouture grosse (16 h 32) a disparu ; rien ne sépare les deux |
| Ratio 1:3 | 45 g visés pour 15 g, 43,9 g final (1:2,9) le 26/10 à 15 h 35 | ≈ 0,9 s de débit arrive après le seuil : `lead_weight_g` ≈ 0,9 s × débit, soit ≈ 4 g à 4,4 g/s |
| Dose de 15 g | essayée le 26/10 à 15 h 35 | 1,10 bar·s/g, 4,85 bar, 4,4 g/s : galette du papier ; goût d'espresso long avec crema |

Le puck screen et la dose changent tous deux la résistance : changés
ensemble, rien dans la capture ne sépare leurs effets. La température se
lit à part dans la NTC, le ratio dans le poids.
