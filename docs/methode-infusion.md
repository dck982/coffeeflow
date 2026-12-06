# Méthode des infusions

Ce document dit comment une infusion se prépare, se capture, s'analyse et
entre au [journal des infusions](journal-infusions.md). Il ne change que si
la méthode change ; les réglages en cours, la synthèse, la prochaine
infusion et ses attendus sont dans le journal.

## Déroulé d'une infusion

1. **David tire l'infusion** avec le profil, les réglages et la mouture
   décidés à l'entrée précédente du journal (« Prochaine infusion »), sur la
   machine avec une balance : sans balance, l'écran refuse l'infusion
   (« balance absente »).
2. **David rapporte** ce que la capture ne contient pas : poids des grains
   à l'entrée et de la dose sortie du moulin, café et date de torréfaction
   s'ils changent, cran s'il change (sans mention, il est inchangé),
   préparation si elle change, ce qu'il a vu (filet, channelling) et le
   goût en tasse. Une donnée qu'il ne mentionne pas s'est déroulée comme
   prévu ; un résultat qui sort de l'attendu, il le signale.
3. **Télécharger la capture**, puis mesurer le TDS juste après si David a
   gardé un échantillon (voir ci-dessous).
4. **Analyser** avec `describe_hf_capture.py`, `--dose-g` à la dose sortie
   du moulin.
