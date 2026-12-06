# Interface de l'écran

L'écran tactile Waveshare 800 × 480 est en façade de la machine. L'interface
est écrite en Rust avec Slint : les écrans sont décrits dans
`firmware/rust/screen/ui/app.slint`, les couleurs dans `theme.slint`, et la
navigation, les textes et les rafraîchissements dans
`firmware/rust/screen/src/ui/presenter.rs`. L'UI LVGL d'origine est archivée
dans `archive/firmware/screen` ; l'UI Slint en reprend les écrans, les textes
et les couleurs.

## Contraintes d'usage

- L'écran est lu à distance et parfois les doigts mouillés : gros caractères,
  grosses cibles tactiles (boutons d'action de 80 à 88 px de haut), peu de
  texte par écran.
- Fond brun très sombre, texte crème ; l'orange (`accent`) désigne l'action ou
  la phase en cours.
- L'UI ne commande jamais le matériel directement. Un geste devient une
  demande (`UiRequest`) que l'assemblage transmet au cœur ; le cœur reste seul
  juge des refus, des actionneurs et de la persistance. L'UI n'émet aucune
  commande CAN.
- Pendant un cycle (infusion ou purge), seuls « arrêter » et le relâchement de
  la purge sont acceptés. Les écrans de sécurité, de mise à jour et de
  provisioning ignorent les autres gestes.

## Couleurs de rôle

| Rôle | Usage |
|---|---|
| `bg`, `raised`, `surface`, `high` | fond, bandeaux et tuiles, boutons, bouton appuyé |
| `text`, `dim`, `faint` | texte principal, secondaire, discret |
| `accent` (orange) | action principale, phase en cours, titres de menus |
| `primary` (brun chaud) | fond du bouton principal |
| `fault` (rouge) | avertissements, défauts, action destructive |
| `success` (vert) | prêt, état valide, choix actif |
| `thermal` (bleu) | chauffe en cours, remplissage |
| `near` (vert-gris) | chaudière proche de la consigne |
| `ambient` (violet) | chaudière froide (moins de 50 °C) |
| `low`, `full` | brun ocre (montée, nom « coffeeflow » en veille), jaune des valeurs clés |

## Bandeau d'état

Présent sur l'accueil, l'infusion et la purge. De gauche à droite : icône
« diagnostic » (zone tactile qui ouvre l'écran de diagnostic), heure locale
(vide tant que le SNTP n'a pas synchronisé ; CET/CEST calculé dans l'UI), version
de l'écran (`v0.4.02`), poids de la balance (vide si elle est absente),
pression (`-` si invalide) et température de chaudière. Sous la température, un
filet de 4 px indique la puissance de chauffe.

La couleur de la température suit l'état de la chaudière :

- gris : mesure invalide ; semi-transparent si elle est périmée ;
- violet : chaudière froide (sous 50 °C), c'est alors la sonde qui est affichée ;
- rouge : plus d'un degré au-dessus de la consigne d'infusion ;
- vert : prête à infuser ;
- vert-gris : à moins de 5 °C sous la consigne ;
- bleu : encore en chauffe.

En mode vapeur, le bandeau affiche la sonde (sans l'offset de l'infusion) et
les couleurs se rapportent à la consigne vapeur : vert à un degré près, rouge
au-delà.

## Accueil et repos

L'accueil est la page 0. Une pastille sous le bandeau porte le nom du profil
(voir « Page du profil »). Au centre, le **poids cible** en grand (`20,0 g`).
Appuyer dessus ouvre le pavé numérique ; « − » et « + » l'ajustent
directement, par 0,5 g de 10 à 100 g, et réécrivent le profil de la machine
(les conditions au poids égales à l'ancien poids cible suivent). Une ligne
discrète donne la recette : `7,5 g → 20 g · LM1 41 mm · 90 °C` (dose,
poids cible, panier, température d'infusion ; sans dose, elle commence au
poids ; sans panier, ce morceau saute). Une ligne rouge dit pourquoi
l'infusion est refusée : défaut de pompe, pompe à sec, pompe pas prête,
balance absente, chauffage désactivé, chaudière en chauffe.

Quatre boutons en bas :

- **infuser · 20 g**, principal, qui ouvre la fenêtre de choix
  ci-dessous. Il est actif dès que la machine accepterait une purge (capteurs
  vivants, pas de verrou, pas de cycle, pompe prête), même pendant la chauffe ;
  **sans balance, il est grisé** et la ligne rouge dit « balance absente » :
  il n'y a plus d'infusion au temps ;
- **purge**, qui pompe tant que le doigt reste appuyé ;
- **vapeur**, une icône de trois volutes au-dessus d'une ligne, qui passe
  l'accueil en mode vapeur (voir ci-dessous). Grisé si
  le chauffage est désactivé, pendant un cycle, la vidange ou le guide ;
- **réglages**, réduit à son icône centrée.

### Mode vapeur

Le mode vapeur porte la chaudière à **130 °C à la sonde NTC**, comme la
machine d'origine. La consigne se rapporte à la sonde elle-même, sans
l'offset de −14 °C de l'infusion. L'accueil change :

- la pastille indique « vapeur » en orange et n'ouvre plus la page du profil ;
- au centre, la consigne en grand (`130 °C`) ; « − » et « + » la règlent par
  degré de 115 à 135 °C ; un appui sur la valeur n'ouvre pas de pavé ;
- la ligne de recette devient `sonde 127,4 °C · fin dans 9 min` ;
- en bas, **quitter la vapeur** (principal) et l'icône des réglages. Infuser
  et purge disparaissent : le cœur refuse aussi l'infusion, la purge et le
  guide, quelle que soit la source.

La consigne n'est pas enregistrée : chaque entrée repart de 130 °C, et un
redémarrage repart en mode normal. Le mode se quitte seul **10 min** après
l'entrée ou le dernier réglage, ainsi qu'à la désactivation du chauffage, au
verrou de sécurité ou au début d'une mise à jour. À la sortie, la consigne
d'infusion revient. La purge redevient disponible tout de suite, même
chaudière chaude, pour accélérer la descente ; l'infusion attend comme
d'habitude que la chaudière soit à un degré de sa consigne. Ni l'API HTTP ni
la télémétrie ne connaissent ce mode.

La fenêtre de choix se superpose à l'accueil. Son titre « infuser » est suivi,
à droite, du nom du profil. Sous les trois boutons, une ligne rappelle la
recette (`7,5 g → 20 g · LM1 41 mm · 90 °C`) ; sans dose ou sans panier, ces
morceaux disparaissent. Les trois boutons :

- **directe** lance l'infusion comme avant. Elle est grisée tant que ses
  conditions ne sont pas réunies (chaudière à moins d'un degré de la
  consigne et prête, chauffage activé, températures et puissance de chauffe
  fraîches, pas de délai de capture) ; la raison s'affiche en rouge sous la
  ligne de recette ;
- **guidée** est toujours active et ouvre l'infusion guidée ;
- **annuler** ferme la fenêtre. Elle se ferme aussi d'elle-même si l'écran
  quitte l'accueil ou si la purge n'est plus possible.

### Page du profil

Une pastille centrée sous le bandeau (240 × 40 px, arrondie, en `raised` avec
un bord `hairline`) porte le nom du profil en 18 px `dim`, tronqué s'il est
long. Sa zone tactile fait 56 px de haut. Un appui ouvre la **page du
profil** (page 9 du présentateur, geste 26), en lecture seule : elle remplace
l'ancien écran de choix, la machine ne portant qu'un profil. En-tête avec
retour et le nom du profil en `accent`, puis une ligne de 32 px par phase
(dix au plus) :

- une pastille de la couleur du `kind` : remplissage bleu (`thermal`),
  pré-infusion brun foncé, montée brun ocre, infusion orange ;
- le nom de la phase, en 18 px ;
- la consigne : `9,0 bar · ≤ 9 ml/s`, `2,8 ml/s · ≤ 2,75 bar`, `pompe arrêtée`,
  suivie de `→ en 2,5 s` quand une transition la rejoint (`→ sur la phase`
  si elle dure toute la phase) ;
- à droite, les conditions de fin, la durée en dernier (`≥ 0,8 bar · 10 s`).

Un rappel en pied de page dit « modifier : coffeetool profile ». Le retour
ramène à l'accueil. Le profil se charge, s'exporte et se compare avec
`coffeetool profile load`, `export` et `diff` ; l'écran ne change que le
poids cible (accueil) et l'anticipation d'arrêt (réglages).

Après `standby_after_s` sans appui (configuration, 30 min par défaut),
l'écran passe au repos : un fond uni portant « coffeeflow / au repos », décalé
lentement pour ne pas marquer la dalle. L'écran ne s'assombrit pas avant : il
est sur secteur. Le repos ne s'applique ni pendant un cycle, ni pendant une
mise à jour ou un provisioning. Tout appui, même hors bouton, réveille
l'écran, sans agir sur ce qu'il cachait.

## Infusion et résumé

La page d'infusion s'affiche dès qu'un cycle est actif, et reste après la fin
tant que le résumé n'est pas fermé. Elle comporte, de haut en bas :

1. le titre, qui est le **nom de la phase du profil** en cours (`remplissage`,
   `montée`, `infusion`…), ou `pré-chauffe`, `dernières gouttes`,
   `écoulement`, `terminé` hors profil, et, à droite, la date et l'heure de
   départ ;
2. la **frise** (voir ci-dessous) ;
3. six tuiles : poids en tasse, temps d'infusion, moyenne en tasse (avec la
   cible de température), temps total (avec le temps de pompe), débit
   d'infusion (g/s et ml/s) et résistance de la galette (avec la pression du plateau) ;
4. pendant le cycle, quatre mesures en direct (chauffe, pompe, débit balance,
   débit pompe) et le bouton **arrêter** ; une fois terminé, un seul bouton
   **fermer**, qui affiche un compte à rebours (`fermer · 3 s`) et reste grisé
   tant que le délai de capture court.

### Frise

La frise est une bande horizontale de 736 px dont l'axe est le temps du tir.
Un segment couvre une suite de phases du profil de même `kind` : trois
phases de pré-infusion n'en font qu'un. Il est proportionnel à sa durée, avec
le nom de son `kind` en majuscules s'il y a la place et sa durée en secondes
dessous :

| Segment | Teinte |
|---|---|
| pré-chauffe | rouge |
| remplissage (`filling`) | bleu |
| pré-infusion (`preinfusion`) | brun foncé |
| montée (`ramp`) | brun ocre |
| infusion (`brew`) | orange, nom en sombre |
| gouttes | gris ; la durée est remplacée par le gain d'égouttage (`+1,2 g`) |

Le segment dont la fin correspond à l'instant courant est cerclé de clair : c'est
la phase en cours. Tant que la pompe tourne, un cadre gris à droite réserve la
place de l'égouttage à venir. Les phases non traversées n'ont pas de segment.

## Purge

Page distincte : la phase (`purge`) en orange, un grand compteur de secondes,
un filet de progression qui avance jusqu'à la durée maximale de purge, puis le
débit (ml/s) et la pression. Le bouton « arrêter » ferme la purge. Lancée au
doigt depuis l'accueil, elle s'arrête au relâchement.

Cette page sert aussi à un cycle d'infusion sans suivi de tir (`shot.active`
faux). Si le cycle vise un poids, le compteur se scinde alors en deux colonnes,
poids écoulé et temps écoulé ; une fois terminé, il affiche le dernier poids.

## Infusion guidée

La page 8 du présentateur affiche le guide. Elle prime sur la page de purge,
car le rinçage du guide est une purge. Le repos s'y applique : un
appui réveille l'écran sur l'étape en cours. Le déroulé, les conditions de chaque
écran et les cas limites sont dans [wizard.md](wizard.md) ; ce qui suit
décrit la page.

À gauche, une illustration de 200 × 200 px selon l'étape : porte-filtre,
attente, préparation (la dernière sert aux consignes « videz et rincez… »,
« attendez la consigne » et « appuyez sur démarrer »). Dans l'illustration
de préparation, la tasse est un calque à part, `guided-cup.svg`, posé sur le
reste : elle passe en vert (`Theme.success`) quand le cœur signale la tasse
reconnue, sinon elle reste en gris comme le reste. Deux pastilles
numérotées marquent l'étape : faite en vert, en cours en accent, à venir en
gris. À droite, la consigne en 32 px (26 px au-delà de 60 caractères), puis en
grand une valeur : la température quand la consigne est d'attendre la chauffe
(en couleur de température), sinon le poids, et rien tant que la balance est
absente. Pendant l'attente de l'écran 2, une note à côté indique le temps
écoulé depuis le rinçage. Une ligne rouge, au-dessus des boutons, donne la
raison d'un refus du cœur.

Deux boutons : **quitter** à gauche, et à droite **suivant** (écran 1)
ou **démarrer** (écran 2), grisé tant que le cœur ne le dit pas actif. Les
gestes deviennent des actions sans logique d'étape : fenêtre de choix
(id 21 ouvre, 22 choisit guidée, 23 annule), **suivant** et **démarrer**
(24), **quitter** (25).

Pendant un rinçage :

- la consigne devient « rinçage du porte-filtre en cours » ;
- la valeur en grand est le compteur de la purge, en secondes ;
- **arrêter** remplace **quitter** et coupe la purge, le bouton de droite est
  grisé.

Sur **démarrer**, l'écran tare la balance. L'infusion part une fois la tare
absorbée (lecture entre −2 et +2 g, ou 2 s au plus) ; la page d'infusion
habituelle prend alors le relais.

## Réglages

La page « réglages » (page 3) a un en-tête avec retour, le contexte en
`accent` (« infusion » ou « machine »), une bascule Wi-Fi (session : elle
active ou coupe la radio, sans changer d'écran) et deux onglets numérotés.
Chaque page affiche jusqu'à six tuiles en deux colonnes ; une tuile
numérique ouvre le pavé.

1. **Infusion** : précharge chauffe (s), anticipation d'arrêt (g avant le
   poids cible où la pompe s'arrête ; c'est celle du profil) et plafond de
   pompe (%). Trois emplacements restent vides. Les consignes de pression et
   de débit, le remplissage et la pré-infusion sont dans le profil, hors de
   l'écran.
2. **Machine** : réinitialiser réseau (demande confirmation), calibrations
   (indication « depuis /config », non modifiable à l'écran), réinitialiser LCD
   (redémarre l'affichage), veille (« automatique », non modifiable), pompe
   purge, purge max.

Le mode au temps, la cible pression, la cible débit, les onglets cibles,
remplissage et pré-infusion, pompes, et le choix des critères de
pré-infusion n'existent plus.

Les tuiles inactives (calibrations, veille) sont grisées. « Réinitialiser réseau »
apparaît en rouge et ouvre une fenêtre « effacer les identifiants wifi
enregistrés ? » avec annuler et valider.

### Pavé numérique

Le pavé occupe la moitié droite : chiffres, effacement et virgule (grisée pour
les valeurs entières). La valeur courante, en grand à gauche, est remplacée dès
la première touche. « valider » envoie la configuration au cœur ; une valeur
invalide ou hors limites, ou un refus du cœur (par exemple pendant un cycle),
s'affiche en rouge sous la valeur. Le même pavé sert au poids cible de
l'accueil.

## Diagnostic

On y accède par l'icône du bandeau. Neuf tuiles en grille 3 × 3, chacune avec
une pastille d'état (vert valide, orange périmé ou en calibration, rouge
absent ou en erreur, gris désactivé), un nom, une valeur et un détail :

| Tuile | Valeur | Détail |
|---|---|---|
| pression | bar | valide, périmé, absent |
| chaudière | température | valide, périmé, absent |
| débit | ml/s | valide, périmé, absent |
| pompe | puissance en % | valide, calibration, erreur, absent |
| vanne | ouverte / fermée | valide, périmé, absent, maintenance |
| chauffage | puissance acceptée, ou OFF | valide, périmé, absent, désactivé |
| bus can | OK / ERREUR | nombre d'erreurs RX, TX et bus cumulées (`1,2 K erreurs`) |
| balance | poids | présente / absente |
| versions | version de l'écran | `screen`, et à droite la version `sensors` |

Une ligne au bas de l'écran donne la SRAM libre et le plus gros bloc libre.

Les tuiles vanne et chauffage sont tactiles et ouvrent un petit menu à
deux boutons plus « fermer » :

- **vanne · maintenance** : ouvrir 30 s (ou relancer) ou fermer la vanne ;
  l'ouverture est refusée tant que le chauffage est activé ou si le module
  capteurs est trop ancien, et le texte indique le temps restant ;
- **chauffage** : activer ou désactiver.

## Plein écrans

Ils recouvrent tout, par ordre de priorité :

1. **verrou de sécurité** (rouge) : pompe restée en marche plus de 60 s, couper
   la machine à l'interrupteur ;
2. **mise à jour** : cible (écran, capteurs, firmware), octets reçus sur total,
   consigne de ne pas couper la machine, filet de progression ;
3. **module interne injoignable** (rouge) : capteurs muets, pompe et vanne
   coupées ;
4. **coffeeflow** : écran de démarrage pendant les deux premières secondes ;
5. **configuration wifi** : le provisioning demande de se connecter au réseau
   dont le nom est affiché, puis de saisir ses identifiants.

Les plein écrans de sécurité ramènent la navigation à l'accueil, sauf si un
cycle est actif.

## Rafraîchissement

Les priorités (page, plein écran, veille) sont mises à jour avant chaque
rendu. Les valeurs sont réparties en quatre groupes : bandeau d'état, contenu
des écrans (accueil, infusion, purge, frise), diagnostic, réglages. Chaque
groupe revient à 4 Hz, espacé de 62,5 ms des autres ; un appel ne rafraîchit
qu'un groupe, sans rafale de rattrapage si le rendu est en retard. Un geste
force un nouveau tour.

## Simulateur

Le simulateur `firmware/rust/screen-sim` fait tourner le même Slint et le même
présentateur sur le poste, avec le vrai cœur de l'écran et un faux module
interne. Depuis la racine du dépôt :

```sh
cargo +stable run --manifest-path firmware/rust/screen-sim/Cargo.toml
cargo +stable run --manifest-path firmware/rust/screen-sim/Cargo.toml -- --snapshots /tmp/coffeeflow-ui
cargo +stable run --manifest-path firmware/rust/screen-sim/Cargo.toml -- --snapshot provisioning /tmp/coffeeflow-ui
cargo +stable test --manifest-path firmware/rust/screen-sim/Cargo.toml
```

Sans argument, une fenêtre de 800 × 480 s'ouvre. `--snapshots` écrit en PNG les
scénarios (accueil, vapeur, infusion, résumé, purge, réglages, diagnostic, pavés,
page du profil, maintenance, plein écrans) avec le renderer logiciel, sans fenêtre.
`--list` les énumère. Le banc illustre l'interface et ses transitions, pas la
physique thermique ou hydraulique.
