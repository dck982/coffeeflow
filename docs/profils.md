# Profils d'infusion par phases

Ce document fixe la conception décidée le 5 décembre 2026 : l'infusion suit
un profil fait de phases, chacune avec une consigne de pompe et des
conditions de fin, sur le modèle des profils du projet Gaggimate. La
régulation de pression et la régulation au débit restent les nôtres ; seul
le séquencement change. Il remplace les réglages plats actuels (remplissage,
pré-infusion, cible pression, cible débit, cible temps).

**État au 6 décembre 2026.** Les étapes 1 à 8 du plan sont faites, et la 9
hormis le flash et l'infusion de niveau 1 (voir le plan plus bas). Ce
document reste la référence de conception ; là où l'implémentation a
tranché ou dévié, le texte le dit.

## Décisions

- La machine porte **un seul profil**. La bibliothèque vit dans le dépôt,
  sous `profiles/`, un fichier par profil, versionné avec git : chaque
  changement de recette a son commit, à côté de l'entrée du journal.
- Le profil est dans **notre format** (JSON décrit plus bas). coffeetool
  convertit les profils Gaggimate vers ce format ; l'écran ne connaît pas
  le format Gaggimate.
- On change de profil avec coffeetool ; l'écran ne choisit ni n'édite un
  profil, sauf deux valeurs : le **poids cible** (accueil) et
  l'**anticipation d'arrêt** (onglet « infusion »).
- **Pas de balance, pas d'infusion.** Le mode au temps disparaît ; une purge
  de 30 s dépanne.
- La **précharge thermique** est un réglage global, hors profil.
- Le moteur de phases applique consignes et conditions sous les contraintes
  de la machine : vitesse minimale de la pompe, plafond de pompe, mesure du
  débit au Digmesa puis à la balance. Il n'ajoute aucune règle de recette :
  le plancher de pression aux 2/3 et la prise en main à 90 % de la régulation
  au débit (0.5.14) disparaissent. Un profil qui veut compacter la galette
  avant de réguler au débit le déclare par une phase en pression.
- Le débit en tasse ne sert que dans les phases `ramp` et `brew` ; le
  remplissage et la pré-infusion régulent toujours au Digmesa.
- La pression est bornée par l'**OPV**, qui s'ouvre vers 10 bar : au-delà,
  le Digmesa, en amont de la pompe, compte la recirculation. La borne est
  une constante, `OPV_LIMIT_BAR` = 10,0, partagée par le firmware et
  coffeetool, qui vérifie ainsi un profil sans interroger la machine.
- Le **moteur de phases est un crate Rust partagé** par le firmware, le
  simulateur et coffeetool. Le simulateur est en Rust et fait tourner ce
  même code ; les simulateurs Python actuels sont retirés une fois le
  simulateur Rust validé.

## Licence

Le code Gaggimate est sous CC BY-NC-SA 4.0. Rien n'en est repris : ni code,
ni texte de leur schéma. Notre lecteur se fonde sur la liste des champs d'un
profil, qui est une interface ; la sémantique retenue est décrite ici avec
nos mots.

## Le format Gaggimate, tel que coffeetool le lit

Un profil Gaggimate porte `label`, `type` (`standard` ou `pro`),
`description`, `temperature`, `dose` (facultative), `utility` et `phases`.
Une phase porte :

| Champ | Sens |
|---|---|
| `name` | nom affiché |
| `phase` | `preinfusion` ou `brew` (affichage seulement) |
| `valve` | 1 ouverte, 0 fermée (backflush) |
| `duration` | plafond de la phase, s |
| `temperature` | consigne de la phase, 0 = celle du profil |
| `pump` | entier 0–100 (pourcentage fixe), ou objet `{target, pressure, flow}` |
| `transition` | `{type, target, duration, adaptive}` |
| `targets` | conditions de fin `{type, operator, value}`, la première atteinte termine la phase |

Pompe en objet : `target` choisit la consigne (`pressure` en bar ou `flow`
en ml/s), l'autre valeur est une limite (0 : pas de limite). −1 sur l'une ou
l'autre signifie « la valeur mesurée à l'entrée dans la phase ».

Transition : courbe `instant`, `linear`, `ease-in`, `ease-out`,
`ease-in-out` ; elle se déroule sur `duration` exprimée selon `target` :
secondes (`time`), grammes (`volumetric`) ou millilitres pompés (`pumped`).
Avec `adaptive`, elle part de la mesure, sinon de la consigne précédente.

Conditions : `volumetric` (g en tasse depuis la tare), `ratio` (× dose),
`pressure` (bar), `flow` (ml/s), `pumped` (ml pompés depuis le début de la
phase) ; opérateur `gte` ou `lte`.

Chez Gaggimate, le `flow` est un débit de pompe estimé par un modèle
(pression et puissance) : ils n'ont pas de débitmètre. Notre Digmesa mesure
la même grandeur.

### Règles d'import

