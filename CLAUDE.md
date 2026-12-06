# coffeetool

L'écran répond en HTTP sur `192.168.2.58` (DNS `profitec.home`). Le token vient de 1Password par
`op run`, qui le passe seulement à l'environnement de coffeetool et masque
toute apparition du token dans la sortie. Depuis la racine du dépôt :

```sh
COFFEEFLOW_IP=192.168.2.58 \
COFFEEFLOW_HTTP_TOKEN=op://Private/CoffeeFlow/token \
op run -- ./coffeetool <commande> …
```

- `./coffeetool` est un lien vers `firmware/rust/target/release/coffeetool`,
  qui se construit avec `cargo build --release -p coffeetool` depuis
  `firmware/rust` ; sans ce build, le lien est cassé.
- Le token ne doit jamais passer par la sortie d'une commande : pas de
  `op read`, `op item get`, `echo`, `env` ni `printenv` sur sa valeur, et pas
  de `--token`, qui le rendrait visible dans `ps`. `op read` et `op item get`
  sont refusés par les permissions.
- En production, livrer l'image à flasher : c'est David qui flashe
  (`docs/firmware-build.md`).
