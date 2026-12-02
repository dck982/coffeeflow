# Firmware

Deux cartes ESP32-S3 font tourner la machine. Le **Waveshare 4,3"** est en façade et il est le seul nœud qui parle au monde extérieur (tactile, Wi-Fi, BLE). Le **XIAO** vit dans `boitier_dc`, dans le compartiment technique. Les capteurs de pression et de débit et les commandes des actionneurs y sont raccordés ; la NTC de chaudière rejoint directement l'écran. Ils se rejoignent sur un bus CAN d'un seul segment, terminé 120 Ω aux deux bouts.

Vue d'ensemble du matériel : `../README.md`. Détail fil par fil : `cablage.md`.

Arborescence :

```
firmware/rust/
  protocol/       protocole CAN, types de messages, table de codes LOG, CRC (no_std)
  screen-core/    logique de l'écran : machine d'état, infusion, thermique, config, HTTP (no_std + alloc)
  screen-net/     identifiants, SNTP, HTTP, WebSocket, vérification d'image
  sensors-logic/  logique du module capteurs (bail, présence, verrou, chauffe, flash)
  coffeetool/     outil Mac (HTTP, USB série, WebSocket, BLE de la sonde)
  screen-sim/     simulateur de l'UI sur le Mac
  screen/         application Waveshare, crate Xtensa autonome
  sensors/        application XIAO, crate Xtensa autonome
  vendor/         copies corrigées d'esp-nvs, esp-hal et esp-rtos
  trials/         essais de viabilité (affichage, radio, flash, OTA, NVS)
archive/firmware/
  screen/ sensors/ common/ tools/   ancien firmware C++/ESP-IDF et outils Python
```

**Langage : Rust `no_std` pour les deux cartes**, sur esp-hal 1.2.2 avec esp-rtos et embassy ; radio esp-radio, BLE par trouble-host ; UI Slint rendue ligne par ligne. Une seule langue et un seul crate `protocol` parce que le codec du protocole et le cadrage OTA doivent être identiques des deux côtés et de l'outil Mac. Le workspace hôte `firmware/rust` (`protocol`, `screen-core`, `screen-net`, `sensors-logic`, `coffeetool`) se compile et se teste sur le Mac avec la toolchain `stable` ; `screen` et `sensors` sont des crates Xtensa autonomes (toolchain `esp`, `source ~/export-esp.sh`), qui dépendent de ces crates par chemin. Les trois copies vendorées de `firmware/rust/vendor` corrigent des défauts trouvés sur carte (voir « Pièges connus » dans `firmware-build.md`).

Le firmware C++ (ESP-IDF 6.1, FreeRTOS, LVGL) est archivé dans `archive/firmware/`, toujours compilable. Il reste la référence de comportement sur le bus et en HTTP : le Rust reproduit les trames au bit près et les clés HTTP à la clé près. Les outils Python sont archivés dans `archive/firmware/tools`, remplacés par `coffeetool`.

## Répartition

L'**écran est le cerveau**. Il porte l'algorithme d'infusion, l'UI, l'Acaia Lunar (client BLE GATT), le LAN, et **toutes les calibrations**. Il ne pilote jamais la pompe ni la vanne directement.

Le module **capteurs est les mains**. Il exécute des commandes (SSR, pompe), compte les impulsions du débitmètre, lit la pression et la température, et publie de la télémétrie quand on la lui demande. Pas de radio. Pas de calibration. Pas d'interprétation : il transporte des valeurs brutes.

Cette coupure est aussi thermique et électrique. Le XIAO est spécifié à 85 °C et vit dans un compartiment à 45–50 °C ; le Waveshare reste en façade. Le 230 V ne sort jamais de la machine. La paire CAN et le câble de la NTC rejoignent l'écran.

---

## État de mise en service (2026-10-09)

Les modules **capteurs** et **écran** sont montés dans la machine, avec le
firmware Rust : écran et capteurs en **0.4.2**, validés sur la machine,
démarrage à froid compris. L'OTA de l'écran passe par HTTP ; celle des
capteurs passe par le CAN à travers l'écran, reçue aussi bien par le C++ que
par le Rust, et validée par `CONFIRM_SENSORS_OTA`. Le rollback à 30 s de
`sensors` est vérifié (feature `no-validate`).

**Cartes (2026-10-21).** Le XIAO du module **capteurs** est enfiché sur la carte
`pcb/sensors`, qui remplace le Grove Shield (firmware depuis 0.4.16, CAN vérifié sur la
machine). Le module **écran** est relié à la carte `pcb/screen_sensors`. La **sonde de
pression** est branchée sur J10 de `pcb/sensors` (depuis 0.4.18) ; le connecteur J3 de
`pcb/screen_sensors` permet de la ramener un jour sur l'écran, dont l'A2 reste lu pour
le diagnostic (voir « XDB401 — pression »).

**Restent à valider sur la machine** : chauffe, purge et infusion, donc le SSR
de la vanne, la pompe à engrenage (consigne et tachymètre), la chauffe sur GPIO 4 et le comptage réel
du débitmètre. Écart connu : `twai_bus_errors` vaut toujours 0 en Rust, le
contrôleur n'exposant pas ce compteur que le pilote IDF tenait par
interruption ; le diagnostic de câblage par erreurs de bus n'existe plus.

Les essais d'étanchéité de la plomberie et de validation des capteurs en
conditions réelles suivent.

Le chemin de test courant est le bouton **purge** de l'écran. Il alimente
pompe et vanne tant qu'il est maintenu ; puissance et plafond de sécurité se
réglent par pas de 5 % et de 5 s. Le plafond de purge reste appliqué par le
coeur, indépendamment de l'UI. L'écran de purge normal affiche pression, débit
calculé et puissance de pompe, mais pas le compteur brut, qu'on lit dans
`STATUS_FLOW` (`coffeetool monitor`) ou dans `/telemetry`.

Le débit calculé peut légitimement rester à `0,0 ml/s` au début : il requiert
des fronts du débitmètre et il est remis à zéro après 3 s sans front. Pendant
les essais d'étanchéité, le compteur brut `n` est donc le premier indicateur à
observer ; s'il ne bouge pas alors que l'eau traverse bien la turbine, le
diagnostic porte sur le capteur, son câblage et son sens de montage, avant la
calibration du facteur K.

`GET /telemetry` (depuis 0.3.13) suit les fonctions de la machine :

| Objet | Contenu |
| --- | --- |
| `temperature.boiler` | Température chaudière `c`, validité, fraîcheur, âge et codes NTC `ntc_a0_raw` / `ntc_a1_raw`. |
| `temperature.xdb401` | Héritée du XDB401 I2C : `c` vaut toujours `null` depuis 0.3.46, `raw` reste le dernier code reçu par `STATUS_PRESSURE`. |
| `enclosure.screen` | SHT40 du boîtier de l'écran (depuis 0.4.15) : température `c` et humidité `rh_pct` (`null` tant qu'aucune lecture n'est arrivée), validité, fraîcheur (lecture à 1 s) et âge. |
| `enclosure.sensors` | TMP102 de la carte des capteurs (depuis 0.4.17), reçu par `STATUS_ENCLOSURE` à 1 s : température `c` (`null` tant qu'aucune lecture n'est arrivée), validité, fraîcheur et âge. |
| `pressure` | Pression `bar` reçue des capteurs par `STATUS_PRESSURE`, validité, fraîcheur et âge (voir « XDB401 — pression »). `raw` : dernier code ADS1115 de la sonde sur J10. `a2_raw` : code A2 de l'écran (125 µV par code), entrée sans sonde depuis 0.4.18, gardé pour le diagnostic ; `null` si la dernière lecture a échoué ; aussi dans la capture HF sous `pressure_a2_raw`. |
| `brew` | État du cycle `state`, `pump_pct`, vanne, écho des actionneurs, baux et `last_shot`. |
| `pump` | Pompe à engrenage (depuis 0.5.0), reçue par `STATUS_PUMP` et `STATUS_ACTUATORS` : `pct` (commande rapportée), `rpm` (0 si la trame est périmée), `displaced_ml_s` (tr/min × 0,1 ml / 60) et `displaced_ml` (impulsions / 2 × 0,1 ml, depuis le démarrage des capteurs), `tach_pulses` (brut, comme `flow.pulse_count`), `ready` (pas de défaut dans le cycle en cours), `fault` (tachymètre) et `dry` (marche à sec). Le « refoulé » est tours × cylindrée : le glissement n'est pas retiré, l'écart avec `flow.ml_s` (Digmesa) le donne. Les anciennes clés `brew.dimmer_pct`, `brew.dimmer_ready`, `brew.dimmer_valid` et `brew.dimmer_error_active` n'existent plus. |
| `heating` | Activation, consigne `target_c`, disponibilité `ready`, puissance `power_pct`, écho `accepted_power_pct` et état `on`. |
| `flow`, `scale` | Débit, volume et impulsions ; poids et état de la balance. |
| `firmware` | Versions et temps de fonctionnement de `screen` et `sensors`, présence CAN `sensors.alive`, `screen.ota`, `ota_staging` et progression `flash`. Les capteurs ne donnent leur uptime qu'au PING de démarrage et aux vérifications de présence ; depuis 0.4.2, tant qu'ils sont vivants, l'écran ajoute le temps écoulé depuis le dernier PING/PONG (la détection d'un redémarrage compare toujours la valeur reçue). |
| `network`, `inputs` | État réseau et écran tactile. |
| `uptime_ms` | Temps de fonctionnement de l'écran en millisecondes. |

`temperature.boiler.c` vaut `null` si aucune mesure n'a été reçue ; sa validité
est indiquée par `temperature.boiler.valid`. L'écran principal affiche cette
température chaudière et un tiret si elle est absente ou périmée. Les anciens
champs plats, ainsi que les alias ambigus `temperature_c` et `temperature_raw`,
ne sont plus émis. Les captures JSON créées avec des versions antérieures
gardent leur ancienne structure.

Exemple abrégé :

```json
{
  "uptime_ms": 123456,
  "temperature": {"boiler": {"c": 89.7, "valid": true}, "xdb401": {"c": 30.1}},
  "pressure": {"bar": 0.0, "valid": true},
  "brew": {"state": "idle", "pump_pct": 0, "valve_open": false},
  "heating": {"power_pct": 37.5, "on": true},
  "firmware": {"screen": {"version_major": 0, "version_minor": 3, "version_patch": 14,
                          "ota": {"pending_verify": false}},
               "sensors": {"alive": true, "version_major": 0, "version_minor": 3,
                           "version_patch": 13}}
}
```

`GET /config` et `POST /config` permettent de régler `purge.pump_pct` et
`purge.max_s`; `POST /action` accepte
`purge_press` et `purge_release`. Un futur script de calibration peut donc
encadrer un essai par deux instantanés, conserver les deltas dans un JSON et
garantir un `purge_release` en sortie d'erreur. `coffeetool purge <secondes>`
fait une purge Wi-Fi de la durée donnée (60 s au plus, exacte si multiple de
5 s).