| Entrée | Traitement |
|---|---|
| `temperature` de phase ≠ 0 | ignorée, avertissement (une chaudière, une consigne) |
| `valve: 0` | ignorée (phase jouée vanne ouverte), avertissement |
| `utility: true` | refus |
| `pump: 0` | pompe arrêtée |
| `pump` entier ≠ 0 | refus : ce pourcentage n'a pas de sens sur notre pompe |
| condition `volumetric` à 0 | retirée (Gaggimate la lit comme absente) |
| type de condition inconnu | refus (Gaggimate l'écarte en silence ; on préfère le dire) |
| opérateur autre que `gte`/`lte` | refus |
| `type: standard` | les phases portant une condition au poids prennent la durée maximale (300 s) : chez Gaggimate, le poids y prime sur la durée |
| `description`, `id`, `favorite`, `selected`, clés `_…` | non reprises |
| aucune condition au poids ni au ratio | refus, sauf `--weight` qui ajoute « poids ≥ valeur » à la dernière phase ; `--weight` est ignoré, avec avertissement, si une condition au poids existe déjà |
| transition Gaggimate de durée 0 | retirée, avec avertissement : chez nous, 0 vaut toute la phase |
| valeur entre deux pas de notre format | arrondie au pas, avec avertissement |
| condition `ratio` sans `dose` ni `--dose` | refus |
| nom de phase de plus de 24 caractères | tronqué, avertissement |
| consigne ou limite de pression au-dessus de `OPV_LIMIT_BAR` | ramenée à 10 bar, avertissement (Pressurize d'Adaptive demande 11 bar) |
| condition `pressure` au-dessus de `OPV_LIMIT_BAR` | refus : l'OPV l'empêche de se déclencher de façon sûre |
| valeur hors des bornes de notre format | refus, avec la phase et le champ |

`--name` donne le nom local (20 caractères au plus) ; il est obligatoire si
`label` dépasse 20 caractères. `--dose`, `--basket`, `--stop-lead`
complètent ou remplacent les valeurs du fichier.

L'anticipation d'arrêt par défaut dépend du ratio, lu sur une condition
`ratio` ou sur poids cible ÷ dose : **1,0 g à partir d'un ratio de 3**,
0,5 g en dessous ou si le ratio est indéterminable.

coffeetool déduit aussi le `kind` de chaque phase (plus bas). Tous les
avertissements s'affichent ; le fichier écrit est à relire avant `load`.

## Notre format

Fichier JSON, clés en anglais comme `/config`, unités dans le nom :

```json
{
  "format": 1,
  "name": "single espresso",
  "basket": "LM1 41 mm",
  "dose_g": 7.5,
  "temperature_c": 90.0,
  "stop_lead_g": 0.5,
  "phases": [
    {
      "name": "remplissage",
      "kind": "filling",
      "pump": { "control": "flow", "flow_ml_s": 6.0 },
      "duration_s": 10,
      "exits": [{ "measure": "pressure", "op": ">=", "value": 0.8 }]
    }
  ]
}
```

| Champ | Contenu |
|---|---|
| `format` | 1 ; un autre numéro est refusé |
| `name` | 1 à 20 caractères, sans espace en tête ni en fin |
| `basket` | 0 à 24 caractères, facultatif |
| `dose_g` | 3,0 à 30,0 par 0,1, ou absent (0 dans le blob) ; obligatoire avec une condition `ratio` |
| `temperature_c` | consigne d'infusion, dans les bornes actuelles de `brew_temperature_c` |
| `stop_lead_g` | 0 à 20 par 0,5 |
| `phases` | 1 à 10 |

Phase :

| Champ | Contenu |
|---|---|
| `name` | 1 à 24 caractères |
| `kind` | `filling`, `preinfusion`, `ramp`, `brew` ; jamais décroissant d'une phase à la suivante |
| `pump.control` | `off`, `pressure` ou `flow` |
| `pump.pressure_bar` | consigne si `control` vaut `pressure`, limite si `flow` ; 0 à 10 (`OPV_LIMIT_BAR`) par 0,01, ou `"hold"` ; absente : `OPV_LIMIT_BAR` ; refusée en `off` |
| `pump.flow_ml_s` | consigne si `control` vaut `flow`, limite si `pressure` ; 0 à 15 par 0,01, ou `"hold"` ; absente : pas de limite ; refusée en `off` |
| `transition` | facultative : `{ "curve": "linear", "over": "time", "length": 2.5, "from_measured": false }` ; `curve` parmi `linear`, `ease_in`, `ease_out`, `ease_in_out` ; `over` parmi `time` (s), `weight` (g), `pumped` (ml) ; `length` 0 à 500 par 0,1 ; absente : changement immédiat |
| `duration_s` | 0,5 à 300 par 0,1 ; plafond de la phase |
| `exits` | 0 à 4 conditions `{measure, op, value}` ; `measure` parmi `weight`, `ratio`, `pressure`, `flow`, `pumped` ; `op` parmi `>=`, `<=` |

Bornes de `value` selon `measure` :

| `measure` | Bornes | Pas |
|---|---|---|
| `weight` | 0 à 200 g | 0,1 |
| `ratio` | 0 à 20 | 0,01 |
| `pressure` | 0 à 10 bar | 0,01 |
| `flow` | 0 à 15 ml/s | 0,01 |
| `pumped` | 0 à 500 ml | 0,1 |

La consigne est obligatoire pour le mode choisi (`pressure_bar` en
`pressure`, `flow_ml_s` en `flow`) ; `off` n'en a pas, et **une limite
présente en `off` est refusée aussi**. Une clé JSON inconnue, à n'importe
quel niveau, est refusée.

Le blob du profil en NVS fait **611 octets** : un en-tête de 71 octets
(version du codage en tête, `BLOB_VERSION` = 1, un autre numéro est refusé),
puis dix phases de 54 octets, vides ou non. Pression et débit y valent
`0xFFFF` pour « absent » et `0xFFFE` pour `hold` ; une dose de 0 est une dose
absente.

Le profil doit contenir au moins une condition `weight` ou `ratio`. Le
**poids cible** est la plus grande d'entre elles, en grammes (ratio × dose).

coffeetool et l'écran appliquent la même validation, dans le crate partagé
`brew` (plus bas), avec le codage binaire et `OPV_LIMIT_BAR`.

## Déduction du `kind`

| Étape | Règle |
|---|---|
| 1 | `filling` : les phases du début jusqu'à la première qui porte une condition `pressure >=`, incluse ; sans une telle condition, la première phase seule |
| 2 | `ramp` : la première phase suivante dont la pression **explicite** (consigne en pression, ou limite explicite en débit) atteint 6 bar ou plus ; si c'est la dernière phase, elle est `brew`. Une limite absente (10 bar par défaut) ne compte pas |
| 3 | `preinfusion` : les phases entre 1 et 2 |
| 4 | `brew` : les phases après 2 |
| 5 | sans phase à 6 bar : après 1, les phases marquées `brew` chez Gaggimate sont `brew`, les autres `preinfusion` |
| 6 | une fois `brew`, une phase reste `brew` : le `kind` ne décroît jamais |

Sur les profils téléchargés :

| Profil | filling | preinfusion | ramp | brew |
|---|---|---|---|---|
| Classic | Stabilize, Fill Headspace | Start Saturate, Stabilize Saturate | Extraction Start | Stabilize Extraction, Extraction |
| Adaptive v3 | Prefill, Fill | Compressing, Dripping | Pressurize | Extraction |
| Dark & Steady | Stabilize, Fill | Saturate 3 bar | Ramp to 9 bar | Decline 9-6 bar |
| Cremina | preinfusion start, preinfusion | soak | ramp | ramp-down |

Le `kind` ne change pas la régulation : il sert à la frise, au résumé du tir
et à `cycle_state`.

## Moteur de phases

### Cycle

1. **Pré-chauffe** (réglage global `brew_preheat_time_s`, pompe arrêtée),
   comme aujourd'hui ; le temps du tir et la tare partent à sa fin.
2. Les phases du profil, dans l'ordre. Une phase finit à sa première
   condition atteinte ou à `duration_s`. Plusieurs phases peuvent finir au
   même pas : on enchaîne dans le même pas (Adaptive porte « poids ≥ 36 » dans
   chaque phase ; l'atteindre traverse toutes les phases restantes).
3. Fin de pompe : fin de la dernière phase, **poids ≥ poids cible −
   anticipation** (quelle que soit la phase), arrêt manuel, balance perdue
   ou poids en recul de 5 g (inchangés).
4. **Dernières gouttes**, puis résumé, comme aujourd'hui.

Démarrage refusé sans balance présente ; la ligne rouge de l'accueil dit
« balance absente ».

### Mesures

| Mesure | Source |
|---|---|
| `weight` | poids depuis la tare de départ (fin de pré-chauffe) |
| `ratio` | `weight` ÷ `dose_g` |
| `pressure` | capteur ; une condition sur la pression est remplie quand elle est **tenue 150 ms** (deux mesures consécutives, comme le remplissage actuel) ; capteur invalide : condition non remplie |
| `flow` | phases `filling` et `preinfusion` : **Digmesa**, toujours ; phases `ramp` et `brew` : **débit en tasse estimé** (filtre actuel : balance sur 1,5 s plus variations du Digmesa, corrigé de la compliance) dès que le poids atteint 0,3 g et que l'estimation est calculable, Digmesa avant |
| `pumped` | volume Digmesa depuis le début de la phase |

La même mesure de débit sert aux conditions et à la régulation. Sous
pression, la fuite interne de la pompe fait dériver le Digmesa avant la
goutte : c'est accepté. Une goutte tombée pendant un remplissage rapide
(8 ml/s, mouture grossière) ne fait donc pas viser 8 g/s en tasse.

Pendant la première seconde du cycle, les conditions `pressure >=` ne sont
pas évaluées : la pression au repos, jusqu'à 1,44 bar, retombe pendant ce
temps (garde actuelle du remplissage). La garde ne vaut que pour `>=` : une
condition `<=` est évaluée tout de suite.

Cas sans mesure :

- **capteur de pression invalide** : les boucles de pression se mettent au
  plancher de pompe, les conditions de pression ne sont pas remplies et le
  débit en tasse n'est pas calculable (le Digmesa reste la mesure de débit) ;
- **poids absent** : les conditions `weight` et `ratio` ne sont pas remplies.

À chaque pas, le **poids cible − anticipation est testé avant les
conditions de la phase** : un tir qui l'atteint s'arrête sans évaluer le
reste.

### Consignes et transitions

À l'entrée d'une phase, la consigne active part de :

- la mesure de la grandeur active si `from_measured` ;
- sinon la consigne active de la phase précédente au moment du changement,
  rampe en cours comprise, si elle était du même mode ;
- sinon la mesure (changement de mode, ou première phase).

Elle rejoint la valeur de la phase selon `curve`, avec t = avancement de 0 à
1 : `linear` t, `ease_in` t², `ease_out` 1 − (1 − t)², `ease_in_out` 2t²
avant 0,5 et 1 − 2(1 − t)² après. L'avancement se mesure en secondes, en
grammes gagnés ou en millilitres pompés depuis l'entrée selon `over`. Un
`length` de 0 vaut la durée de la phase (`time`), la condition au poids moins
le poids d'entrée (`weight`) ou la condition `pumped` (`pumped`) ; sans
condition correspondante, la consigne change immédiatement.

La limite ne suit pas de rampe. `"hold"` vaut la mesure à l'entrée.

### Régulation

La commande de pompe est le **minimum** de deux boucles : celle de la
consigne et celle de la limite. Si une limite de débit manque, sa boucle se tait ; une limite de pression
absente vaut `OPV_LIMIT_BAR`.
L'intégrale de la boucle non retenue suit la commande appliquée, pour
qu'elle reprenne sans à-coup. À 0,01 % près, les deux boucles sont à égalité
et la boucle de consigne garde la main : sans cette marge, les arrondis du
suivi faisaient basculer l'étiquette (`cup_flow` 1,2 s sur une infusion à
9 bar le 6/12, à commande égale). **Point ouvert, à confirmer au niveau 1 :**
l'implémentation garde l'intégrale de la boucle de **limite de pression** au
moins au plancher de pompe, au lieu de la faire suivre sans condition la
commande appliquée. La limite se retient alors dans une bande de
(commande − plancher) / Kp sous elle : au-delà, la bande proportionnelle
ramène la pompe vers le plancher plutôt que de la laisser à la commande de
l'autre boucle. Sur le modèle simple, la version actuelle et la variante
« intégrale = commande appliquée » donnent :

| Cas | Version actuelle | Variante |
|---|---|---|
| Pic de pré-infusion (limite 2,75 bar) | 2,77 bar | 2,65 bar |
| Montée vers 8 bar | 4,85 s (bornée par le plafond de pompe et la rampe) | identique |
| Remplissage à 4,5 ml/s sous une galette qui monte à 7 bar | 7 bar tenu, pompe à 40 % | freinée à 35–37 % |

Le niveau 1 dira laquelle des deux vaut mieux sur une vraie galette.

| Boucle | Mise en œuvre |
|---|---|
| Pression | PI de 6 %/bar et 4,5 %/bar·s, terme dérivé (0,75 %/(bar/s)) sur la mesure à l'entrée d'une phase dont la pression visée dépasse la mesure de plus de 1 bar, jusqu'au premier sommet |
| Débit, Digmesa | anticipation 1 % par 0,112 ml/s (débit mesuré sous faible charge le 4/12), plus 0,4 ml/s par bar mesuré pour la fuite interne (0,39 à 0,41 ml/s par bar aux plateaux de 9 bar de la MPB015), Kp 3 %/(ml/s), intégrale de 1 s bornée à ± 30 % ; le débit mesuré est ignoré pendant la première seconde où la pompe démarre depuis l'arrêt et pendant la première seconde de chaque phase (retard du Digmesa). Changé le 6/12 après la première infusion : avec 2 s, sans fuite et sans attente à l'entrée de phase, la pré-infusion partait à 19 % et tenait 2,2 ml/s pour 2,8 |
| Débit, en tasse | la cascade actuelle : elle déplace la consigne du PI de pression entre 0 et la limite de pression de la phase ; au passage du Digmesa à la tasse, la consigne part de la pression mesurée |

Contraintes de la machine, qui passent avant le profil :

- **Plancher de pompe** `MINIMUM_BREW_PUMP_PCT` (15 %) : une commande plus
  basse est ramenée au plancher. Seules `off` et une consigne de débit nulle
  arrêtent la pompe. Une phase qui demande une pression très basse
  (« Dripping » d'Adaptive, 0,1 bar) se tient donc à la pression que donne
  le plancher.
- **Plafond de pompe** (réglage global, 60 % par défaut, `brew.pump_max_pct`
  dans `/config`, 15 à 100 par 5) : au-delà, la pression monte à ≈ 25 bar/s et aucun réglage
  ne retient le pic sous 14 bar. Une consigne de débit au-dessus du plafond
  (≈ 9 ml/s à vide) sature, avec un avertissement à l'import.
- La rampe de démarrage en pourcentage (pas de 5 % sur 2,5 s) et la prise en
  main du PI aux 2/3 de la consigne disparaissent : nos profils les déclarent
  par une phase `ramp` en débit, limitée en pression (plus bas).

## Nos deux profils convertis

La conversion reproduit les débits **mesurés**, pas les pourcentages : sur
la dernière infusion du journal (4/12, après 14 h 15), le remplissage à 40 %
débitait 4,48 ml/s sous moins de 1 bar, soit 0,112 ml/s par %, loin des
0,15 ml/s par % à vide (fuite interne et vitesse perdue). La pré-infusion à
25 % (≈ 2,8 ml/s au départ) montait d'elle-même à 2,74 bar en 6 s
(10,4 ml) : elle devient 2,8 ml/s limités à 2,75 bar. La montée en
pourcentage devient une rampe de débit vers 9 ml/s, que le plafond de pompe
de 60 % borne comme aujourd'hui, limitée à la pression d'infusion ; elle
finit à consigne − 1 bar, là où le résumé coupait déjà montée et infusion.

`profiles/single-espresso.json` :

| Phase | kind | Pompe | Transition | Fin |
|---|---|---|---|---|
| remplissage | filling | débit 4,5 ml/s | — | pression ≥ 0,8 bar · 10 s |
| pré-infusion | preinfusion | débit 2,8 ml/s, ≤ 2,75 bar | — | 6 s |
| montée | ramp | débit 9,0 ml/s, ≤ 9,0 bar | linéaire, 2,5 s | pression ≥ 8,0 bar · 15 s |
| infusion | brew | pression 9,0 bar, ≤ 9,0 ml/s | — | poids ≥ 20 g · 60 s |

Dose 7,5 g, panier « LM1 41 mm », 90 °C, anticipation 0,5 g.

**La pré-infusion convertie ne reproduit pas tout à fait celle d'avant**
(estimé sur l'infusion du 6/12 à 9 h 28). À 25 % fixes, le débit baissait
à mesure que la pression montait : 1,76 ml/s en moyenne sur 6,15 s,
10,8 ml, 2,94 bar à la fin. Tenus à 2,8 ml/s, et au même rapport
volume–pression (2,75 bar après 10,4 ml de pré-infusion), les 2,75 bar
sont atteints vers 3,7 s ; la phase finit ensuite ≈ 2 s sous la limite, plus
longtemps sous pression qu'avant. La limite elle-même n'aurait presque
rien retiré le 6/12 : la pression ne l'a dépassée que la dernière
demi-seconde. La goutte tombe donc pendant la pré-infusion, au moins aussi
tôt qu'avant, mais le volume peut sortir de la plage de 9 à 13 ml du
niveau 1. Pour retrouver le débit moyen d'avant, la consigne serait plutôt
vers 1,8 ml/s ; sinon, la plage de volume s'élargit. Le journal lie
mouillage complet et faible perte de résistance (6/12 à 9 h 28) : la
pré-infusion n'est pas un détail de conversion.

`profiles/turbo-shot.json` :

| Phase | kind | Pompe | Transition | Fin |
|---|---|---|---|---|
| remplissage | filling | débit 4,5 ml/s | — | pression ≥ 0,8 bar · 10 s |
| pré-infusion | preinfusion | débit 2,8 ml/s, ≤ 2,75 bar | — | poids ≥ 3 g · 4 s |
| montée | ramp | débit 9,0 ml/s, ≤ 6,0 bar | linéaire, 2,5 s | pression ≥ 5,0 bar · 15 s |
| infusion | brew | pression 6,0 bar, ≤ 9,0 ml/s | — | poids ≥ 30 g · 60 s |

Dose 10 g, panier « 58mm to 49mm step down », 88 °C, anticipation 4,0 g.

La fin de pré-infusion du turbo passe de « goutte de 0,1 g depuis le début de
la pré-infusion » à « 3 g en tasse », la valeur des profils Gaggimate ; avec
le plafond de 4 s, c'est presque toujours l'échéance qui finit la phase.

## Validation

**Niveau 1, infusion réelle.** Single espresso converti, chargé par
`profile load`, dans les conditions du journal du 4/12 (MPB015, ViCafé,
Philos 27, 7,5 g, puck screen). L'infusion doit tomber dans les plages
mesurées sur les infusions précédentes au même réglage :

| Point | Plage |
|---|---|
| Remplissage | fin entre 0,8 et 0,95 bar, 4,3 à 4,6 ml/s, 25 à 35 ml |
| Pré-infusion | 6 s à l'échéance, 9 à 13 ml, fin entre 2 et 2,8 bar |
| Montée | 8 bar entre +2,5 et +4 s après la fin de la pré-infusion ; pic sous 9,5 bar |
| Régulation | 9,0 ± 0,1 bar, pompe entre 41 et 48 % |
| Arrêt | 19,5 à 19,8 g à l'arrêt, 20,4 à 21,4 g au final ; 18 g entre 15 et 19 s |

La résistance et le goût dépendent de la galette : ils se lisent comme
d'habitude, sans servir de critère au moteur. Une infusion hors plage sur
un point de la machine (remplissage, pré-infusion, montée, régulation)
arrête la suite et se corrige d'abord dans le profil (débits, limites),
ensuite dans le moteur.

Avant ce flash (le moteur est écrit et testé ; le flash et l'infusion de
niveau 1 restent à faire), les tests du moteur rejouent le profil sur un modèle
simple (pompe à 0,112 ml/s par %, galette résistive) et vérifient l'ordre
des phases, les commandes de pompe aux bornes et la sortie de chaque
condition. La boucle de débit Digmesa démarre sur l'anticipation (1 % par
0,112 ml/s, plus la fuite sous pression) : sur un débit déjà calé, elle
reproduit la commande en pourcentage d'avant. Dans le modèle simple, le
Digmesa compte le débit net de la pompe, fuite interne déduite, comme sur
les plateaux mesurés.

**Niveau 2, simulateur Rust.** Il fait tourner le crate `brew` sur le modèle
de pompe et de galette des simulateurs Python, porté en Rust et calé sur
les captures. Il sert aux profils Gaggimate (rampes, phases au débit en
tasse, déclins), aux gains de la boucle Digmesa (remplissage tenu à
±0,3 ml/s après 1 s, rampe sans dépasser la limite de plus de 0,3 bar), et
redonne, sur les douze infusions MPB015, les critères des gains actuels :
pic sous 9,55 bar, plateau entre 8,9 et 9,2 bar.

## Points à vérifier lors de la première infusion

Firmware 1.1.0, single espresso, conditions du niveau 1. Les plages sont
celles du niveau 1 ; ce qui suit dit où les lire, et ajoute ce que le
moteur et la migration doivent montrer. Les champs cités sont ceux de la
capture v4 (`regulation`, `pump_pct_commanded`, `phase_index`…) et du
rapport `describe_hf_capture.py`.

### Avant l'infusion

| Point | Attendu |
|---|---|
| Version | bandeau `v1.1.0` ; la télémétrie donne 1.1.0 pour l'écran et les capteurs |
| Migration | `/config` a gardé la précharge et le plafond de pompe (`brew.pump_max_pct` = 60) ; `profile diff profiles/single-espresso.json` dit que la machine porte le fichier, avant même `profile load` (le profil migré est le même) |
| Accueil | pastille « single espresso », « 20,0 g » en grand, ligne `7,5 g → 20 g · LM1 41 mm · 90 °C` ; balance éteinte : « infuser » grisé, « balance absente » en rouge |
| Page du profil | quatre lignes : `4,5 ml/s` / `≥ 0,8 bar · 10 s`, `2,8 ml/s · ≤ 2,75 bar` / `6 s`, `9 ml/s · ≤ 9,0 bar → en 2,5 s` / `≥ 8,0 bar · 15 s`, `9,0 bar · ≤ 9 ml/s` / `≥ 20 g · 60 s` |
| Réglages | onglet « infusion » : précharge inchangée, anticipation 0,5 g, plafond 60 % |
| Chauffe | consigne de repos 90 °C (celle du profil), infusion directe disponible à température |

### Pendant l'infusion

| Phase | Titre et régulation | À relever |
|---|---|---|
| Pré-chauffe | « pré-chauffe », pompe arrêtée | durée = précharge globale ; tare à la fin |
| Remplissage | « remplissage », `pump_flow` | commande ≈ 40 % d'emblée (anticipation), sans correction la première seconde ; débit Digmesa 4,3 à 4,6 ml/s ; fin à ≥ 0,8 bar tenu 150 ms, jamais pendant la première seconde |
| Pré-infusion | « pré-infusion », `pump_flow` puis `pressure_limit` | commande ≈ 25 % au départ ; **pression à laquelle `pressure_limit` prend la main** et pic (≤ 2,75 + 0,3 bar) ; volume, comparé aux 9 à 13 ml (à 2,8 ml/s tenus, il peut dépasser : voir « Nos deux profils convertis ») |
| Montée | « montée », `pump_flow` puis `pressure_limit` | **commande de pompe pendant la montée** : elle doit rester au plafond de 60 % jusque vers 7 bar ; 8 bar entre +2,5 et +4 s après la pré-infusion ; pic sous 9,5 bar |
| Infusion | « infusion », `pressure` tout du long | 9,0 ± 0,1 bar, pompe entre 41 et 48 % ; la limite de 9 ml/s (lue en g/s dans la tasse) ne doit jamais prendre la main |
| Arrêt | « dernières gouttes » | arrêt au poids cible moins l’anticipation (19,5 g), pas à l’échéance de 60 s ; final 20,4 à 21,4 g |

Deux points du tableau tranchent le point ouvert du suivi de l'intégrale
de la limite (section « Régulation ») : la limite freine la pompe dans une
bande de (commande − 15 %) ÷ 6 %/bar sous sa valeur, soit jusqu'à 7,5 bar
sous les 9 bar de la montée à 60 %. Si la commande quitte le plafond bien
avant 7 bar et que les 8 bar arrivent après +4 s, la bande ralentit la
montée : passer à « intégrale = commande appliquée ». Si la pré-infusion
dépasse 2,75 bar de plus de 0,3 bar, c'est l'inverse.

### Après l'infusion

| Point | Attendu |
|---|---|
| Frise et résumé | segments remplissage, pré-infusion, montée, infusion, gouttes ; temps d'infusion compté depuis le début de la phase « infusion », ≈ 0,2 s plus court qu'avec l'ancienne définition (confirmation de pression) ; plateau vers 9,0 bar |
| Capture | schéma `coffeeflow.hf_capture.v4`, profil complet dans l'en-tête ; `phase_index` 0 à 3 pendant les phases, null en pré-chauffe et en gouttes |
| Rapport | `describe_hf_capture.py` : fins de phase `pressure >= 0.8`, `durée 6.0 s`, `pressure >= 8`, `weight >= 20 (anticipation)` ; les autres lignes restent comparables aux rapports d'avant |
| Chauffe | pas d'écart à la consigne plus grand qu'aux infusions du 4 au 6/12 |
| Outils | `coffeetool tds` et `capture convert` lisent la capture v4 |

Un point hors plage sur la machine arrête la suite (section
« Validation ») ; noter dans le journal la valeur et la phase.

## Stockage et transport

- **NVS** : schéma 15. Le blob garde les réglages globaux et un profil codé
  en binaire à taille fixe : nombres entiers au pas du format (0,01 bar,
  0,01 ml/s, 0,1 g, 0,1 s, 0,1 ml, 0,01 de ratio), textes sur 32 octets.
  Le blob du profil fait 611 octets (71 d'en-tête, dix phases de 54), deux
  fois avec les copies A/B.
- **Migration** depuis le schéma 14 : les réglages globaux sont repris
  (précharge et plafond de pompe pris du profil actif) ; le profil devient
  single espresso, embarqué dans le firmware, jusqu'au prochain `load`.
- **HTTP** : `GET /profile` rend le profil dans notre format ; `PUT
  /profile` le remplace, tout ou rien, refusé pendant un cycle. Le corps
  reste sous `MAX_BODY`, **portée à 8 192 o** : un profil plein (10 phases, 4
conditions et une transition chacune) fait environ 4,2 Ko en JSON compact,
Classic converti environ 1,5 Ko.
  `/config` perd les profils et les champs qui passent au profil ;
  `brew.pump_pct` devient `brew.pump_max_pct` (15 à 100 par 5).
- Les arrondis au pas du codage font qu'un profil relu peut différer du
  fichier au dernier chiffre ; `profile diff` compare aux pas près.

## coffeetool

| Commande | Effet |
|---|---|
| `profile import <gaggimate.json> --name … [--dose] [--basket] [--stop-lead] [--weight]` | convertit, affiche les avertissements, écrit `profiles/<nom>.json` (refuse d'écraser sans `--force`) |
| `profile check <fichier>` | valide sans rien envoyer |
| `profile load <fichier>` | valide, envoie, relit et compare |
| `profile export [fichier]` | écrit le profil de la machine (sortie standard par défaut) |
| `profile diff <fichier>` | dit si la machine porte ce fichier ; sinon, les champs qui diffèrent |

Les commandes actuelles `list`, `add`, `rename`, `set`, `rm`, `use`
disparaissent. Le poids cible et l'anticipation réglés à l'écran changent le
profil de la machine, pas le fichier : `profile diff` les montre, `profile
export` les ramène dans le dépôt.

## Écran

### Accueil

- La pastille porte le nom du profil ; un appui ouvre la **page du
  profil** (lecture seule, page 9 du présentateur ; le geste 26, ancien
  écran de choix, ouvre désormais cette page).
- En grand, le **poids cible**, avec « − » et « + » (0,5 g, 10 à 100 g) et le
  pavé. Changer le poids cible remplace chaque condition égale à l'ancien
  poids cible (`weight` : la nouvelle valeur ; `ratio` : nouvelle valeur ÷
  dose) ; les autres conditions au poids (3 g de goutte, 4,4 g de Classic)
  ne bougent pas.
- Ligne de recette : `7,5 g → 20 g · LM1 41 mm · 90 °C`.
- « infuser · 20 g » est grisé sans balance, raison « balance absente ».

### Page du profil

En-tête avec le nom et retour ; une ligne de 32 px par phase (dix au plus) :
pastille de la couleur du `kind`, nom, consigne (`9,0 bar · ≤ 9 ml/s`,
`2,8 ml/s · ≤ 2,75 bar`, `pompe arrêtée`, avec `→ en 2,5 s` s'il y a une
transition), conditions de fin (`≥ 0,8 bar · 10 s`). Rappel en pied de page :
« modifier : coffeetool profile ».

### Infusion

- Titre : le **nom de la phase du profil** en cours ; « pré-chauffe »,
  « dernières gouttes », « écoulement », « terminé » hors profil.
- Frise : un segment par suite de phases de même `kind`, aux couleurs
  actuelles (remplissage, pré-infusion, montée, infusion), plus pré-chauffe
  et gouttes. Une suite de phases n'a qu'un segment, quel que soit leur
  nombre.
- Résumé : le **temps d'infusion** court du début de la première phase
  `brew` (à défaut `ramp`) à l'arrêt de la pompe ; le **plateau** commence
  2 s après le début de la première phase `brew` et finit au dernier
  échantillon d'infusion. Sur nos profils convertis, c'est la définition
  actuelle (consigne − 1 bar).

### Réglages

- Onglet 1, **infusion** : précharge chauffe, anticipation d'arrêt (du
  profil), plafond de pompe.
- Onglet 2, **machine** : inchangé.

Les onglets cibles, remplissage et pré-infusion, pompes disparaissent.

## Capture, télémétrie, outils

- L'en-tête de la capture HF (`hf_capture.v4`) embarque le profil complet
  dans notre format, tel que le rend `GET /profile` ; chaque échantillon
  porte `phase_index` (`null` hors phases : pré-chauffe, gouttes, purge) et
  `flow_setpoint_ml_s`, et son `mode` peut valoir `ramp`. `describe_hf_capture.py` en
  tire segments, temps d'infusion et plateau, et garde l'ancienne logique
  pour les captures antérieures.
- `cycle_state` garde ses valeurs (`filling`, `preinfusion`, `brew` pour
  `ramp` et `brew`) ; s'ajoutent `phase_index` et `phase_name`.
- `StopReason::TargetTime` disparaît ; le numéro 1 reste réservé.
- Mis à jour le 6 décembre 2026 : `ui.md`, `ecran-infusion.md`,
  `flowcontrol.md` (fin des seuils 0.5.14), `methode-infusion.md` (la ligne
  « Attendu » du journal cite le fichier de profil et son commit).
- **Chauffe** : la pause de chauffe vaut pour toute phase sans impulsion du
  Digmesa depuis 500 ms, pompe arrêtée comprise ; le plafond de 90 % du début
  de remplissage ne s'applique pas à une phase pompe arrêtée.

## Plan d'implémentation

Relevé du code au 5 décembre 2026. Chaque étape se teste seule et fait un
ou plusieurs commits ; la carte capteurs et le protocole CAN ne changent
pas, seul l'écran est reflashé.

### Ce que touche le changement

| Zone | Fichiers | Couplage actuel |
|---|---|---|
| Moteur | `screen-core/src/machine.rs` | états `Filling`, `Preinfusion`, `Brew` ; `Config` plat (cible temps, remplissage, pré-infusion, cible pression, cible débit, `brew_pump_pct`) ; rampe en %, PI, cascade au débit avec plancher et activation ; `drop_weight_g` |
| Cœur | `screen-core/src/core.rs` | `tick_machine`, `machine_input`, démarrage (`Action::StartBrew`, sans refus balance), `config_field_arg` (identifiants des champs plats), `begin_hf_capture` (`shot_builder.reset(target_pressure_bar, …)`), `tick_thermal` (mode de chauffe selon `CycleState`, consigne `brew_temperature_c`, pause de pré-infusion) |
| Configuration | `screen-core/src/config.rs`, `config_json.rs` | schéma 14 : quatre enregistrements de profil de taille fixe, `active_profile`, `select_profile`, champs plats = profil actif, migrations 1 à 14 |
| HTTP | `screen-core/src/http.rs`, `screen/src/network.rs`, `screen/src/service.rs` | `/config` porte les profils ; table des routes ; télémétrie `brew.state`, `brew.weight_goal`, `heating.target_c` |
| Résumé | `screen-core/src/shot_summary.rs` | six segments fixes ; montée et infusion coupées à `target_pressure_bar − 1` |
| Capture | `screen-core/src/hf_capture.rs` | schéma `hf_capture.v3` ; en-tête `profile` (format actuel) ; échantillon : `mode`, `regulation`, `pressure_setpoint_bar`, `cup_flow_centi_g_s` |
| État | `screen-core/src/snapshot.rs` | `CycleState`, `cycle_weight_goal` |
| Chauffe | `screen-core/src/thermal.rs`, `brew_heating.rs` | `Mode::Brew` (remplissage, pré-infusion) et `Mode::Infusion` |
| Guide | `screen/src/ui/presenter.rs` (`hint_text`, `guided_target`) | `brew_temperature_c` |
| Interface | `screen/src/ui/presenter.rs`, `screen/ui/app.slint` | accueil (cible poids ou temps), écran de choix 26, `recipe`, onglets `EDITS`/`NAMES`/`UNITS` (15 réglages), choix des critères de pré-infusion, frise (`Segment`, teintes 0 à 5), `refusal_text` |
| Simulateur d'écran | `screen-sim/src/main.rs`, `rig.rs` | trois profils de démonstration |
| coffeetool | `coffeetool/src/profile.rs`, `main.rs` | `list/add/rename/set/rm/use` sur `/config` ; `tds` lit `/profile/dose_g` dans la capture |
| Analyse | `firmware/analysis/describe_hf_capture.py`, `plot_hf_capture.py`, `simulate_flow_control.py`, `simulate_brew_pressure.py`, `replay_brew_pi.py` | schémas v1 à v3 ; `profile.brew.target_pressure_bar` ; seuil consigne − 1 bar ; les simulateurs sont des **portages Python** de `machine.rs` |
| Tests | `screen-core/tests/` (`machine.rs`, `profiles.rs`, `config.rs`, `http.rs`, `golden_json.rs`, `core_logic.rs`, `common/mod.rs`, `vectors/`) | réglages plats partout |

### Étapes

*Faites : 1 à 8, et 9 hormis le flash et l'infusion de niveau 1 ; 10 et 11
restent à faire. Le plan est gardé tel quel.*

**1. Crate `brew`** (faite) — nouveau crate `firmware/rust/brew`, sans `std`
(`libm`, serde en option), partagé par l'écran, coffeetool et le
simulateur. Cette étape y met le format : types (`Profile`, `Phase`, `Pump`,
`Transition`, `Exit`, `Kind`), bornes, `OPV_LIMIT_BAR`, validation (une
fonction qui rend le champ fautif), codage binaire à pas fixe et taille
fixe, dérive serde sous la fonction `serde`. Le profil par défaut (single
espresso) y est une constante. Tests : aller-retour binaire et JSON, chaque
borne, ordre des `kind`, poids cible, profil plein de 10 phases et
4 conditions.

**2. Profils du dépôt et `import`/`check`** (faite) — `coffeetool/src/profile.rs`
réécrit, hors ligne, sur le crate `brew`. Lecture Gaggimate, règles
d'import, déduction du `kind`, anticipation par défaut, avertissements,
écriture de `profiles/<nom>.json`. Écrire à la main
`profiles/single-espresso.json` et `profiles/turbo-shot.json`. Les tests
utilisent des profils Gaggimate écrits pour l'occasion : les fichiers
téléchargés ne sont pas versionnés (licence de leurs auteurs inconnue).

**3. Moteur de phases** (faite) — `brew/src/engine.rs`. Il reprend de `machine.rs`
le PI de pression, l'estimation du débit en tasse et la cascade, et ajoute :
enchaînement et conditions (confirmation de pression, garde d'une seconde),
transitions, `hold`, boucle de débit Digmesa, sélection du minimum et suivi
de l'intégrale, choix de la mesure de débit par `kind`, plancher et plafond
de pompe (paramètres du moteur), fin au poids cible − anticipation. Entrées
et sorties sont des valeurs simples (temps, mesures, commande) : le moteur
ne connaît ni le bus ni la configuration de l'écran. `screen-core/src/machine.rs`
garde `Idle`, `ThermalPreheat`, `Finished`, `Purge` et délègue les phases au
moteur ; il perd la rampe en %, l'activation aux 2/3, le plancher et
l'activation de la cascade, `drop_weight_g` (et `ScaleCell::drop_weight_g`
s'il ne sert plus). `StopReason::PhasesDone` prend le numéro 7 ;
`Regulation` devient `off`, `pressure`, `pressure_limit`, `pump_flow`,
`pump_flow_limit`, `cup_flow`. Tests dans `brew` sur le modèle simple de la
section « Validation » : un cas par mode, par condition, par courbe,
plusieurs phases finies dans un pas, contraintes de pompe ; `tests/machine.rs`
de l'écran réduit à la pré-chauffe, la purge et l'arrêt.

**4. Configuration et HTTP** (faite) — schéma 15 dans `config.rs` : réglages globaux
(`heating_enabled`, `brew_preheat_time_s`, `brew_pump_max_pct`, purge, ui,
scace) et un profil binaire ; disparition de `active_profile`,
`profile_count`, `select_profile`, `take_settings`/`give_settings`. Migration
1–14 → 15 par le chemin actuel puis conversion (précharge et plafond pris du
profil actif). `config_json.rs` : `/config` réduit ; `GET/PUT /profile`
(route dans `network.rs`, opérations dans `service.rs`, gestionnaires dans
`http.rs`). Actions du cœur `SetTargetWeight` et `SetStopLead`, qui
réécrivent le profil stocké. Refus de démarrage `ActionStatus::NoScale`
(`"no_scale"`). `config_field_arg` : nouveaux identifiants, anciens
réservés. Tests : `profiles.rs` remplacé, `config.rs` (migration depuis 14),
`http.rs`, `golden_json.rs`.

**5. Résumé, capture, état, chauffe** (faite) — `ShotSampleMode` et
`hf_capture::SampleMode` gagnent `ramp` ; segments par `kind` ;
`ShotSummaryBuilder::reset` ne prend plus de pression cible ; temps
d'infusion et plateau au début de la première phase `brew`. Capture
`hf_capture.v4` : en-tête `profile` dans notre format (la clé `dose_g`
reste au premier niveau pour `coffeetool tds`), échantillon `phase_index`.
`Snapshot` : `phase_index`, `phase_name` ; télémétrie `brew.phase_index`,
`brew.phase_name`, `heating.target_c` du profil. `tick_thermal` : mode de
chauffe par `kind` (`filling`, `preinfusion` → `Brew` ; `ramp`, `brew` →
`Infusion`), pause étendue à toute phase sans impulsion récente.

**6. Interface** (faite) — `presenter.rs` et `app.slint` : accueil (poids cible par
`SetTargetWeight`, ligne de recette, refus « balance absente »), page du
profil (nouvel écran, remplace l'écran 26), titre de phase, frise par
`kind`, onglets « infusion » et « machine », retrait du choix des critères
de pré-infusion ; guide sur la température du profil. `screen-sim` : un
profil de démonstration.

**7. coffeetool `load`, `export`, `diff`** (faite) — sur `/profile` ; retrait de
`list/add/rename/set/rm/use` ; `config restore` refuse les fichiers du
schéma 14 (message explicite).

**8. Analyse** (faite) — `describe_hf_capture.py` et `plot_hf_capture.py` lisent
v4 (segments et plateau par `kind`, consigne lue dans le profil) et gardent
v1 à v3 ; tests `uv run --with pytest`. Nécessaire au niveau 1 : la
comparaison se fait avec le rapport habituel.

**9. Livraison et niveau 1** (docs faites ; flash et infusion à faire) — mise à jour de `ui.md`, `ecran-infusion.md`,
`flowcontrol.md`, `methode-infusion.md` ; version de l'écran dans
`protocol/version.rs` ; image à flasher livrée, David flashe ;
`profile load profiles/single-espresso.json`, puis infusion jugée sur les
plages du niveau 1.

**10. Simulateur Rust (niveau 2)** (à faire) — nouveau crate hôte
`firmware/rust/brew-sim` : modèle de pompe MPB015 (vitesse par %, vitesse
perdue par bar, fuite interne, retard de commande), galette lue dans les
captures, Digmesa quantifié à 0,4 ml et balance retardée, comme les
simulateurs Python ; le moteur est le crate `brew` lui-même. Commande
`brew-sim <profil.json> [captures…]` : métriques par infusion et tracé.
Calage : redonner les métriques des simulateurs Python sur les douze
infusions MPB015 avec le moteur actuel, puis passer au moteur de phases.
`simulate_brew_pressure.py`, `simulate_flow_control.py` et
`replay_brew_pi.py` sont alors retirés ; `simulate_boiler.py` reste (la
chauffe n'est pas dans le moteur). Plus tard, coffeetool peut appeler ce
crate (`profile simulate`) pour prévoir un profil avant de le charger.

**11. Profils Gaggimate** — import d'un premier profil (Classic ou Dark &
Steady), passage au simulateur, puis essai réel.

### Conversion de capture (indépendante)

`coffeetool capture convert [--format decent] <capture.json> [-o <sortie>]`
convertit une capture HF en fichier Decent JSON, le format le plus complet
que lit visualizer.coffee (phases, eau pompée, recette). `decent` est le
seul format, et la valeur par défaut. La commande ne fait qu'écrire un
fichier : l'envoi, où et quand, reste à David. Elle ne dépend pas du moteur
de phases et se fait dès maintenant, sur les captures v3.

- **Entrée** : une capture `coffeeflow.hf_capture.v3` (puis v4) d'origine
  `brew` ; autre schéma ou autre origine : refus, avec la raison.
- **Sortie** : par défaut à côté de l'entrée, `<nom>.decent.json` ; refus
  d'écraser sans `--force`.
- **Temps** : `elapsed` en secondes depuis le premier échantillon de
  remplissage ; la pré-chauffe est retirée, les gouttes et l'écoulement
  restent jusqu'à la fin de la capture. `timestamp` vaut
  `started_at_unix_s` plus ce décalage (0 si l'heure est inconnue).

| Decent | Source |
|---|---|
| `pressure.pressure` | `pressure_bar` (0 si invalide) |
| `pressure.goal` | v4 : consigne de pression des phases en pression (la dernière vue dans la phase quand une autre boucle tient la pompe, à défaut celle du profil), 0 ailleurs ; v3 : `pressure_setpoint_bar` |
| `flow.flow` | `flow_ml_s` (Digmesa) ; 0 pompe arrêtée (le Digmesa garde sa dernière lecture ≈ 3 s) |
| `flow.by_weight` | poids gagné sur les 2 dernières secondes ÷ 2, comme le débit balance de l'écran ; 0 si inconnu |
| `flow.goal` | v4 seulement : consigne de débit des phases en débit, rampe comprise, 0 ailleurs. Comme dans un profil Decent, seule la grandeur régulée a un objectif : les limites ne sont pas tracées |
| `totals.weight` | `weight_g` moins le poids au premier échantillon de remplissage |
| `totals.water_dispensed` | `volume_ml` moins le volume au même échantillon |
| `temperature.mix` | `boiler_temperature_c` |
| `temperature.basket` | `scace_temperature_c`, série omise sans Scace |
| `temperature.goal` | consigne d'infusion du profil |
| `state_change` | numéro du segment, à partir de 1 : `mode` en v3 (remplissage, pré-infusion, infusion, gouttes), `phase_index` + 1 en v4, gouttes après la dernière phase |
| `profile.title` | nom du profil ; `profile` porte aussi le profil complet de la capture |
| `app.data.settings.bean_weight` | `dose_g` du profil |
| `app.data.settings.drink_weight` | poids final (fin des gouttes) |

Recette en options, reportée dans `app.data.settings` : `--grinder`
(`grinder_model`), `--setting` (`grinder_setting`), `--tds`
(`drink_tds`, et `drink_ey` = TDS × poids final ÷ dose si la dose est
connue), `--enjoyment` (0 à 100, `espresso_enjoyment`), `--notes`
(`espresso_notes`), `--bean-brand`, `--bean-type`, `--roast-date`.

Les séries ont toutes la longueur de `elapsed` ; une valeur absente vaut 0,
comme le font les lecteurs du site. Code : `coffeetool/src/capture.rs`,
sous-commande `capture` dans `main.rs`. Tests : une petite capture écrite à
la main (bornes de temps, retrait de la pré-chauffe, séries, `state_change`,
refus), puis la conversion de la dernière capture réelle relue à l'œil.

Deux formats de l'historique Gaggimate s'y ajoutent ; le code est le
nôtre, écrit d'après la description des formats (même règle que pour
l'import des profils, section « Licence »). `--format gaggimate` écrit
l'export JSON d'une infusion (`<nom>.gaggimate.json`), le seul que
mybrewfolio.com importe : les grandeurs du `.slog` en unités, une
transition par phase, et la recette dans `notes` (`beanType` = marque et
grain, `grindSetting` = moulin et réglage, `doseIn` = dose du profil,
`doseOut` = poids final, `ratio`, `rating` = plaisir ÷ 20,
`brewTemperature` = consigne ; sans champ TDS, TDS et extraction vont au
texte libre). `--format slog` écrit le journal binaire `.slog`, version 8 :
en-tête de 512 octets (nom du profil, poids final, début en secondes Unix,
une transition par phase avec son nom), puis 30 octets par échantillon,
little-endian, entiers mis à l'échelle (°C et bar × 10, ml/s et g/s × 100,
g et ml × 10). Le pas reste celui de la capture (100 ms, `t` en ms réelles).
Objectifs de pression et de débit et débit Digmesa suivent les mêmes règles
que pour Decent ; le débit à la galette est `cup_flow_g_s`, le poids estimé
est le poids de la balance, la résistance `pr` reste à 0 (chez Gaggimate,
sortie de leur modèle, dans une autre unité) et les raisons de fin de phase
sont « inconnues ». Le `.slog` ne porte pas la recette : les options de
recette y sont ignorées, avec un avertissement.

### Angles morts relevés

Résolus le 5 décembre : simulateur en Rust sur le moteur partagé (étapes 3
et 10) ; débit en tasse limité aux phases `ramp` et `brew` ; pression
bornée par `OPV_LIMIT_BAR`. Aucune protection logicielle de surpression
n'existe côté capteurs : la borne de l'écran est la seule, l'OPV restant la
protection mécanique.

1. **La chauffe d'infusion dépend des états actuels** : `Mode::Brew` pour
   remplissage et pré-infusion, `Mode::Infusion` ensuite, et une pause de
   pré-infusion reconnue à l'absence d'impulsion. Les phases pompe arrêtée
   (Stabilize de Classic, jusqu'à 4 s juste après la précharge) laissent
   l'avance de chauffe dans de l'eau immobile. À vérifier au simulateur de
   chaudière (`simulate_boiler.py`) avec Classic.
2. **La consigne de repos devient celle du profil** : charger un profil à
   93 °C après un profil à 90 °C rend l'infusion directe indisponible le
   temps de chauffer (tolérance de 1 °C). Comportement voulu, à savoir.
3. **Résolution du Digmesa** : 0,4 ml par impulsion, débit lu sur trois
   impulsions, soit 1,2 s de fenêtre à 1 ml/s. Une condition « débit ≤ 1 »
   (Classic) réagit avec ce retard, et la boucle de débit Digmesa est lente
   sous 2 ml/s.
4. **Corps HTTP de 8 192 o** (porté de 4 096 o) : un profil plein fait
   environ 4,2 Ko en JSON compact, sous la limite ; coffeetool l'envoie
   compact, un JSON indenté de 10 phases peut dépasser.
5. **Anciennes sauvegardes** : les fichiers de `configs/` (schéma 14) ne
   se restaurent plus. Les deux profils actuels sont réécrits à la main dans
   `profiles/` (étape 2) ; rien d'autre n'est à récupérer.
6. **`StopReason` est journalisé** (LOG `BREW_STOPPED`) : `TargetTime` (1)
   reste réservé, `PhasesDone` prend 7.
7. **Le guide** (infusion guidée) lit la température d'infusion et suppose
   déjà une balance : seul le changement de source de la température le
   touche.
