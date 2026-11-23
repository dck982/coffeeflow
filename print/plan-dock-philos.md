# Plan — support de porte-filtre pour le Mazzer Philos

Plan de conception, à supprimer une fois les pièces modélisées : leurs
cartes `parts/*.md` prendront le relais. Principe repris de THE DOCK 3.0
(Etsy) : une pièce fixe serrée autour du pied du moulin, une fourche qui
coulisse verticalement sur elle et se bloque par une vis. But : moudre
directement dans le porte-filtre (avec entonnoir) au lieu de la coupelle,
pour supprimer le transvasement, la mouture qui reste collée par la
statique et la mauvaise répartition au fond du panier.

## Repère

Vu de profil, moulin face à l'utilisateur :

- **x** horizontal vers l'avant, **0 à la face avant du pied**, au ras du
  socle ;
- **y** latéral, 0 au plan de symétrie du moulin ;
- **z** vertical, **0 là où la coupelle Mazzer se pose** (niveau bas du
  socle).

## Cotes du moulin (relevées par David, 23/11)

| Élément | Cote |
| --- | --- |
| Pied, section au ras du socle | 50 (y) × 60 (x), coins arrondis de 10 |
| Pied, faces avant et arrière | 110° avec le socle : le pied penche de 20° vers l'arrière ; section horizontale constante, qui recule de tan 20° ≈ 0,364 mm par mm de hauteur (12,7 mm entre z = 35 et z = 70) |
| Pied, hauteur libre | du socle (z = 35) jusqu'à la butée OEM (z = 70) : 35 de haut |
| Socle autour du pied | plat, à **z = 35** ; dépasse de 10 devant le pied (x = 0 à 10) |
| Pente avant du socle | de (x 10, z 35) à (x 20, z 0) : 35 de haut pour 10 d'avance, bombée ; profil exact à établir par essais |
| Butée OEM (fourche fixe de la coupelle) | centre à **x = 40**, de z = 70 à 82 (12 de haut), 45 de large ; arc d'appui pour la coupelle de Ø57 ; tenue par deux vis à 12 d'entraxe |
| Chute | axe à **x = 70**, bas à **z = 105** |
| Porte-filtre | tête Ø75 ; **Ø83,5 aux oreilles**, oreilles de 7 de haut, à 90° de part et d'autre du manche, 28 de long sur la circonférence |
| Entonnoir | même diamètre que le porte-filtre ; il rapproche le haut du système de la chute sans changer la géométrie de la pièce |

## Architecture

Deux pièces, plus des patins souples.

1. **Base (fixe)**. Un collier qui entoure le pied de 50 × 60 (coins
   R10) et repose à plat sur le socle à z = 35. Il épouse les 10 de
   débord du socle devant le pied, puis descend sur la pente avant jusqu'à
   mi-hauteur environ (z ≈ 17). Sa face avant est le **guide vertical** de
   la fourche, sur toute la hauteur de la rampe (≈ 35 de course au plus).
   L'alésage du collier suit l'inclinaison de 20° du pied ; sa hauteur
   tient sous la butée OEM (z < 70). Le pied étant fixé à la tête et au
   socle, le collier ne s'enfile pas :
   il s'ouvre (deux demi-colliers vissés, ou U fermé par une barre
   arrière), comme celui du Dock.