`GET /hf-capture` exporte la dernière session d'actionneur terminée, à 10 Hz,
sous forme JSON. Jusqu'à 0.3.30, les échantillons étaient espacés de 100 ou
150 ms (≈ 130 ms en moyenne, voir le
[point à considérer 10](chauffe-chaudiere.md#incohérences-du-code)). Le buffer est remis à zéro au premier `SET` de pompe > 0 d'une
nouvelle session, y compris une commande brute `set_actuators`. Il conserve la
consigne et le niveau de pompe rapporté, la vitesse de la pompe `pump_rpm` et le volume refoulé `pump_displaced_ml` (relatif à la capture, comme `volume_ml` ; absents des captures antérieures à 0.5.0), la puissance de chauffe demandée,
l'état réel rapporté du SSR chaudière, les phases, les valeurs brutes XDB401 /
Digmesa et leurs valeurs calibrées. Dans les échantillons calibrés,
`volume_ml` est relatif à la capture et vaut toujours zéro au premier
échantillon. Après la confirmation de l'arrêt de la pompe, la capture conserve
cinq secondes d'échantillons `mode="cooldown"`, pour une purge comme pour
une infusion, afin d'inclure la fin de l'écoulement en tasse. `?view=raw`,
`?view=calibrated` ou
`?view=both` (défaut) sélectionne les colonnes. L'endpoint retourne
`409 capture_active` jusqu'à la confirmation de `pump_pct=0` puis pendant ce
cooldown de cinq secondes; il retourne `404` avant toute capture terminée.
L'export est envoyé par morceaux, sans
construire le document entier en SRAM. L'image écran 0.2.67 produit le schéma
`coffeeflow.hf_capture.v2` avec les codes A0/A1, la température chaudière,
son âge et sa validité. L'outil de tracé accepte aussi les captures v1 et y
interprète `temperature_c` comme la température XDB401. Depuis 0.3.47, les
vues `calibrated` et `both` portent aussi `scace_temperature_c` : la dernière
température reçue de la sonde SCACE, en °C au centième, `null` si la sonde
n'est pas connectée ou si sa dernière mesure correcte date de plus de 300 ms
(bit6 des `flags`). Le schéma reste v2 : ce champ s'ajoute comme
`pressure_a2_raw`, et les outils ignorent les champs qu'ils ne connaissent
pas.

Le schéma `coffeeflow.hf_capture.v3` (profils d'infusion) ajoute, avant
`session`, `"firmware": {"screen": "…", "sensors": "…"}` (`sensors` vaut `null`
si sa version n'est pas connue) et, pour une infusion, `"profile"` : le profil
actif copié au départ de l'infusion, sous la forme d'un élément de `profiles`
dans `/config`. Les autres origines (purge, banc) portent `firmware` sans
`profile`. Le reste est celui du v2, et `download-hf` accepte les deux.

Depuis 0.4.27, toute capture v3 porte aussi, juste après `firmware`,
`"enclosure": {"temperature_c": 24.56, "humidity_pct": 42.9}` : le SHT40 du
boîtier de l'écran, relevé au départ de la capture. C'est l'air du boîtier,
pas celui de la pièce : le 1er novembre, son point de rosée était de 20,6 °C
contre 11,1 °C au salon, la vapeur de la machine y entre. La clé vaut `null` si la dernière lecture est en
erreur ou date de plus de deux secondes. Le schéma reste v3 : la clé
s'ajoute sans changer les autres.

Pour une capture `origin: brew`, l'export porte aussi une clé `session`, avant
`samples` : le déroulé de l'infusion guidée (ouverture, poids de la tasse, rinçage du porte-filtre, attente,
retrait et retour de la tasse, appui sur **démarrer**, durée sans balance),
en millisecondes relatives au début de la capture. Elle vaut `null` pour une
infusion directe et n'existe pas pour une purge. Le schéma reste v2 : les
outils ignorent les champs qu'ils ne connaissent pas. Champs et lecture dans
[wizard.md](wizard.md).

`coffeetool download-hf` télécharge la capture et conserve le JSON brut dans
`captures/YYMMDD-HHMMSS.json`. Le fichier peut ensuite être analysé par
d'autres outils ou tracé avec matplotlib :
`COFFEEFLOW_HTTP_TOKEN=… COFFEEFLOW_IP=… coffeetool download-hf`, puis
`uv run firmware/analysis/plot_hf_capture.py captures/YYMMDD-HHMMSS.json --output capture.png`.

Le Wi-Fi et le BLE tournent ensemble : la balance Acaia reste connectée
pendant les relevés HTTP, et `weight_g` y est une mesure vivante (voir
« Politique radio »).

---

## Module capteurs (XIAO ESP32-S3)

Le firmware tourne sur le seul cœur 0 (le second cœur n'est jamais démarré). Sa logique (bail, présence, verrou, chauffe, flash) est dans le crate hôte `sensors-logic`, que le crate Xtensa `sensors` enveloppe ; les sorties sont mises en état sûr avant toute autre initialisation.

Depuis la 0.4.16, le XIAO est enfiché sur la carte `pcb/sensors` (conception :
`pcb/sensors/sensors_design.md`), qui remplace le Grove Shield. **GPIO natif de
l'ESP32-S3**, pas le D-number Seeed (D6/D7 sont GPIO43/44, D8→GPIO7,
D9→GPIO8, D10→GPIO9) :

| Connecteur | Périphérique | Bus | D-number | GPIO natif |
| --- | --- | --- | --- | --- |
| — | TMP102 (0x48) et ADS1115 (0x49) sur la carte (J4, J5 et le DimmerLink sur `pcb/sensors` avant 0.5.0) | I2C | SDA D4, SCL D5 | SDA **GPIO 5**, SCL **GPIO 6** |
| J6 | Digmesa FHKSC 932-9525-B | impulsions, front descendant | D7 | **GPIO 44** |
| J3 | TJA1051T/3 de la carte | TWAI | TX D8, RX D9 | TX **GPIO 7**, RX **GPIO 8** |
| J7 | M5Stack Unit SSR | sortie GPIO | D10 | **GPIO 9** |
| J8 | Q3/Q2 → SSR chaudière Keysolu/Maxwell | sortie GPIO, active haut | D3 | **GPIO 4** |
| — | LED D2 de la carte | sortie GPIO, active haut | D1 | **GPIO 2** |
| J9 (combined) | Consigne de la pompe MPB003 (U8, voie 1) | LEDC 1 kHz, 14 bits | D0 | **GPIO 1** |
| J9 (combined) | Tachymètre de la pompe (U8, voie 2, suit le bleu) | impulsions, front descendant | D2 | **GPIO 3** |

**LED d'état.** Fixe pendant 1 s au démarrage. Ensuite, un défaut relevé au
démarrage la fait clignoter jusqu'au redémarrage suivant : **4 Hz** si le
TMP102 ou l'ADS1115 de la carte ne répondent pas (XIAO mal enfiché, bus I2C
en défaut). Sans défaut, elle s'allume
50 ms à chaque trame CAN reçue : éteinte, le bus est muet.

**Console.** Sur l'USB-C du XIAO quand un hôte y est branché, sinon sur
GPIO43 (non câblé).

**CAN Pal validé de bout en bout le 2026-09-09** (montage Grove Shield), après rework de la broche `SLNT`
(tirée au GND — le clone la laissait flottante sous les connecteurs rapportés,
d'où un mode Silent permanent). Un M5Stack Unit CAN avait servi de contournement pendant
l'investigation ; il n'est plus utilisé côté capteurs.

**Bus I2C.** Il ne porte plus que les puces de la carte : le TMP102 de la carte est lu pour `STATUS_ENCLOSURE`, et l'ADS1115 seulement au démarrage, pour la LED. Ses seules pull-ups sont les 4,7 kΩ de la carte (R13/R14). Ne pas utiliser les pull-ups internes de l'ESP32 à la place, ni empiler un second jeu. Accès sérialisé par mutex.

### SSR — vanne solénoïde

GPIO 9 (D10), HIGH = vanne ouverte, LOW = fermée. Le Unit SSR est zero-crossing (MOC3043) : pas d'ISR de passage par zéro, pas de timing. Défaut et repli : LOW, y compris au boot. Le 5 V du module vient de la Wago, pas du port Grove.

### Commande diagnostique de chaudière

Le matériel est câblé pour deux chemins : **GPIO 4 / D3** du XIAO → **Q3 (2N7002) puis Q2 (AO3401A)** de la carte → 5 V sur **J8** → entrée DC du **SSR chaudière Keysolu/Maxwell KS53 D-24Z20N-LQ** ; et **NTC G1/8** → pont alimenté en **3V3 / GND par le port Sensor AD du Waveshare** → **A0/A1 de l'ADS1115** sur son I2C. **HIGH sur GPIO 4 active la chauffe**, LOW l'arrête ; R19 garde la sortie coupée tant que le GPIO flotte. Jusqu'à la 0.4.15, le Grove Shield passait par un HW-399 sur GPIO 3, commande inversée. Schéma et calibration : [ntc_ads1115_calibration.md](ntc_ads1115_calibration.md).

Depuis v0.2.63, le firmware commande la chauffe via `SET_HEATING` pour une impulsion diagnostique de 1 à 30000 ms, sans renouvellement. Depuis v0.2.69, `SET_HEATING_POWER` porte une puissance de 0,0 à 100,0 % par pas de 0,1 % et un bail de 1500 ms, renouvelé par l'écran toutes les 500 ms. Le module capteurs réalise la modulation sur une période fixe de 1 s ; un renouvellement ne redémarre pas cette période. Depuis v0.3.30, l'écran peut demander une nouvelle période (flag `restart_window`) sur la première commande non nulle de la précharge et de l'écoulement d'une infusion ; sans lui, une hausse reçue après l'extinction du SSR attend la période suivante. Sous 10 %, il répartit des impulsions de 100 ms sur plusieurs périodes. GPIO 4 est mis à LOW (état inactif) dès l'initialisation des sorties, avant tout le reste, à l'expiration du bail, sur `STOP`, à la perte de présence et au début d'un flash ; il passe à HIGH pour chauffer. Avant l'initialisation logicielle, notamment durant reset, R19 tient la grille de Q3 basse. Le SSR existant dans `STATUS_ACTUATORS` reste celui de la **vanne**. `temperature_raw` concerne le **XDB401** ; `temperature_c` dans `/telemetry` concerne la NTC chaudière depuis l'image écran 0.2.67.

`POST /action` accepte `{"action":"set_heating","on":true,"duration_ms":1000}` puis `{"action":"set_heating","on":false}`. La réponse confirme l'acceptation ; `GET /telemetry` expose `heating.requested`, `heating.on` (`null` sans écho frais), `heating.freshness`, `heating.capable` et le bail restant. `set_brew_actuators` utilise `pump_pct` et `ttl_ms`, `set_actuators` `pump_pct` seul (son ancien champ `dimmer` est retiré en 0.5.0). Il n'y a plus d'action `ResetDimmer` / `RecalibrateDimmer` ni d'émission de `DIMMER_COMMAND` : l'écran ne parle plus au DimmerLink. Le statut d'action `dimmer_not_ready` est devenu `pump_not_ready`.

Revue des noms dans le code actuel :

| Endroit | Nom actuel | Sens actuel | Nom conseillé pour l'extension |
| --- | --- | --- | --- |
| `firmware/rust/sensors-logic/src/machine.rs`, `firmware/rust/sensors/src/board.rs` | `valve_open`, `apply_valve()`, `set_valve()` | relais de vanne R4 | chauffage séparé sur L2 (`set_heater()`) |
| `firmware/rust/protocol/src/messages.rs` | `StatusActuatorsPayload::valve_open` | état de la vanne | octet CAN 0 conservé |
| `firmware/rust/protocol/src/messages.rs` | `SetPayload::pump_pct` | puissance de pompe | octet CAN 0 conservé |
| `firmware/rust/sensors-logic/src/machine.rs` | `pump_pct`, `set_pump_duty()` | niveau de pompe et sortie PWM de la pompe à engrenage | DimmerLink retiré avec la carte combined |
| `firmware/rust/screen-core/src/snapshot.rs` | `valve_open`, `pump_pct`, `heater_on` | vanne, pompe et chaudière | `dimmer_pct` supprimé (0.5.0) |
| HTTP (`firmware/rust/screen-core/src/http.rs`) | `set_brew_actuators` et `set_actuators` avec `pump_pct` | commande de pompe | champ `dimmer` de `set_actuators` retiré (0.5.0) |

`on_set()` (`sensors-logic`) déduit l'état de la vanne de `payload.pump_pct > 0`. Le chauffage utilise sa propre commande et son propre état. Les octets des messages CAN existants et les champs HTTP historiques gardent leur sens.

### Dimmer — pompe

*Historique : le DimmerLink de la carte `sensors` d'origine. Depuis 0.5.0, la pompe à engrenage de la carte `combined` est pilotée par une sortie PWM locale ; l'écran n'émet plus `DIMMER_COMMAND` (type réservé) et lit le tachymètre par `STATUS_PUMP`.*

DimmerLink en I2C, pas UART. Le Cortex du module gère le passage par zéro et le triac ; le XIAO n'écrit que des registres.

- `0x10` niveau, 0–100 % — la seule commande du cycle d'infusion
- `0x00` statut et `0x02` erreur sont remontés dans `STATUS_ACTUATORS` pour que l'écran affiche « dimmer pas prêt » ou une erreur réelle au lieu de ne rien faire silencieusement. La fréquence secteur (`0x20`) reste informative et n'est pas un flag de santé.

**Sans secteur sur le dimmer, le module reste en `Calibrating...`** et refuse toute écriture. La commande `0x03` bascule le dimmer en UART **et l'écrit dans son EEPROM** : à ne jamais appeler depuis le firmware. Le seuil de calage de la pompe vibratoire est une calibration, mesurée sur la machine, stockée côté écran — pas une constante dans le source.

Code de banc existant : `../tests/test_rbi2c.py`.

### Débitmètre

Digmesa 932-9525-B, buse 1,00 mm, **2382 impulsions par litre** (0,42 ml par impulsion), collecteur ouvert NPN. Le filtre de la carte (R15 1 kΩ vers 3,3 V, C12 10 nF vers GND) fournit un front descendant 3,3 V sur GPIO 44 (D7) ; pull-up interne éteinte. Une interruption GPIO incrémente un compteur 32 bits et mémorise l'horodatage du dernier front. GPIO 44 est aussi le RX par défaut de l'UART0 : le firmware le passe en fonction GPIO avant d'installer le gestionnaire d'interruption (voir « Pièges connus » dans `firmware-build.md`).

**Le module capteurs ne calcule ni volume ni débit.** Il publie le compteur cumulé et la date de la dernière impulsion ; l'écran en dérive tout, avec le facteur K et la courbe de correction qu'il détient. Trois raisons :

- un compteur cumulé est idempotent : une trame perdue ne coûte rien, un delta perdu est un volume perdu pour toujours ;
- recalibrer devient rétroactif sur les shots déjà enregistrés ;
- l'horodatage du dernier front donne la période inter-impulsion réelle, indépendamment de la fréquence de publication.

**Ce que ce capteur peut et ne peut pas faire.** À 1–2 ml/s en extraction, il sort 2,4 à 4,8 impulsions par seconde. Un débit à ±10 % demande une dizaine d'impulsions, donc **~4 s de moyennage à 1 ml/s**. C'est un totaliseur de volume, pas un capteur de débit temps réel : il ne peut pas être la boucle rapide d'un flow control. Les signaux rapides sont la pression (50 ms) et le poids Acaia (10 Hz).

Le capteur est **en amont de la pompe** (3 bar de tenue), dans la ligne qui va de l'adaptateur du réservoir à la pompe en passant par le filtre.

**L'OPV ne renvoie pas au réservoir**, elle renvoie à l'entrée de la pompe, sur l'adaptateur qui presse contre la soupape de fond du bac. Le débitmètre est donc dans la boucle de recirculation, et il mesure le **débit de la pompe**, pas le débit net tiré du réservoir. Conséquence, et c'est la bonne :

- **OPV fermée** — toute la sortie de la pompe traverse la galette. Débit pompe = débit d'infusion, le capteur lit exactement ce qu'on veut.
- **OPV ouverte** — le capteur compte en plus l'eau recirculée, et il sur-lit.

Avec l'OPV réglée à 11 bar pour un fonctionnement à 9 bar, **elle ne s'ouvre jamais pendant une extraction**. Le seul régime où la lecture ne veut plus rien dire est la purge de backflush, où on ne mesure rien de toute façon. Un flow control fondé sur le débit reste donc légitime ; ce qui le limite est la résolution du capteur (ci-dessus), pas la plomberie. Voir `debitmetres.md`.

### XDB401 — pression

La pression vient d'un XDB401 **analogique** 0–12 bar (0,4–2,4 V, sortie non
ratiométrique), alimenté en 3,3 V. Mesure entre la pompe et la chaudière, en amont de la
vanne solénoïde. De 0.3.46 à 0.4.17, l'écran la lisait sur **A2 de son ADS1115** ;
depuis 0.4.18, la sonde est branchée sur **J10 de la carte des capteurs**, côté arrivée
d'eau froide et loin des câbles AC. L'ADS1115 de cette carte (U6, 0x49) convertit AIN1 en
continu, avec la même pleine échelle (±4,096 V) et la même cadence que l'ancien A2 :
l'écran demande `STATUS_PRESSURE` toutes les 100 ms et applique la même calibration au
code reçu. L'A2 de l'écran reste lu, pour le diagnostic seulement.

- **Conversion** : `bar = (A2 − 3167,3) × 0,00075`, soit la pente d'usine de 6 bar/V
  (`firmware/rust/screen-core/src/calibration.rs`). Le zéro a été lu sonde à l'air libre : la
  pression est relative. En panier aveugle, la pente d'usine rend le plateau de l'OPV à
  0,6 % de l'ancien XDB401 I2C : les consignes et captures antérieures restent
  comparables.
- **Cadence et filtrage** : la sonde est convertie à **16 SPS**. La conversion intègre 62,5 ms,
  soit ~3 impulsions de la pompe vibrante ; à 128 SPS, l'ondulation de la pompe ajoutait
  jusqu'à ±0,2 bar. Les capteurs publient le dernier code toutes les 100 ms.
- **Validité** : `pressure_valid` suit le bit0 du dernier `STATUS_PRESSURE` : code entre
  0,279 et 2,60 V, soit −0,70 bar en bas. J10 n'a pas de pull-down : une entrée débranchée flotte et peut passer
  pour une sonde. La fraîcheur se juge sur la période de 100 ms. La boucle de pression tient la dernière mesure
  valide 300 ms au plus.
- **Pression négative au repos : normale.** Circuit fermé, l'eau de la chaudière qui
  refroidit se contracte et tire le circuit sous la pression atmosphérique : la sonde lit
  par exemple −0,47 bar (code 2534, 0,317 V). Ouvrir la vanne solénoïde la ramène à 0 bar
  (code ~3170). Une pression négative n'indique donc ni une sonde absente ni un défaut de
  câblage. Le plancher physique est −1 bar, soit le code ~1834 (0,23 V).
- La sonde analogique ne donne pas de température.

---

## Module écran (Waveshare ESP32-S3-Touch-LCD-4.3)

Dalle RGB 800 × 480, tactile GT911, 16 Mo de flash, 8 Mo de PSRAM, TJA1051T/3 intégré. CAN sur GPIO 20 TX / 19 RX (broches USB natives D+/D-, basculées vers le transceiver par le mux quand `CAN_SEL` est haut). `CAN_SEL` est l'EXIO5 du CH422G et **doit être tenu haut**, sinon le transceiver n'est pas sélectionné (cette ligne est aussi USB_SEL, actif bas). Notes de bring-up CH422G / GT911 : `../tests/screen/hello_waveshare/`.

Depuis v0.2.64, le reset du tactile maintient `TP_IRQ` (GPIO 4) à LOW pendant `TP_RST` pour fixer l'adresse I²C du GT911, comme dans l'exemple Waveshare. En cas d'échec à l'initialisation, `screen` essaie les deux adresses possibles puis réinitialise seulement le tactile et réessaie. La télémétrie publie `inputs.touch_ready` et `inputs.touch_press_count` : une pression physique doit incrémenter ce compteur avant de confirmer une nouvelle image. Après le flash OTA de la v0.2.64, le tactile a fonctionné dès le redémarrage et trois pressions ont été comptées.

Quatre travaux concurrents, qui ne sont pas chauds en même temps :

| Travail | Quand ça compte |
| --- | --- |
| UI Slint | toujours, surtout pendant une infusion |
| Client BLE → Acaia Lunar | pendant une infusion (poids) |
| Client BLE → sonde SCACE | campagnes de mesure seulement (`scace.enabled`) |
| CAN → capteurs | pendant une infusion (commandes + télémétrie) |
| Wi-Fi / HTTP | configuration, flash, envoi du shot en fin de cycle |

Code de référence pour le protocole Acaia (cadrage des trames, décodage
poids/temps/boutons, heartbeat obligatoire) : `reference/acaia-ble/`.
C'est du code Arduino-ESP32 d'un projet antérieur, à ne pas compiler tel
quel : le client Rust est dans `firmware/rust/screen/src/ble` et le décodage
Acaia dans `firmware/rust/screen-core/src/acaia.rs`. Voir le `README.md` du
dossier pour ce qui est réutilisable et ce qui ne l'est pas.

### Sonde SCACE

Depuis 0.3.47, l'écran est client BLE de deux périphériques à la fois : la
balance et la sonde. Le client est écrit sur trouble-host
(`firmware/rust/screen/src/ble`) ; la politique de scan est dans
`firmware/rust/screen-core/src/ble_policy.rs`, testée sur l'hôte.

Le scan ne prend jamais plus de la moitié du temps radio (fenêtre = moitié de
l'intervalle) : intervalle 60 ms, fenêtre 30 ms. Politique de scan :

| Situation | Scan |
| --- | --- |
| Balance absente | 60/30 ms, actif, sans déduplication, jusqu'à la trouver ; il trouve aussi la sonde |
| Balance connectée, sonde voulue (`scace.enabled`) et absente | passif, dédupliqué, fenêtre de 1 s toutes les 10 s, hors cycle |
| Infusion ou purge en cours, balance connectée | aucun |
| Connexion en cours | aucun (une seule connexion à la fois) |
| Mode provisioning (pas d'identifiants Wi-Fi) | BLE coupé |

Allumer la sonde avant l'infusion : elle est trouvée en moins de 10 s.
`scace.enabled=false` arrête toute recherche et coupe une sonde connectée.
L'écran ne garde que la température et l'état (pas les codes ADS1115 : la
sonde est calibrée par ailleurs). Codes `LOG` : `SCACE_FOUND`,
`SCACE_CONNECTED` (abonné), `SCACE_DISCONNECTED`, `SCACE_ERROR`.

La sonde n'est pas dans `/telemetry`. Pour un relevé en direct, le Mac lit la
sonde lui-même (`coffeetool telemetry --record --scace`) ; le Core2 accepte
l'écran et le Mac à la fois.

Répartition des cœurs : le **cœur 0** porte la recopie d'affichage (DMA du panneau RGB vers la SRAM interne), le rendu Slint et la logique (infusion, thermique, cœur de l'écran) ; le **cœur 1** porte la radio (BLE et Wi-Fi), le réseau et le propriétaire de la flash. Deux tas : SRAM interne pour la radio, PSRAM pour le reste. Le CAN est interruption + file, vidée par la tâche qui porte le protocole.

### Les capteurs vus depuis l'écran

Tout ce qui est mesuré est derrière une seule interface, quel que soit le transport : pression, température, débit et volume arrivent par CAN, le poids par BLE, mais l'algorithme d'infusion ne le sait pas.

Une source expose un échantillon `{ horodatage, valeur brute, validité }` ; la calibration est une couche au-dessus. Deux bénéfices directs :

- l'algorithme se teste sur le Mac, sans machine ;
- **le dump de l'outil de monitoring est le format de fixture des tests** : on enregistre un vrai shot, on le rejoue dans l'algorithme.

### Réseau

Les identifiants Wi-Fi sont saisis via un point d'accès temporaire et une page
d'accueil, puis stockés en **NVS** (pas d'EEPROM sur ESP32). Leur existence
définit le mode : absents → AP, présents → STA ; une panne STA ne réactive
jamais l'AP, seul « oublier le réseau » efface explicitement les identifiants.
Ils n'apparaissent jamais dans le source. Un secret HTTP partagé vit dans un
fichier non commité, `firmware/rust/screen/secrets.rs` (ignoré par Git ;
`secrets.example.rs` est versionné), utilisé en `Authorization`. Le mot de
passe WPA2 du point d'accès de provisioning y est aussi. Sans ce fichier, le
build utilise l'exemple mais désactive l'authentification HTTP et le
provisioning : le jeton `CHANGE_ME` n'autorise aucune requête, et l'écran peut
encore rejoindre une STA existante sans exposer HTTP. Le serveur est en HTTP,
pas HTTPS : le secret évite juste que le LAN soit un jouet. Il y a quatre
workers HTTP et trois sessions WebSocket au plus ; le cadrage borné rejette
les longueurs ambiguës, les en-têtes dupliqués et le chunked. Le WebSocket
n'accepte aucune injection CAN et une session trop lente est fermée sans
retenir le bus.

Chaque worker recrée sa socket d'écoute toutes les secondes pour suivre la
bascule entre point d'accès et STA. Une connexion en pleine poignée de main
à cette échéance est menée à terme (2 s au plus) au lieu d'être abandonnée.
Après la réponse, le worker envoie son FIN et attend que le client ferme
(3 s au plus) ; il n'envoie un RST qu'à un client qui ne ferme pas. Jusqu'à
0.4.6, un RST suivait chaque réponse, et environ une requête sur 1 000 à
5 Hz échouait en `Connection reset by peer`.

Une seule socket écoute à la fois : un worker garde le verrou d'écoute
jusqu'à la fin de la poignée de main, puis le passe et sert sa connexion en
parallèle des autres. smoltcp confie un SYN à toute socket en écoute, même
quand une autre est déjà en `SynReceived` pour ce client. Jusqu'à 0.4.7, un
SYN retransmis par le client (macOS en renvoie toutes les 30 ms) pouvait
ouvrir une seconde connexion, avec un autre numéro de séquence initial, qui
répondait à la requête par un RST.

Première mouture de l'API :

- `GET` — dernière télémétrie (pression, température, débit, volume, pompe, SSR) plus ce que l'écran sait seul (poids, état d'infusion)
- `GET /hf-capture` — dernière capture haute fréquence, seulement après arrêt confirmé
- `POST /action` — actions, dont le niveau de pompe
- `POST` image firmware, avec destination **screen** ou **sensors**
- `GET` / `POST` **`/config`** — toute la configuration en un seul objet JSON, voir ci-dessous
- WebSocket — miroir de tout le trafic CAN, brut. C'est le sniffer une fois les cartes en boîte.

#### L'heure vient du réseau, et ne sert jamais à mesurer

L'ESP32-S3 n'a **pas de pile de sauvegarde** : son RTC ne compte que sous
tension. Comme la machine est coupée à l'interrupteur entre deux sessions,
l'heure murale n'est pas décalée au démarrage suivant, elle est **absente**.
Elle est obtenue par **SNTP une seule fois, à l'association Wi-Fi**, avec le
fuseau suisse et ses règles d'heure d'été figés dans le firmware. Pas de
resynchronisation périodique : sur une session d'une trentaine de minutes, la
dérive de l'oscillateur RC du domaine RTC ne gêne rien.

**Tout ce qui mesure une durée utilise l'horloge monotone, jamais l'heure
murale** : chronomètre d'infusion, phases, bail, péremption des valeurs,
temporisateur d'invalidation OTA, seuils de veille. L'heure murale ne sert qu'à
*étiqueter* — un shot, un événement. La raison est concrète : l'association
Wi-Fi peut aboutir à n'importe quel moment, y compris en plein shot, et le pas
SNTP qui suit décalerait ou ferait reculer tout chronomètre qui s'y appuierait.

Tant qu'aucune synchronisation n'a abouti, un indicateur « heure connue » reste
faux et **rien n'affiche ni n'horodate avec une heure fausse**.

#### Envoi des shots vers `coffeetracker`

**Hors phase 6**, mais les décisions ci-dessous se prennent avant, parce
qu'elles coûtent cher à rattraper. **`coffeetracker`** — dépôt séparé, hors de
ce projet, dont il faut demander l'accès plutôt que le chercher — est un
magasin de shots déjà en service : FastAPI, un fichier JSON par shot,
`Authorization: Bearer` sur les écritures — le **même schéma que l'API de
l'écran**, avec les rôles inversés. C'est la première fois que l'écran est
*client* HTTP et pas seulement serveur.

- **La machine envoie `brewed_at`, en epoch Unix (ms, UTC).** Le backend
  horodate aujourd'hui à la réception (`received_at`) parce que le M5Core2 qui
  l'alimente n'a pas d'horloge. Il garde ce champ tel quel ; `brewed_at`
  s'ajoute et fait autorité quand il est présent. Les shots déjà stockés et le
  M5Core2 continuent de fonctionner sans rien changer.
- **L'horodatage est pris au *départ* du shot**, converti depuis l'horloge
  monotone à cet instant, et transporté avec lui. Il reste donc correct même
  si l'utilisateur attend avant l'envoi.
- **Une seule dernière infusion est conservée, en PSRAM uniquement.** L'écran
  la montre avant envoi (heure, durée, poids) afin que l'utilisateur sache ce
  qui partira. Un envoi accepté l'efface ; une coupure, un redémarrage ou une
  nouvelle infusion la remplace. Il n'y a ni tampon persistant, ni réessai,
  ni historique : sans réseau ou sans geste explicite d'envoi, l'infusion est
  simplement perdue.
- **L'URL et la clé du serveur vivent dans la configuration**, la clé en
  écriture seule — jamais renvoyée par `GET /config`, comme le mot de passe
  Wi-Fi.
- **Ne jamais réécrire les champs déclarés du profil avec des mesures.**
  `brew_temp_c` et `pressure_bar` du profil `coffeetracker` sont des valeurs
  *saisies par l'opérateur*, pas des mesures. L'écran, lui, aura la pression et
  la température **mesurées**. Les faire arriver sous les mêmes noms
  changerait le sens de ces colonnes au milieu du jeu de données, et rendrait
  incomparables les shots d'avant et d'après. Les mesures s'ajoutent sous
  leurs propres noms.

Le Wi-Fi reste actif pendant l'infusion (voir « Politique radio ») ; l'envoi a
donc lieu après le cycle, comme le dit le tableau des travaux concurrents, et
non pendant.

#### `/config` — toute la configuration en un objet JSON

**`GET /config` renvoie l'intégralité des réglages d'usage, `POST /config` le
remplace.** Rien de configurable ne doit exister uniquement dans l'écran
tactile : réglages d'infusion, profils, seuils de veille. Les calibrations ne
sont pas modifiables à l'exécution : le protocole hôte les écrit dans
`firmware/rust/screen-core/src/calibration.rs`, versionné avec l'image écran. Deux raisons, et
la première suffirait :

- **Sauvegarde et restauration depuis un hôte distant.** Ces valeurs vivent en
  NVS sur une carte qu'on aura fermée dans la façade. Un `curl > config.json`
  les rend récupérables.
- **Régler autre part qu'au doigt.** Les calibrations sont faites rarement par
  un protocole de mesure hôte et nécessitent de toute façon un build/flash ;
  elles ne justifient pas une UI ou un format NVS de courbes prématuré.

Règles qui rendent ça utilisable plutôt que dangereux :

- **`POST` partiel accepté** : les clés absentes gardent leur valeur. Une
  restauration complète est simplement un `POST` de tout l'objet.
- **Validation avant écriture, tout ou rien.** Chaque valeur est bornée
  (mêmes bornes que l'UI, voir `ui.md`) ; une seule clé hors bornes rejette
  l'objet entier avec `400` et le nom de la clé fautive. On n'écrit jamais une
  configuration à moitié appliquée en NVS.
- **`version` obligatoire en tête de l'objet**, incrémentée à chaque
  changement de schéma. Un `POST` d'une version inconnue est refusé plutôt
  qu'interprété de travers — un fichier de sauvegarde vieux d'un an ne doit
  pas pouvoir écrire une calibration dans le mauvais champ.
- **Les identifiants Wi-Fi n'y sont pas.** Ni en lecture, ni en écriture : ils
  restent au provisioning. Une sauvegarde de configuration ne doit pas
  contenir un mot de passe en clair, et un objet restauré ne doit pas pouvoir
  couper l'écran du réseau.
- **Refusé pendant une infusion ou une purge** (`409`) : on ne change pas les
  bornes sous les pieds de l'algorithme qui tourne.
- L'UI relit la configuration après un `POST` accepté — l'écran affiche
  toujours ce qui est réellement en NVS, jamais une copie divergente.

```json
{
  "version": 14,
  "active_profile": "single espresso",
  "brew": { "target_weight_g": 22.0, "stop_lead_g": 0.5, "target_flow_g_s": 0.0, "target_time_s": 27, "target_pressure_bar": 9.0, "pump_pct": 100 },
  "heating": { "enabled": true, "brew_temperature_c": 91.0, "brew_preheat_time_s": 8.0 },
  "filling": { "time_s": 10, "pressure_bar": 0.8, "pump_pct": 70 },
  "preinfusion": { "time": true, "weight": true, "time_s": 4, "pump_pct": 50 },
  "purge": { "pump_pct": 80, "max_s": 10 },
  "ui": { "standby_after_s": 1800 },
  "scace": { "enabled": false },
  "profiles": [
    {
      "name": "single espresso", "dose_g": 8.0, "basket": "LM1 41 mm",
      "brew": { "target_weight_g": 22.0, "stop_lead_g": 0.5, "target_flow_g_s": 0.0, "target_time_s": 27, "target_pressure_bar": 9.0, "pump_pct": 100 },
      "heating": { "brew_temperature_c": 91.0, "brew_preheat_time_s": 8.0 },
      "filling": { "time_s": 10, "pressure_bar": 0.8, "pump_pct": 70 },
      "preinfusion": { "time": true, "weight": true, "time_s": 4, "pump_pct": 50 }
    }
  ]
}
```

`scace.enabled` (schéma 10, écran 0.3.47) autorise la recherche et la
connexion BLE de la sonde SCACE (voir « Sonde SCACE »). Il n'a pas d'écran de
réglage : `coffeetool set scace on|off`. Défaut `false`, et
`false` après la migration du schéma 9.

**Profils (schéma 11, réglages d'arrêt au schéma 12).** Un profil regroupe les réglages d'une façon d'infuser
(`brew`, `heating.brew_temperature_c` et `brew_preheat_time_s`, `filling`,
`preinfusion`) et une recette : `name`, `dose_g`, `basket`. Les
sections en tête du document restent la configuration effective, machine plus
profil actif : un script qui lit ou écrit `brew.target_weight_g` agit sur le
profil actif, comme avant. `heating.enabled`, `purge`, `ui` et `scace` sont
propres à la machine. `profiles` donne la liste complète, de 1 à 4 profils ;
`active_profile` nomme l'actif. Règles de la recette :

- `name` : 1 à 20 caractères, unique, sans espace en tête ni en fin ;
- `basket` : 0 à 24 caractères, texte libre ;
- `dose_g` : `0` (non renseignée) ou 3,0 à 30,0 g, au dixième ;
- caractères admis dans les deux textes : ASCII imprimable et
  `°µéèêëàâäçîïôöùûüÿœæÉÈÀÇŒ`.

`brew.target_pressure_bar` descend à 4,0 bar (6,0 avant le schéma 11).

**Anticipation d'arrêt (schéma 12, écran 0.4.25).** `brew.stop_lead_g` (0 à
20 g, au demi-gramme, défaut 1,0) est l'avance de l'arrêt de la pompe sur le
poids cible : la pompe s'arrête à `brew.target_weight_g - brew.stop_lead_g`, et
le café qui coule encore finit la tasse. La section `rampdown` (mode, avances
en temps et en poids, chute de pression) est retirée : l'état de fin
d'infusion qu'elle déclenchait ne commandait rien. La migration reprend
l'ancien `lead_weight_g` comme `stop_lead_g`, sauf si l'ancien mode était
`weight` (la pompe s'arrêtait alors à la cible) : `stop_lead_g` vaut 0. Une
sauvegarde du schéma 11 est refusée par `POST /config` (`version`) : elle ne se
restaure plus telle quelle.

**Écran au repos seul (schéma 13, écran 0.4.26).** `ui.dim_after_s` est
retiré : l'écran ne s'assombrit plus. Il est sur secteur, et l'écran assombri
demandait un appui de réveil avant chaque action. Seul l'écran « au repos »
reste, après `ui.standby_after_s` (300 à 3600 s, par pas de 300, défaut
1800) ; un appui le réveille, sans agir sur l'écran qu'il cachait. La
migration garde le reste de la configuration et les profils tels quels. Une
sauvegarde du schéma 12 est refusée par `POST /config` (`version`).

**Cible débit (schéma 14).** `brew.target_flow_g_s` est le débit visé en tasse
après la première goutte, en g/s. `0` (défaut, y compris pour chaque profil
existant et chaque nouveau profil) désactive la régulation au débit : la
pression reste à `brew.target_pressure_bar`, comme avant. Sinon 0,5 à 3,0 g/s,
par pas de 0,05 ; 0,25, 1,33 ou 3,05 sont refusés (`brew.target_flow_g_s`, ou
`profiles[i].brew.target_flow_g_s`). Le champ est obligatoire dans chaque
élément de `profiles`. La migration depuis le schéma 13 met `0` partout et
garde le reste ; une sauvegarde du schéma 13 est refusée par `POST /config`
(`version`). Sur l'écran, la tuile « cible débit » affiche « aucune » à 0.

La capture HF porte la cible dans `profile.brew.target_flow_g_s` et, dans chaque
échantillon, `pressure_setpoint_bar` : la consigne de pression effective de la
régulation d'infusion, 0 hors infusion. Le schéma reste v3 : les champs
s'ajoutent, et les outils d'analyse acceptent les captures sans eux.

Depuis 0.5.14, la régulation au débit ne prend la main qu'une fois la première
goutte vue **et** la pression montée à 90 % de `brew.target_pressure_bar`
(8,1 bar pour 9 bar) ; démarrée, elle la garde jusqu'à l'arrêt. Une galette
qui n'atteint pas ce seuil reste en pression seule. La consigne qu'elle
déplace ne descend plus sous les 2/3 du plafond (6 bar pour 9 bar ; 1 bar
avant). Raison : la galette se comprime sous la pression et perd sa
résistance quand la pression baisse ; le 24/11, à 1,40 g/s, la consigne est
descendue de 7 à 4,4 bar et la résistance de 4,4 à 3,3 bar·s/g, alors qu'en
pression seule vers 8,8 bar elle reste stable.

Chaque échantillon porte aussi, depuis 0.5.14, `regulation` : `none` hors
infusion, `ramp` (rampe de démarrage, ou pompe au plafond avant que le PI de
pression prenne la main), `pressure` (PI, consigne au plafond), `flow`
(régulation au débit) ou `flow_floor` (régulation au débit retenue par le
plancher) ; et `cup_flow_g_s`, le débit en tasse estimé par la régulation au
débit (balance sur 1,5 s et Digmesa, corrigés de la compliance du circuit),
au centième, `null` sans cible débit, hors infusion ou tant que la fenêtre
est trop courte. Le schéma reste v3.

Depuis 0.5.20, les vues `calibrated` et `both` ajoutent `weight_mean_g`,
`weight_std_g` et `weight_conversions` : moyenne, écart-type de population et
nombre des conversions de la cellule du bac reçues depuis l'échantillon
précédent (≈ 4 à 40 SPS pour un pas de 100 ms). Avec l'Acaia ou sans
balance, `weight_conversions` vaut 0 et les deux autres `null`.

Depuis 0.5.20 aussi, avec la cellule du bac, le poids affiché, celui du
guide et celui que lit la machine (arrêt sur la cible, débit en tasse de la
régulation) sont la moyenne des 4 dernières conversions (100 ms à 40 SPS),
comme `weight_g` de la capture ; avant, la dernière conversion seule. Le
bruit se divise par ≈ 2 si les conversions sont indépendantes, pour ≈ 38 ms
de retard, ≈ 0,05 g de plus en tasse à 1,4 g/s. La tare et la calibration
gardent leurs propres moyennes de 20 et 80 conversions. Choix à revoir sur
`weight_std_g` des premières captures.

`GET` renvoie l'objet ci-dessus : un `curl > config.json` sauvegarde tous les
profils. Le `POST` reste partiel et tout ou rien. Il s'applique dans cet ordre,
quel que soit l'ordre des clés du document :

1. `profiles`, s'il est présent, remplace la liste entière. Chaque élément doit
   être complet ; un élément incomplet est refusé avec le champ manquant
   (`profiles[2].brew.pump_pct`).
2. `active_profile`, s'il est présent, choisit le profil par son nom. Sinon le
   profil actif est retrouvé par son nom dans la nouvelle liste ; s'il n'y est
   plus, le `POST` est refusé (`400`, champ `active_profile`).
3. Les sections en tête s'appliquent : les champs machine à la machine, les
   champs de profil au profil actif retenu à l'étape 2.

Le `POST` d'un `GET` est donc neutre. Refus `400` avec le champ fautif :
`profiles` vide ou de plus de 4 éléments, `profiles[i].name` en double ou hors
règle, `profiles[i].basket` hors règle, `active_profile` inconnu. Comme pour
le reste, `409` pendant une infusion ou une purge, et `version` (11)
obligatoire : une sauvegarde du schéma 10 ne se restaure pas telle quelle.

La migration 10 → 11 fait de la configuration lue l'unique profil « single
espresso » (dose 8,0 g, panier « LM1 41 mm »), actif. Une NVS vierge démarre
avec le même profil. À l'écran, on choisit le profil actif et on règle ses
valeurs ; on crée, renomme, supprime les profils avec `coffeetool profile`
(`list`, `add`, `rename`, `set`, `rm`, `use`), qui relit `/config`, modifie la
liste et la renvoie entière. Les réglages d'infusion d'un profil se changent à
l'écran, profil actif, ou par `config restore`.

Chaque changement de schéma migre les versions précédentes ; un champ dont le
sens change (par exemple un seuil absolu devenu relatif) revient à son défaut
plutôt que d'être converti.

**Fin du remplissage (schéma 9, écran 0.3.40).** Le remplissage se termine
quand la pression valide reste au moins 150 ms (deux paquets à 100 ms) à
`filling.pressure_bar`, après une garde de 1 s. Défaut **1,0 bar**, plage 0,3
à 2,0 bar. `filling.time_s` n'est qu'un secours (débitmètre ou capteur
défaillant, galette absente) : défaut 10 s, plage 1 à 20 s. Pourquoi un seuil
absolu : une montée de +0,10 bar au-dessus du plancher (schéma 8) arrêtait le
remplissage vers 14–16 ml, avant que la galette soit mouillée. Sur les 14
infusions du 26 septembre au 4 octobre, 1 bar arrive entre 23,5 et 30,7 ml,
quelle que soit la mouture ; la pression au repos (jusqu'à 1,44 bar) retombe
pendant la garde, et un paquet isolé est écarté par la confirmation. Si la
première goutte tombe systématiquement pendant le remplissage et que la
pré-infusion disparaît, baisser le seuil.

Les essais de seuil et de puissance de pré-infusion sont suivis dans
[journal-infusions.md](journal-infusions.md).

**Pré-infusion.** Elle se termine au temps, ou dès la première goutte
(+0,1 g depuis le début de la pré-infusion, écran 0.5.18 ; depuis le début
du remplissage avant : la vibration du remplissage à 100 % décalait la
cellule du bac de +0,6 g le 26/11 et sautait la pré-infusion). Depuis
0.5.20, avec la cellule du bac, la référence et la goutte se lisent sur la
moyenne glissante des 10 dernières conversions (250 ms à 40 SPS) : une
conversion isolée varie de ±0,1 g au repos, autant que le seuil, et a
terminé la pré-infusion du 29/11 à 13 h 19 après 2,48 s, 3,3 s avant la
vraie goutte. Avec l'Acaia, la lecture reste brute. La sortie par pression a été retirée
(schéma 8) : la pression n'a jamais dépassé 1,26 bar en pré-infusion. Le
défaut de `preinfusion.pump_pct`, 35 %, est une pause sous le seuil de débit
de la pompe, vanne ouverte. La rampe part de
`max(preinfusion.pump_pct, kMinimumBrewPumpPct)`.

**Montée et plateau d'infusion (écran 0.5.6).** La rampe monte la commande
par pas de 5 % en 2,5 s jusqu'à `brew.pump_pct`. Le régulateur prend la main
aux 2/3 de `brew.target_pressure_bar`, en reprenant la commande courante
(depuis 0.5.21 et la MPB015 : Kp = 6 %/bar, Ki = 4,5 %/(bar·s) ; 15 et 3 sur
la MPB003). Il calcule une commande à chaque nouvelle
mesure de pression (≈ 100 ms ; 200 ms fixes avant 0.5.5). **Pendant la
montée seulement**, un terme dérivé sur la mesure, Kd = 0,75 %/(bar/s) (3 sur
la MPB003), retire
de la commande la pente de pression ; la pente se lit sur les deux derniers
intervalles de mesure, et ne compte pas s'ils dépassent 400 ms. Il s'éteint
à la première pente nulle ou négative une fois le régulateur actif, et ne
revient plus de l'infusion. L'écran envoie un `SET` dès que la commande
change, en plus du renouvellement du bail toutes les 100 ms.

Pourquoi : avec la MPB003, la pression monte de 6 à 9 bar à 6,7 bar/s sur
une galette serrée (15 novembre, pic à 9,92 bar en 0.5.4), et il passe 0,25 à
0,4 s entre une commande et son effet sur la pression. En 0.5.5, un terme
dérivé de 7,5 %/(bar/s) laissé en service sur le plateau entretenait une
oscillation de 7,3 à 9,7 bar, période 0,8 s, commande de 10 à 100 %
(16 novembre). Le gain et la coupure au premier sommet viennent de
`firmware/analysis/simulate_brew_pressure.py`, un modèle pompe + galette calé
sur ces deux infusions : pic de 9,0 à 9,3 bar sur la galette du 15/11 selon
le retard (0,25 à 0,4 s), contre 9,5 à 10,1 bar sans terme dérivé.

### Politique radio

**BLE et Wi-Fi tournent ensemble**, coexistence assurée par esp-radio. Cela
remplace la politique exclusive du firmware C++ (mode « machine » sans Wi-Fi,
mode « Wi-Fi » sans BLE et sans infusion).

- **Avec des identifiants Wi-Fi en NVS, l'écran est toujours en STA.** Il n'y
  a plus de mode Wi-Fi modal et l'**infusion est permise Wi-Fi actif**. HTTP
  garde ses refus `409` pendant infusion et purge (`/config`, `/firmware`) et
  ne peut jamais lancer d'infusion.
- **Icône Wi-Fi des réglages** : bascule ON/OFF du Wi-Fi pour la session, sans
  toucher au BLE. Non mémorisée : chaque démarrage remet le Wi-Fi ON.
  `/telemetry` publie l'état sous `network.radio_mode` (`wifi` ou `off`).
- **Sans identifiants** : point d'accès `CoffeeFlow-XXXX` (WPA2,
  192.168.4.1/24, DHCP) avec page de saisie, plein écran « connectez-vous au
  réseau `<SSID>` et entrez vos identifiants » par-dessus toute l'UI, **BLE
  coupé** pendant ce mode. Les identifiants enregistrés provoquent un
  redémarrage.
- **Une panne STA ne relance jamais l'AP** ; seul « oublier le réseau » le
  fait.
- **Scan BLE** : voir la table de « Sonde SCACE ». Au plus 50 % du temps radio.
- Le pont USB reste disponible dans tous les cas, et la balance reste connectée
  pendant les relevés HTTP.

Le **même flux de trames** sort en USB série sur l'image factory (voir plus bas) : un seul décodeur côté Mac pour les deux transports.

---

## Sécurité

Une surpression n'est pas un problème de firmware : **c'est l'OPV qui la traite**, mécaniquement. Réglage visé **11 bar**, fonctionnement normal à **9 bar** — en usage courant l'OPV ne s'ouvre jamais, sauf sur la purge de backflush. C'est ce qui autorise le module capteurs à transporter la pression sans la comprendre.

Ce que le firmware doit garantir, c'est qu'on ne laisse pas la vanne ouverte et la pompe à fond. Trois mécanismes distincts, qui ne se remplacent pas :

### 1. Bail sur commande (~500 ms)

Chaque `SET` porte un TTL. À l'expiration, le module capteurs remet SSR à 0 et la pompe à 0. L'écran qui rampe la pompe à 10 Hz renouvelle le bail sans y penser ; un écran **mort** coupe tout en un demi-tour de seconde.

C'est le mécanisme rapide, et le seul qui compte pendant un shot.

### 2. Présence (sonde uniquement en cas de silence)

Chaque nœud tient un `last_presence`. Toute trame valide attribuable au pair (adressée au nœud ou en broadcast) remet ce compteur à zéro. Après 1,5 s de silence, il entre dans `PRESENCE_CHECK`, envoie un `PING` toutes les 500 ms, puis déclare `PRESENCE_LOST` 1,5 s après le premier ping si aucune trame ne revient. Trois PING sans réponse ni autre trafic suffisent donc à conclure. Le PING est une sonde de silence, pas un trafic périodique redondant.

Perte de présence côté capteurs : arrêt du streaming, SSR bas, pompe à 0. Une carte seule sur la table pingue toutes les 1–2 s et ne voit jamais de pong : c'est le repos correct.

### 3. Plafond de temps de marche — 60 s, verrouillé jusqu'à coupure secteur

Si le SSR ou la pompe restent actifs **plus de 60 s d'affilée**, le module capteurs coupe tout (SSR bas, pompe à 0) et **reste dans cet état jusqu'à une coupure d'alimentation**. Il continue de répondre au ping et de publier son état, il refuse toute commande d'actionneur et le dit par un code `LOG`.

Ce mécanisme protège contre un écran **fou** (bug qui commande en boucle), là où le bail protège contre un écran **mort**. Il n'est donc **pas renouvelable** par une rafale de `SET`.

Détails qui font que ça tient :

- **Rearmement.** Le compteur est un temps d'activation continu, remis à zéro par un passage OFF → ON. Deux shots de 30 s ne déclenchent rien. Pour fermer la porte à un bug qui commuterait toutes les 59 s, le rearmement exige **au moins 2 s d'arrêt** — jamais un problème pour un usage humain.
- **Le verrou survit à un reset logiciel.** Il est tenu en mémoire RTC rapide et n'est levé que sur un vrai démarrage à froid (raison de reset `ChipPowerOn`). Une commande `RESET` venue du bus ne le lève pas : sinon l'écran fou l'effacerait lui-même.
- **Le gros bouton de façade est le reset.** Tout le mod est alimenté depuis l'interrupteur principal de la machine : couper la machine coupe le XIAO. La procédure de sortie de verrou est celle que n'importe qui applique déjà à une machine à café.
- **Ça vaut aussi pour la vanne.** La bobine OLAB fait 15 VA ; ouverte en continu elle mérite la même surveillance que la pompe. Même plafond.
- **Sauf la vanne de maintenance.** Ouverte par `MAINTENANCE_VALVE`, pompe à 0, elle n'entre pas dans le compteur : chaque ouverture est bornée à 30 s par `sensors` lui-même, et une vidange en demande plusieurs d'affilée sans 2 s de pause. Un écran fou qui la rouvrirait sans fin ne peut que vider la chaudière, chauffe interdite pendant toute l'ouverture.
- **60 s est aussi une limite matérielle.** La pompe vibratoire chauffe et finit par ouvrir son thermique. Aucun essai utile ne dure plus longtemps.

Le SSR est bas au boot, avant toute initialisation du CAN.

---

## Protocole CAN

**500 kbit/s, identifiants 11 bits, charge utile binaire, un seul message par trame — sauf le flash.**

TWAI est du CAN 2.0 classique : 8 octets par trame, pas de CAN FD. C'est trop peu pour de l'ASCII ; le texte se fabrique côté Mac, par un décodeur qui connaît les types. Le bus transporte des octets, pas des phrases.

### Identifiant

Le **type de message est dans l'ID**, pas dans la charge utile : l'ID est arbitré et filtré gratuitement, et les 8 octets restent disponibles pour les données.

```
bits 10..5   type   (64 valeurs) — valeur basse = priorité bus haute
bits  4..3   dest   (0 broadcast, 1 écran, 2 capteurs)
bits  2..0   src    (1 écran, 2 capteurs)
```

Le type **est** la priorité : pas de champ séparé. Un `STOP` gagne l'arbitrage contre un flash en cours, par construction.

À deux nœuds, le filtre d'acceptation ne sert à rien : pression 10 Hz + débit 5 Hz + actionneurs 2 Hz + ping ≈ 18 trames/s, soit ~0,5 % du bus. Accept-all, aiguillage sur le type. Un troisième nœud remettrait la question.

### Types

| Type | Message | Sens | Charge utile |
| --- | --- | --- | --- |
| `0x00` | `STOP` | S → X | vide |
| `0x01` | `SET` | S → X | actionneurs + bail |
| `0x02` | `RESET` | S → X | vide |
| `0x04` | `SET_HEATING` | S → X | commande chaudière + durée diagnostique |
| `0x06` | `SET_HEATING_POWER` | S → X | puissance chaudière par pas de 0,1 % + bail 1500 ms |
| `0x05` | `CONFIRM_SENSORS_OTA` | S → X | confirmation de nouvelle image |
| `0x07` | `MAINTENANCE_VALVE` | S → X | vanne seule, pompe à 0, durée ≤ 30 s (vidange) |
| `0x08` | `PING` | ↔ | identité + uptime |
| `0x09` | `PONG` | ↔ | identité + uptime |
| `0x10` | `REQSTATUS` | S → X | quoi, à quelle période |
| `0x20` | `STATUS_PRESSURE` | X → S | XDB401 brut |
| `0x21` | `STATUS_FLOW` | X → S | compteur d'impulsions |
| `0x22` | `STATUS_ACTUATORS` | X → S | état + santé |
| `0x23` | `STATUS_HEATING` | X → S | état chaudière + bail |
| `0x24` | `STATUS_ENCLOSURE` | X → S | température du boîtier des capteurs |
| `0x25` | `STATUS_PUMP` | X → S | tachymètre de la pompe : impulsions, tr/min, défauts |
| `0x30` | `LOG` | ↔ | code + arguments |
| `0x38` | `FLASH_CTRL` | ↔ | sous-commande |
| `0x39` | `FLASH_DATA` | ↔ | 8 octets bruts |

`PING` et `PONG` ont le même format de huit octets : nœud source, version
majeure/mineure/patch et uptime en secondes. Chaque nœud émet un `PING`
d'identité au démarrage; le récepteur met son instantané à jour puis répond
par `PONG`. Les images antérieures, qui émettent un `PING` DLC 0, restent
acceptées. La sonde de présence ne se déclenche qu'après silence : toute trame
valide du pair, y compris `REQSTATUS`, la réarme.

### Charges utiles

`SET` (0x01)

```
[0]     pump_pct    0..100 ; 0 demande l'arrêt, >0 l'activation
[1..2]  ttl_ms      uint16, 0 = défaut (500)
[3..7]  réservé
```

`PONG` (0x09)

```
[0]     nœud        1 écran, 2 capteurs
[1..3]  version     majeure, mineure, correctif
[4..7]  uptime_s    uint32
```

`REQSTATUS` (0x10)

```
[0]     type visé   0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25
[1..2]  periode_ms  uint16, 0 = arrêt
[3..7]  réservé
```

Une période par capteur, pas une fréquence globale : la pression et le débit n'ont pas les mêmes besoins. `0` au boot pour tous ; le module ne streame jamais spontanément. Le module impose un plancher de 100 ms à la pression et de 250 ms à `STATUS_ENCLOSURE`.

**Convention `flags` — bit0 « capteur valide ».** Chaque `STATUS_*` qui porte une lecture de capteur réserve un bit à la même question : est-ce que cette valeur vient d'être obtenue avec succès ? Le sens est générique, mais la capacité de détecter une absence ne l'est pas :

- **Pression** : depuis 0.4.18, bit à 1 si le code de l'ADS1115 sur J10 tombe dans la plage de la sonde (0,279–2,60 V, codes 2230–20800, soit −0,70 bar en bas). J10 n'a pas de pull-down : une entrée flottante peut passer pour une sonde.
- **Débitmètre (GPIO seul)** : pas de détection possible. Une simple entrée GPIO ne dit rien sur la présence du capteur, seulement sur les fronts qu'elle reçoit — ce bit reste **toujours à 1** sur `STATUS_FLOW`. L'absence se devine autrement, indirectement, par une absence d'impulsions *attendues* (`LOG FLOWMETER_SILENT`), pas par ce bit.
- **Boîtier (TMP102, I2C)** : détection réelle, le bit suit le succès de chaque lecture.
- **Pompe** : pas de bit « capteur valide » ; `STATUS_PUMP` porte « tachymètre vu depuis le démarrage », et le pilote est toujours présent (sortie PWM locale) — voir `STATUS_ACTUATORS` ci-dessous.

`STATUS_PRESSURE` (0x20) — format hérité du XDB401 I2C. Depuis 0.4.18, `pression brute` porte le code ADS1115 de AIN1 (sonde sur J10, ±4,096 V, 16 SPS), à convertir comme l'A2 de l'écran ; 0 et bit0 à 0 hors plage

```
[0..2]  pression brute      24 bits
[3..4]  température brute   16 bits
[5..6]  horodatage ms       uint16 (16 bits bas)
[7]     flags               bit0 capteur valide (détection I2C réelle), bit1 timeout conversion
```

`STATUS_ENCLOSURE` (0x24) — depuis 0.4.17, l'écran le demande à 1000 ms

```
[0..1]  température         int16, 1/16 °C (code 12 bits du TMP102)
[2..3]  horodatage ms       uint16 (16 bits bas)
[4]     flags               bit0 capteur valide
```

`STATUS_FLOW` (0x21)

```
[0..3]  impulsions          uint32 cumulé depuis reset
[4..5]  dernier front ms    uint16 (16 bits bas)
[6]     flags               bit0 capteur valide — toujours 1, absence non détectable en GPIO seul
[7]     réservé
```

`STATUS_ACTUATORS` (0x22) — accusé de réception d'un `SET`, et statut
individuel diffusable périodiquement par `REQSTATUS`

```
[0]     ssr                 0 | 1
[1]     pump_pct            0..100
[2..3]  bail restant ms     uint16
[4..5]  marche continue ms  uint16   (pour voir arriver les 60 s)
[6]     flags               bit0 verrou actif, bit1 pompe prête (FLAG_PUMP_READY : aucun défaut pendant le
                            cycle en cours ; ne tombe que pendant un cycle où la pompe a eu un défaut, et
                            revient à la fin du cycle), bit2 pilote de pompe présent (FLAG_PUMP_PRESENT :
                            toujours 1, une sortie PWM locale ne détecte pas la pompe), bit3 défaut pompe
                            (FLAG_PUMP_FAULT : tachymètre ou marche à sec, verrouillé jusqu'au prochain
                            SET parti de 0 ; l'écran lit le détail dans STATUS_PUMP),
                            bit4 vanne ouverte en maintenance, bit5 MAINTENANCE_VALVE pris en charge
[7]     réservé
```

Il n'y a pas d'acquittement séparé pour `SET` : l'écran compare ce qu'il a commandé à ce qui revient ici. Les commandes sont idempotentes, le dernier gagne ; le module n'empile pas de file de niveaux de pompe.

`STATUS_PUMP` (0x25) — depuis 0.5.0, l'écran le demande à 100 ms en profil actif et 1000 ms au repos, comme `STATUS_FLOW`

```
[0..3]  impulsions          uint32 cumulé depuis le démarrage (2 par tour)
[4..5]  tr/min              uint16, sur le dernier tour ; 0 sans front depuis 200 ms
[6]     flags               bit0 tachymètre vu depuis le démarrage, bit1 défaut de tachymètre,
                            bit2 marche à sec
[7]     réservé
```

Les capteurs envoient la mesure brute ; l'écran convertit avec `PUMP_TACH_PULSES_PER_TURN = 2` et `PUMP_ML_PER_TURN = 0.36` (MPB015, `screen-core/src/calibration.rs`). Le plancher de commande d'infusion `MINIMUM_BREW_PUMP_PCT` est de **15 %** (375 tr/min, 2,25 ml/s, sous la fuite interne à 9 bar) : c'est le plancher du PI de pression, le départ de la rampe et le minimum de `brew_pump_pct`. Il reste au-dessus des 300 tr/min (12 %) sous lesquels les capteurs désarment la détection de défaut du tachymètre.

**Consigne de la pompe (0.5.21, MPB015).** `pump_pct` de `SET` est un pourcentage de 2 500 tr/min, linéaire en vitesse (25 tr/min par %, soit 0,15 ml/s à 0,36 ml/tour), et non un rapport cyclique. 100 % déplace 15 ml/s ; l'espresso à 9 bar tourne vers 1 250 tr/min. Les capteurs ajoutent 80 tr/min par bar de pression lue, la vitesse que le contrôleur de la pompe perd en charge (mesurée au banc le 1/12/2026), puis convertissent en tension par la droite de la MPB015 à sortie libre, V = (tr/min + 37) / 1 055, et en rapport cyclique, V / 4,86 V (0,976 × les 4,98 V du fil jaune). 0 % donne exactement 0 ; toute autre consigne donne au moins 0,18 V, sous laquelle la pompe ne démarre pas depuis l'arrêt. La pression est relue à chaque tick de sécurité (100 ms) ; absente ou invraisemblable, elle compte pour 0. Constantes : `sensors-logic/src/pump.rs`. Jusqu'à 0.5.20 (MPB003) : 4 500 tr/min à 100 %, 45 tr/min par %, V = (tr/min + 115) / 1 045, sans compensation. La carte v2, dont la consigne passait par une table mesurée, n'est plus prise en charge depuis 0.5.12.

**Défaut pompe.** Deux causes : le tachymètre (vitesse visée au-dessus de 300 tr/min depuis plus de 500 ms et aucun front depuis 300 ms) et la marche à sec (plus de 500 tr/min depuis 0.5.21, 1 000 avant, aucune impulsion Digmesa depuis 2 s et pression sous 1 bar, code ADS < 4 500). Les deux coupent la pompe **et ferment la vanne** pour le reste du cycle : les `SET` suivants ne les rouvrent pas, et `STATUS_ACTUATORS` rapporte la vanne fermée. Le prochain `SET` parti de 0 lève le défaut et rouvre la vanne avec la pompe.

`SET_HEATING` (0x04) porte `[0] on` (0 ou 1) et `[1..2] duration_ms` en little endian. `on=1` est accepté pour 1 à 30000 ms, indépendamment du bail et de la marche de la pompe. `SET_HEATING_POWER` (0x06) porte `[0..1] power_permille` (0–1000, soit 0,0–100,0 %), `[2..3] lease_ms` et, depuis v0.3.30, un `[4] flags` facultatif (DLC 5) : bit0 `restart_window`, ouvrir une nouvelle période PWM à la réception ; un bit inconnu fait rejeter la trame. Seul un bail de 1500 ms est accepté. Le format ancien à 3 octets (pourcentage entier puis bail) reste accepté par `sensors`. `STATUS_HEATING` (0x23) porte `[0] heater_on`, `[1..2] bail restant ms`, `[3] bit0 capacité diagnostique, bit1 capacité puissance, bit2 résolution 0,1 %, bit3 nouvelle période sur demande`, `[4] partie entière du pourcentage`, `[5] dixième`. `screen` exige le bit2 pour la régulation, et n'envoie la trame de 5 octets qu'à un module qui annonce le bit3 : un `sensors` plus ancien la rejetterait. `/telemetry` expose ce bit dans `heating.window_restart_capable`.

`MAINTENANCE_VALVE` (0x07) porte `[0] open` (0 ou 1) et `[1..2] duration_ms` en little endian. C'est une commande de **maintenance** (vidange de la chaudière), jamais émise par le cycle d'infusion, qui ne passe que par `SET`. `open=1` n'est accepté que pour 1 à 30000 ms : une durée nulle ou supérieure fait rejeter la trame, sans bornage silencieux. `sensors` ouvre alors la vanne, force la pompe à 0, coupe la chauffe et refuse `SET_HEATING` / `SET_HEATING_POWER` non nuls jusqu'à la fermeture. Une nouvelle ouverture repart de la durée reçue, sans cumul ; l'écran envoie toujours 30000 ms et ne renouvelle jamais automatiquement. La commande est refusée sous verrou, pendant un flash, sans présence, et pendant une infusion (vanne ou pompe déjà commandées par `SET`). `open=0` ferme la vanne si elle est ouverte en maintenance et ne touche jamais une infusion. Un `SET` reprend la main : il termine la maintenance puis s'applique normalement. `STOP`, la perte de présence et le verrou la ferment comme le reste. Chaque ouverture et fermeture produit un `LOG` (`MAINTENANCE_VALVE_OPENED`, durée ; `MAINTENANCE_VALVE_CLOSED`, motif 0 commande, 1 fin de durée, 2 `SET`, 3 arrêt de sécurité). La fin de durée n'est pas un `LEASE_EXPIRED`.

`LOG` (0x30)

```
[0]     code
[1]     sévérité
[2..3]  arg16
[4..7]  arg32
```

Pas de texte sur le bus. **La table de codes est générée depuis une source unique**, `firmware/rust/protocol/log_codes.yaml`, dont `protocol/build.rs` tire le Rust (le codegen archivé dans `archive/firmware/common/codegen` lit le même fichier) ; `coffeetool` décode avec cette même table. Sinon la table du Mac dérive de celle du firmware, et le premier message qu'on ne comprendra plus sera celui d'un crash.

Codes de départ : boot, prêt, reboot demandé ; bail expiré, présence perdue, **verrou 60 s déclenché** (arg32 = ms d'activation), commande refusée car verrouillée ; erreur I2C (arg16 = adresse, arg32 = code d'erreur du pilote quand disponible), dimmer en calibration, erreur dimmer (arg16 = registre `0x02`), timeout XDB401 (arg32 = code d'erreur du pilote), débitmètre muet ; début / progression / fin / échec de flash ; OTA en attente de validation, validée, rollback.

### Flash — le seul cas de réassemblage

Une image de 1 Mo ne tient pas dans une trame, et c'est le seul message dans ce cas. Pas de numéro de séquence par trame : sur CAN, un émetteur unique délivre dans l'ordre sans duplication, et le seul mode de panne réel est la perte par débordement de la file RX.

1. `FLASH_CTRL BEGIN` porte la taille. Le récepteur **efface toute la partition avant d'acquitter** : plus aucun effacement pendant le flux, donc plus la cause principale de débordement.
2. `FLASH_DATA` : **8 octets de données pures**, aucun en-tête.
3. Tous les **2 ko** (256 trames), `FLASH_CTRL BLOCK_ACK` avec le numéro de bloc et le CRC16 calculé. L'émetteur attend. **L'acquittement est le contrôle de flux.**
4. Bloc faux → on rejoue 2 ko, pas 1 Mo.
5. `FLASH_CTRL END` porte le CRC32 global. Vérification, bascule d'`otadata`, reboot.
6. `FLASH_CTRL ABORT`, ou une perte de présence, annule l'écriture sans toucher à `otadata`.

Surcoût ~0,4 %. Une image de 1 Mo, c'est ~34 s de fil à 500 kbit/s, disons une minute avec les allers-retours. Le streaming est arrêté pendant un flash. Les actionneurs sont coupés.

500 kbit/s sur une paire courte et terminée est conservateur ; 1 Mbit/s est plausible plus tard. On commence à 500.

---

## Mise à jour

**Image factory jamais réécrite, deux emplacements OTA, rollback applicatif, et le CAN comme simple tuyau.**

```
nvs        data  nvs
otadata    data  ota
phy_init   data  phy
factory    app   factory   image de secours, jamais mise à jour
ota_0      app   ota_0     courante
ota_1      app   ota_1     suivante
```

Tailles ajustées par puce : XIAO 8 Mo, Waveshare 16 Mo (plus la partition de données `ota_staging`, tampon du proxy OTA des capteurs).

### L'image factory de l'écran est un pont USB-série ↔ CAN

Les images factory sont les **images C++ de secours** figées à la v0.2.9
(`firmware/factory-images/2026-09-09-451566c/`, voir `firmware-build.md`). Le
firmware Rust ne les remplace pas : elles restent dans la partition `factory`.

Le Waveshare reste atteignable en USB-C une fois monté : `screen_wedge` fait déboucher les canaux USB-C et UART sur la face extérieure, et à défaut la façade se démonte pour amener l'écran au Mac. C'est ce qui permet à son image factory d'être **minuscule** : TWAI, CDC, `FLASH`, ping/pong. **Ni Wi-Fi, ni HTTP, ni LVGL.**

Trois conséquences :

- l'outil Mac parle **le même protocole** en USB et en WebSocket — un seul décodeur ;
- le sniffer CAN existe dès le premier jour, avant la moindre ligne de Wi-Fi ;
- le provisioning Wi-Fi, le httpd, le WebSocket et le proxy OTA descendent dans `ota_0`, là où ils sont corrigibles.

Précaution d'usage : brancher l'USB pendant que la machine est sous tension relie la masse du laptop à celle de l'alim RECOM. **Laptop sur batterie, débranché du secteur.** C'est un chemin de dépannage et de bring-up, pas un usage courant.

L'image factory du **module capteurs** est le vrai filet : TWAI, `FLASH`, ping/pong, le verrou 60 s, GPIO 9 tenu bas. Aucune logique d'infusion. C'est la carte qu'on ne veut pas aller rechercher au fond de la machine.

### Flash local (l'écran)

`POST /firmware?target=screen`, en-tête `Authorization`, corps `.bin`. Effacement par blocs de 64 Ko au fil du flux vers l'emplacement OTA inactif, puis relecture de l'image (structure ESP32-S3, checksum XOR, SHA256) ; `otadata` ne bascule qu'après cette vérification, puis réponse HTTP et reset. Après redémarrage, vérifier Wi-Fi, HTTP, `GET /telemetry` et la route `/firmware`, puis appeler `POST /firmware/confirm` avec le même jeton dans les cinq minutes. La confirmation exige Wi-Fi connecté, CAN vivant et écho des actionneurs frais. Sinon l'image revient en arrière. Une panne CAN laisse l'accès au Wi-Fi et le flash de `screen` disponibles ; le flash de `sensors` exige toujours un écho CAN sûr.

`GET /telemetry` expose `firmware.screen.ota.pending_verify`, `firmware.screen.ota.running_partition`, `firmware.ota_staging.available` et `firmware.ota_staging.size` pour préparer le déploiement. Tant que l'image écran attend sa confirmation, un autre flash est refusé afin de conserver l'image de repli.

Le Wi-Fi étant toujours actif, HTTP reste accessible pendant `NEW` ou `PENDING_VERIFY`, même si le tactile échoue au premier démarrage OTA. Vérifier `inputs.touch_press_count` après un appui réel, puis confirmer ; en cas d'échec du tactile, laisser expirer le délai de rollback. La confirmation d'une image déjà valide reste idempotente. Une image écran se flashe aussi par l'USB de l'écran (`FLASH_CTRL` / `FLASH_DATA`, blocs de 2 048 octets, CRC16 et CRC32, même vérification finale) ; l'image Rust tient sous la limite de slot de 3 584 000 octets.

Attention à ce que le bootloader IDF fait et ne fait pas : en `PENDING_VERIFY`, si l'application ne se valide pas, il revient en arrière **au prochain redémarrage** — mais rien ne redémarre tout seul. L'écran a donc son propre délai de cinq minutes, puis invalidation et reboot ; l'accès à `otadata` passe par un module maison (`otadata.rs`), pas par l'API `Ota` d'esp-bootloader-esp-idf. Sans ça, une image qui démarre et ne se valide jamais reste en place indéfiniment.

### Flash distant (les capteurs, à travers l'écran)

Même route, `target=sensors`. Le proxy utilise exclusivement la partition `ota_staging` : si la table installée ne la contient pas, il refuse le transfert sans effacer `assets`. L'écran relaie `BEGIN`, des blocs numérotés et acquittés, puis `END`. Le rejeu d'un bloc est idempotent avec `sensors` depuis v0.2.63 ; avec une ancienne image, le proxy ne retente pas un bloc sans ACK. Après redémarrage, `screen` confirme automatiquement la nouvelle image par CAN seulement après version v0.2.63 ou supérieure (majeure comprise depuis l'écran 1.0.0 ; un écran 0.x refuse un `sensors` 1.x, qui revient alors en arrière : passer d'abord l'écran), échos frais de la pompe/vanne et de la chaudière, pompe et vanne au repos. Depuis v0.2.69, une chauffe régulée peut continuer pendant cette confirmation si son bail est actif ; une impulsion diagnostique doit être terminée. Depuis v0.2.65, `sensors` accepte cette confirmation en état `NEW` ou `PENDING_VERIFY`. En l'absence de confirmation, `sensors` revient en arrière après 30 s (vérifié avec la feature `no-validate`, qui ignore `CONFIRM_SENSORS_OTA`). Il n'y a pas de POST de confirmation pour `sensors`. La réception CAN par blocs de 2 Ko acquittés est la même pour le C++ et le Rust : le récepteur C++ 0.3.48 a reçu et validé un `sensors` Rust 0.4.1, et le récepteur Rust 0.4.1 a reçu le 0.4.2. Image ≤ 1 Mo (`ota_staging`).

### Pourquoi factory + deux OTA, et pas seulement deux OTA

Deux emplacements avec rollback couvrent « la nouvelle application plante ». Ils ne couvrent pas « la nouvelle application démarre, se valide, et a un bug CAN qui empêche de reflasher ». L'image factory ne se valide jamais elle-même ; elle ne parle que le protocole minimal. Elle reste petite.

---

## Ce que l'écran fera, après le bootstrap

Ce ne sont pas les premiers firmwares. C'est pourquoi l'interface capteurs a cette forme.

- **Purge / flush** — SSR ouvert, pompe à 100 %, tant que le bouton est tenu. C'est le seul cas où l'OPV s'ouvre normalement (backflush).
- **Infusion au poids** — jusqu'à la cible Acaia, moins un décalage d'anticipation pour les dernières gouttes du groupe.
- **Infusion au temps** — repli quand la balance manque.
- **Pré-infusion** — basse pression dans le ciel du groupe, pause sur la galette, puis rampe vers une cible qui peut être inférieure à 100 %. Le déclencheur sera vraisemblablement un **timer ou une détection de montée en pression** : à 0,5 ml/s le débitmètre est à ~1,2 impulsion par seconde, on verra à la calibration s'il apporte quelque chose.
- **Flow control** — si la pression s'effondre (canalisation), on lève le pied. Piloté par la pression et le poids, pas par le débitmètre.

Calibrations côté écran : facteur K du débitmètre et correction bas débit,
pleine échelle du XDB401, carte dimmer → pression, seuil de calage de la
pomme, grammes d'anticipation. Elles sont versionnées dans l'image écran après
le protocole de mesure hôte ; un remplacement de XIAO ne fait rien perdre.

---

## Calibration, dans la machine

Elle se fait sur la machine, pas au banc : c'est la plomberie réelle qu'on calibre, OPV comprise. Référence de mesure : la balance Acaia. Deux porte-filtres de simulation, percés d'un trou central, imposent une résistance connue.

Une réserve à respecter : **le point pompe libre ne calibre rien.** ~10 ml/s, c'est 0,6 L/min, au-dessus du plafond du Digmesa 1,00 mm (0,40 L/min). La turbine continue de compter, mais hors de sa plage linéaire : on lira un chiffre faux sans que rien ne le signale. Les points utiles sont ceux des porte-filtres de simulation, à 1–3 ml/s (0,06–0,18 L/min), en plein linéaire.

Séquence :

1. **Facteur K.** Porte-filtre de simulation donnant une pression **sous** l'ouverture OPV. Impulsions comptées contre grammes lus à la balance : le rapport doit coller. C'est le K réel du montage.
2. **Seuil réel d'ouverture de l'OPV.** Même montage, on monte la pression jusqu'à ce que le compte d'impulsions décroche de la balance : à partir de là le capteur compte l'eau recirculée en plus (l'OPV renvoie à l'entrée de la pompe, donc en amont du débitmètre). Ce décrochage **est** la mesure du seuil d'ouverture, et il confirme au passage que le réglage 11 bar est bien celui qu'on croit. Au-dessus, la lecture de débit n'est plus exploitable — c'est attendu, pas une panne.
3. **Point de décrochage.** Descente à 0,5 puis 0,3 ml/s. Dit si la pré-infusion est mesurable ou si c'est un timer.
4. **Carte dimmer → pression** et **seuil de calage** de la pompe, avec le XDB401 comme lecture.

Chaque essai reste sous 60 s : au-delà la pompe chauffe et son thermique finit par s'ouvrir, et le verrou du module capteurs coupe de toute façon.

---

## Décisions déjà prises

| Sujet | Décision |
| --- | --- |
| Langage | Rust `no_std` (esp-hal, esp-rtos + embassy), les deux cartes, crate `protocol` partagé ; C++/ESP-IDF archivé |
| Radio | BLE et Wi-Fi ensemble, écran toujours en STA avec identifiants, infusion permise Wi-Fi actif |
| Encodage CAN | binaire, type dans l'ID, une trame par message |
| Endianness | little-endian pour tous les champs multi-octets des charges utiles |
| Réassemblage | uniquement pour `FLASH`, par blocs de 2 ko acquittés |
| Télémétrie | valeurs brutes, calibration côté écran |
| Surpression | traitée par l'OPV (11 bar), pas par le firmware |
| Sécurité firmware | bail 500 ms + présence 1–2 s + verrou 60 s jusqu'à coupure secteur |
| Factory écran | pont USB-série ↔ CAN, sans radio |
| Mise à jour | factory + `ota_0` / `ota_1`, rollback, CAN en tuyau |
| Calibration | sur la machine, balance Acaia, porte-filtres de simulation |

## Ce qui reste à trancher

- **Pleine échelle réelle du XDB401** monté (le banc suppose 10 bar).
- **Seuil réel d'ouverture de l'OPV** — étape 2 de la calibration. Le principe est connu (retour à l'entrée de la pompe), c'est la valeur qui manque.
- **Utilité du débitmètre en pré-infusion** — dépend du point de décrochage.
- Passage éventuel à **1 Mbit/s** sur le bus, après mise en boîte.
- ~~Stratégie de provisioning Wi-Fi~~ **Décidé (2026-09-09) : point d'accès
  temporaire + page d'accueil**, pas de saisie tactile LVGL. Raisons :
  testable dès le point 1 de la phase 6 (avant HTTP/WebSocket/BLE/LVGL), et
  sert aussi de filet de secours (un SSID erroné en NVS rend l'écran
  injoignable en Wi-Fi ; le bouton *oublier le réseau* sur l'écran ramène
  l'AP, contrairement au tactile qui suppose déjà LVGL en place). Stockage
  en NVS, déjà acquis. Validé lot 4 (2026-09-10) : pas de repli AP
  automatique.

Build, flash, banc et pièges matériels : `firmware-build.md`.
