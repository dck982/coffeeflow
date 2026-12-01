# À sourcer depuis zsh ou bash : `source activate.sh`
#
# Charge COFFEEFLOW_IP et COFFEEFLOW_HTTP_TOKEN (lu dans 1Password) dans le
# shell courant. Le token est alors dans l'environnement : ne jamais lancer
# `env`, `printenv` ni `echo` sur sa valeur.

export COFFEEFLOW_IP=192.168.2.58

_coffeeflow_token="$(op read op://Private/CoffeeFlow/token)" || {
  echo "activate.sh : lecture du token 1Password impossible" >&2
  unset _coffeeflow_token
  return 1
}
export COFFEEFLOW_HTTP_TOKEN="$_coffeeflow_token"
unset _coffeeflow_token
