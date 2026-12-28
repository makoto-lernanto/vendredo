#!/usr/bin/env bash
# Kontrolas, ke la inferenca kodo restas entjera, sen `unsafe` kaj sen `alloc`.
set -euo pipefail
cd "$(dirname "$0")/.."

eraro=0

kontroli() {
    local priskribo="$1" modelo="$2"
    shift 2
    local trovita
    trovita=$(grep -rnE "$modelo" --include='*.rs' "$@" |
        grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' || true)
    if [ -n "$trovita" ]; then
        echo "kontroli-entjerecon: $priskribo:" >&2
        echo "$trovita" >&2
        eraro=1
    fi
}

kontroli "glitkoma tipo (f32/f64) trovita" '\b(f32|f64)\b' libvendredo/src vendredo/src
kontroli "la ŝlosilvorto unsafe trovita" '\bunsafe\b' libvendredo/src vendredo/src
kontroli "la ŝlosilvorto alloc trovita" '\balloc\b' libvendredo/src

if [ "$eraro" -ne 0 ]; then
    exit 1
fi
echo "kontroli-entjerecon: bone"
