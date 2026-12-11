#!/bin/sh
# Install as antonina in the read-only advisor image, with the real CLI under /opt/antonina.
set -eu
umask 077
mkdir -p "$XDG_CONFIG_HOME/antonina"
cp /run/janise-go-models.json "$XDG_CONFIG_HOME/antonina/config.json"
entry=/opt/antonina/node_modules/@antonina/cli/dist/packages/cli/src/main.js
runtime=/opt/antonina/node_modules/@antonina/cli/dist/packages/agent-runtime/src/store.js
if [ "$1" = agent ] && [ "$2" = run ]; then
    cat >/state/work/opencode.json <<'JSON'
{"permission":{"*":"deny"},"enabled_providers":["opencode-go"],"model":"opencode-go/iceman-contributor-free","small_model":"opencode-go/iceman-contributor-free"}
JSON
    node --input-type=module -e '
      import { spawnSync } from "node:child_process";
      const { opencodeBackendEnv } = await import(process.argv[1]);
      const env = { ...process.env, ...opencodeBackendEnv({}) };
      const r = spawnSync("opencode", ["auth","import"],{env,cwd:"/state/work",stdio:["inherit","ignore","ignore"],timeout:7000});
      process.exit(r.status ?? 1);
    ' "$runtime" </run/janise-go-auth.json
fi
exec node "$entry" "$@"
