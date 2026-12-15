#!/bin/sh
# Janise operator example: only the Go free-model list is eligible.
set -eu
umask 077

fail() { printf '%s\n' 'Go advisor returned no usable recommendation.' >&2; exit 1; }
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
request=$(head -c 8000001) || fail
[ "${#request}" -le 8000000 ] || fail
context=$(printf '%s\n' "$request" | jq -ce --arg protected "${JANISE_ANTONINA_PROTECTED_PATH:-}" '
  {pressure: (.pressure | with_entries(select((.value | type) == "number"))),
   candidates: [.candidates | to_entries[] | .key as $id | .value |
     .path as $path |
     select($protected == "" or ($path != $protected and ($path | startswith($protected + "/") | not))) |
     {path: ("/candidate/" + ($id | tostring)), directory, estimated_bytes, recent_moves, valuation: {
       permanent_loss: .valuation.permanent_loss, recovery_seconds: .valuation.recovery_seconds,
       text: (if .failure then "Valuation failed; loss is not known"
              elif .registration == "/tmp" then "Temporary entry"
              elif ((.registration // "") | endswith("/.cache")) then "Cache"
              elif .registration == "/workspace" then "Provisional workspace rating; contents not inspected"
              elif .registration then "Registered local data" else "Unregistered local data" end)
     }}]}
' 2>/dev/null) || fail
printf '%s\n' "$context" | jq -e '.candidates | length > 0' >/dev/null || fail

# Reuse only the Go login from Antonina’s host-managed OpenCode profile.
runtime=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
service=${JANISE_ANTONINA_OPENCODE_STATE:-${XDG_STATE_HOME:-$HOME/.local/state}/antonina/opencode-service}
[ -d "$service" ] && [ -d "$runtime" ] || fail
scratch=$(mktemp -d "$runtime/janise-go.XXXXXXXX") || fail
trap 'rm -f -- "$scratch/auth.json"; rmdir -- "$scratch"' 0
trap 'exit 1' HUP INT TERM
(
  export OPENCODE_DB="$service/opencode.db" XDG_CONFIG_HOME="$service/config"
  export XDG_STATE_HOME="$service/state" XDG_DATA_HOME="$service/data" XDG_CACHE_HOME="$service/cache"
  timeout 6s opencode auth export opencode-go
) 2>/dev/null | jq -ce 'select(type == "array" and length > 0 and all(.[]; .integrationID == "opencode-go"))' >"$scratch/auth.json" || fail

export JANISE_ANTONINA_GO_AUTH_FILE="$scratch/auth.json"
export JANISE_ANTONINA_GO_MODELS_FILE="$here/antonina-go-models.json"
reply=$(printf '%s\n' "$context" | "$here/antonina-agent.sh") || fail
choices=$(printf '%s\n' "$reply" | jq -cer '.delete | map(strings | capture("^/candidate/(?<index>[0-9]+)$").index | tonumber)') || fail
printf '%s\n' "$request" | jq -ce --argjson indices "$choices" --argjson decision "$reply" '
  {delete: [$indices[] as $i | .candidates[$i].path | select(type=="string")], reason: $decision.reason}
' || fail
