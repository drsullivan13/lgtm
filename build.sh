#!/bin/sh
# Tests the Blood engine, compiles it to WebAssembly and writes it into the app as a module.
set -eu
cd "$(dirname "$0")"
export PATH="${BLOOD_HOME:-$HOME/.blood/bin}:$PATH"
(cd engine && blood test && blood check && blood lint && blood build engine.root --emit cdylib --target wasm32-unknown-unknown -o ../engine.wasm)
printf '// Made by build.sh from engine/*.blood. Do not edit.\nexport default "%s";\n' "$(base64 < engine.wasm | tr -d '\n')" > app/engine-wasm.js
rm engine.wasm