5. **Écrire l'entrée** à la fin du journal, selon
   [Rédaction d'une entrée](#rédaction-dune-entrée), en reprenant un par un
   les attendus de l'entrée précédente.
6. **Présenter la lecture à David** : chiffres et pistes, sans décider. Il
   choisit la prochaine infusion ; elle s'ajoute à l'entrée (« Décision »,
   « Prochaine infusion » et son tableau d'attendus), et la section
   « Réglages en cours » du journal suit les changements.
7. **Commiter le journal** en nommant le fichier (`git add
   docs/journal-infusions.md`), jamais `commit -a` : d'autres sessions
   modifient le même arbre.

## Profil de la machine

La recette est un fichier de `profiles/`, versionné avec git ; la machine en
porte un seul. La ligne « Attendu » du journal cite le fichier et son commit
(par exemple `profiles/single-espresso.json` @ `<commit>`), pour qu'une
entrée se rapporte à une recette précise.

- **Charger** : `coffeetool profile load profiles/<nom>.json` valide le
  fichier, l'envoie, relit le profil de la machine et compare ; le chargement
  est refusé pendant un cycle.
- **Vérifier** : `coffeetool profile diff profiles/<nom>.json` dit si la
  machine porte bien ce fichier, et sinon les champs qui diffèrent. À lancer
  avant l'infusion. Le poids cible et l'anticipation d'arrêt réglés à
  l'écran changent le profil de la machine, pas le fichier : `diff` les
  montre, `coffeetool profile export` les ramène dans le dépôt, à commiter
  avec l'entrée.
- **Capture** : l'en-tête de la capture HF embarque le profil complet
  (`hf_capture.v4`) ; c'est lui qui fait foi de ce que la machine portait.

Les commandes se lancent comme `download-hf` ci-dessous, avec `op run`.

## Télécharger et analyser une capture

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

Pour une capture v4 (moteur de phases), « début de l'infusion » est le
début de la première phase `brew` : la montée n'en fait plus partie. Les
lignes « depuis la fin de la pré-infusion » (goutte, seuil, arrivées en
tasse, durée jusqu'à l'arrêt) sont celles qui se comparent aux temps
« depuis le début de l'infusion » des captures antérieures. Le seuil, la
pression maximale, le temps au-dessus du seuil et le Δ NTC de la
pré-infusion couvrent la montée, comme avant v4.

La **résistance au plateau** est celle du script, imprimée dans le
terminal et affichée dans le rapport : pression moyenne de consigne − 1 bar
+ 2 s jusqu'au dernier échantillon d'infusion avant l'arrêt de la pompe,
divisée par le poids gagné en tasse sur cette fenêtre par seconde, en
bar·s/g. Elle ne dépend pas de la dose ; avec `--dose-g`, le script la
ramène aussi à la dose du profil, proportionnellement à la dose.

La **tenue de la galette** se lit sur le même plateau, en fenêtres
glissantes de 2 s : pression moyenne de la fenêtre divisée par le poids
gagné sur la fenêtre par seconde. Le script donne la résistance maximale
et son instant (milieu de fenêtre), la première et la dernière fenêtre, et
la **perte** du maximum à la dernière fenêtre, en %. Avec la régulation au
débit, une galette qui s'ouvre garde son débit en tasse et perd de la
pression : la perte se lit ici, pas dans le débit. Le **temps à ≥ 8 bar**
est la somme des intervalles d'échantillons à pression ≥ 8 bar, du début
de l'infusion à l'arrêt de la pompe ; il diffère de la durée depuis 8 bar
quand la consigne redescend.

## Mesurer le TDS

Le DiFluid R2 se lit en BLE depuis le Mac, juste après le téléchargement
de la capture, l'application DiFluid déconnectée :

```sh
firmware/rust/target/release/coffeetool tds --capture captures/<capture>.json
```

`--capture` tire la dose du profil et le poids final de la capture ;
`--dose-g` remplace la dose quand la dose pesée diffère. La commande donne
le TDS, l'indice, les températures du prisme et de l'échantillon, et
l'extraction. Les autres options sont dans
[firmware-build.md](firmware-build.md).

## Autres outils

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

## Grandeurs relevées

Toujours avec ces définitions, pour que les entrées restent comparables :

| Grandeur | Définition |
| --- | --- |
| Remplissage | durée, volume et pression de sortie de la table par phase |
| Pression de fin réelle | premier paquet au-dessus du seuil (repère « pression ≥ … ») et passage en pré-infusion ; noter l'écart |
| Pré-infusion | durée, volume, et ce qui l'a terminée : première goutte (firmware, +0,1 g, sur 250 ms de moyenne depuis l'écran 0.5.20) ou échéance |
| Première goutte | repère du rapport (poids ≥ 0,3 g), en temps et en volume depuis le remplissage ; le firmware déclenche plus tôt (+0,1 g) ; bruit de la cellule lu dans `weight_std_g` depuis l'écran 0.5.20 |
| Marge de remplissage | volume à la première goutte − volume à la fin du remplissage |
| Montée | temps de la fin de pré-infusion à 8 bar |
| Infusion | durée **depuis 8 bar** et débits moyens (tasse en g/s, amont en ml/s) depuis 8 bar ; la durée de la phase « infusion » (fin de pré-infusion → arrêt) est notée à part, c'est celle des tableaux de `chauffe-infusion.md` |
| Rendement | poids en tasse à l'arrêt de la pompe et poids final (gouttes comprises) |
| Thermique | NTC pondérée par la tasse (`analyze_hf_capture.py`, critère de la consigne) ; minimum pendant l'écoulement ; minimum total et son instant ; NTC à l'arrêt et en fin de capture (20 s après jusqu'à 0.4.19, 10 s depuis 0.4.20) ; maximum du rebond relevé à l'écran |
| Routine guidée | durée du porte-filtre sur le groupe (retour à la consigne + porte-filtre en place après la consigne, depuis la fin du rinçage du porte-filtre) et préparation, rapprochées de l'écart du modèle avec l'énergie SSR ; voir [wizard.md](wizard.md#piste--temps-minimal-sur-le-groupe) |
| Énergie | commande et SSR par phase ; l'écart entre les deux dit ce que le simulateur surestime |

## Simulation

`simulate_boiler.py` ne modélise que la NTC, sur l'hydraulique réelle de la
capture. Il ne simule ni le remplissage ni la pré-infusion : un effet de
réglage hydraulique s'estime sur la courbe pression–volume de la capture et
se présente comme une estimation.

Le modèle se trompe de 1 à 2 °C en valeur absolue (moyenne en tasse,
minimum, récupération). Ne lire que les **écarts entre variantes** rejouées
sur la même capture, et rejouer aussi avec l'énergie SSR (`heater_on`), pas
seulement la commande. Tout résultat « confirmé » doit l'être par une
mesure ; un résultat du modèle s'écrit « en simulation ».

## Rédaction d'une entrée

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
- les entrées de plus de 7 jours restent en place jusqu'à ce qu'il y en
  ait plus de 8 ; elles sortent alors toutes ensemble : on les résume dans
  le [chemin de recherche](journal-infusions.md#chemin-de-recherche), et
  on donne le commit qui garde leur détail ;
- changer [firmware.md](firmware.md) seulement si un défaut ou une règle
  de fin de phase change.