2. **Fourche (mobile)**. Un chariot qui coulisse sur le guide de la base
   (rainure en queue d'aronde ou en T, choisie au modelage), bloqué par
   une vis dans une fente verticale. Il porte deux rails en C où glissent
   les oreilles du porte-filtre, reliés à l'arrière par un arc qui passe
   **sous la butée OEM** (z < 70 au voisinage de x = 40).
3. **Patins** en TPU 90A (déjà utilisé pour `scale_bumper`) entre le
   collier et le pied : ils protègent la peinture et absorbent l'écart
   d'impression et le retrait au recuit.

La butée OEM reste en place et sert de butée arrière au porte-filtre,
comme sur le Dock. La coupelle Mazzer doit rester utilisable avec le
support monté, pour comparer les deux méthodes sans démonter : rien du
support ne passe dans le cylindre de la coupelle (Ø57 centré vers
x = 68,5, de z = 0 jusqu'à la butée).

## Décisions par défaut

- **Rails** : écartement intérieur pour la tête Ø75 + 1 de jeu (y = ±38),
  fond des rails à Ø83,5 + 1 (y = ±42,25), fente de 7 + 0,6 de haut pour
  les oreilles. Rails ouverts vers l'avant : le porte-filtre entre manche
  vers l'utilisateur et recule jusqu'à la butée. Longueur des rails :
  au moins jusqu'à x = 110 pour que les oreilles (centrées à x = 77,5, voir
  plus bas) y soient tenues sur toute leur longueur.
- **Course de la fourche** : rails de z ≈ 40 à z ≈ 70 (fente de 30).
  En haut, l'arc arrière reste sous z = 70 ; en bas, la rampe de la base
  s'arrête vers z = 17. La hauteur de réglage se cale une fois pour
  chaque couple porte-filtre + entonnoir, l'entonnoir à quelques mm sous
  la chute (z = 105).
- **Rigidité** : le porte-filtre et l'entonnoir pèsent ≈ 0,6 kg, en
  porte-à-faux de ≈ 80 au bout des rails ; les retours sur le Dock
  signalent des bras qui fléchissent. Rails hauts (≥ 12 de section
  verticale) avec nervure sous l'arc ; on proportionne à cette charge, pas
  à un usage abusif.
- **Chaleur** : le porte-filtre sort du rinçage vers 60 à 90 °C. PLA HT
  recuit (tenue 140 °C) : pas d'inserts résistants à la chaleur dans les
  rails au premier essai.
- **Statique** : le support imprimé n'est pas relié à la masse du moulin.
  Porte-filtre et entonnoir sont en métal ; on n'en attend rien de plus
  au premier essai.
- **Vis** : choisies plus tard (David). Le plan réserve une vis de
  blocage de la fourche et le serrage du collier ; stock d'inserts M2,
  M2,5 et M3.

## Le décentrage avec la butée OEM non déplacée

Point à trancher aux essais, chiffres à l'appui. La chute est à x = 70.

Mesuré par David : le porte-filtre s'appuie sur la butée OEM à
**x = 40**. Son centre est donc à 40 + 37,5 = **77,5**, soit **7,5 mm en
avant de la chute**.

Le panier LM1 s'ouvre à 58 mm et se resserre en entonnoir jusqu'au fond
de 41 mm : à 7,5 mm du centre, le jet tombe sur cette pente du panier,
pas à côté. La question est ce que fait la mouture sur la pente : si elle
glisse jusqu'au fond, le décentrage ne gêne pas ; si elle forme un volcan
sur la pente, il peut déborder. Seul l'essai répond. Le premier essai
garde la butée en place (choix de David) ; si le volcan déborde ou que la
galette sort mal répartie, trois issues :

1. Reculer la butée d'un cran (une seule vis, le « hack » du Dock).
2. Une butée propre à la fourche, centrée à x = 70 (fond de l'arc à
   x = 32,5), la butée OEM déposée pour moudre dans le porte-filtre.
3. Un entonnoir excentré qui recentre le jet (pièce imprimée à part).

## Ce qui reste à relever

- **Profil exact de la pente du socle** (x 10 → 20, z 35 → 0) : établi
  par la tranche d'essai (voir plus bas), corrigée jusqu'à ce qu'elle
  épouse le socle.

## Essais

1. **Tranche d'essai** de la base, 5 mm d'épaisseur : section du pied,
   débord de 10 et profil de la pente, inclinaison de 20° comprise. Elle valide l'ajustement avant
   d'imprimer le collier entier.
2. Base et fourche complètes ; réglage de hauteur avec porte-filtre et
   entonnoir ; observer si la mouture glisse au fond du panier ou fait un volcan sur la pente, et si elle déborde.
3. Selon le décentrage : l'une des trois issues ci-dessus.
