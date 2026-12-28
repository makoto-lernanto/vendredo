#!/usr/bin/env bash
# Kontrolas aŭ skribas la version de Vendredo en Cargo.toml, README.md,
# AGENTS.md kaj docs/MEJLOSTONOJ.md.
#
# Uzo:
#   bash tools/versio.sh --kontroli
#   bash tools/versio.sh --skribi 0.0.1
set -euo pipefail
cd "$(dirname "$0")/.."

erari() {
    echo "versio: $*" >&2
    exit 1
}

eltiri_cargo() {
    sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1
}

eltiri() {
    local dosiero="$1" modelo="$2"
    sed -nE "$modelo" "$dosiero" | head -n 1
}

kontroli() {
    local cargo readme agents milestone
    cargo=$(eltiri_cargo)
    readme=$(eltiri README.md 's/^(> )?\*\*Versio:\*\* ([0-9][0-9.]*).*/\2/p')
    agents=$(eltiri AGENTS.md 's/^Nuna versio: `([0-9][0-9.]*)`.*/\1/p')
    milestone=$(eltiri docs/MEJLOSTONOJ.md \
        's/^> Stato: .* · Versio de la Cargo-laborloko: ([0-9][0-9.]*)$/\1/p')
    [ -n "$cargo" ] || erari "mankas [workspace.package] version en Cargo.toml"
    [ -n "$readme" ] || erari "mankas '**Versio:**' en README.md"
    [ -n "$agents" ] || erari "mankas 'Nuna versio:' en AGENTS.md"
    [ -n "$milestone" ] || erari "mankas 'Versio de la Cargo-laborloko:' en docs/MEJLOSTONOJ.md"
    if [ "$cargo" = "$readme" ] && [ "$cargo" = "$agents" ] && [ "$cargo" = "$milestone" ]; then
        echo "versio: $cargo (bone)"
    else
        erari "malkongruo: Cargo.toml=$cargo README.md=$readme AGENTS.md=$agents docs/MEJLOSTONOJ.md=$milestone"
    fi
}

modo="${1:---kontroli}"
case "$modo" in
    --kontroli)
        kontroli
        ;;
    --skribi)
        nova="${2:-}"
        case "$nova" in
            [0-9]*.[0-9]*.[0-9]*) ;;
            *) erari "uzo: bash tools/versio.sh --skribi 0.0.1" ;;
        esac
        perl -0pi -e 's/^version = "[^"]*"/version = "'"$nova"'"/m' Cargo.toml
        NOVA_VERSIO="$nova" perl -pi -e \
            's/^(> )?(\*\*Versio:\*\* )[0-9][0-9.]*/$1$2$ENV{NOVA_VERSIO}/' README.md
        NOVA_VERSIO="$nova" perl -pi -e \
            's/^Nuna versio: `[0-9][0-9.]*`/Nuna versio: `$ENV{NOVA_VERSIO}`/' AGENTS.md
        NOVA_VERSIO="$nova" perl -pi -e \
            's/^(> Stato: .* · Versio de la Cargo-laborloko: )[0-9][0-9.]*$/$1$ENV{NOVA_VERSIO}/' \
            docs/MEJLOSTONOJ.md
        kontroli
        ;;
    *)
        erari "nekonata modo: $modo"
        ;;
esac
