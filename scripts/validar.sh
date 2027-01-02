#!/usr/bin/env bash
# Valida todos os módulos: compila todos os alvos e roda os testes de cada um.
set -euo pipefail

raiz="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

modulos=(
  basico/mod01 basico/mod02 basico/mod03 basico/mod04 basico/mod05
  basico/mod06 basico/mod07 basico/mod08 basico/mod09 basico/mod10
  intermediario/mod11 intermediario/mod12 intermediario/mod13 intermediario/mod14
  intermediario/mod15 intermediario/mod16 intermediario/mod17 intermediario/mod18 intermediario/mod29
  intermediario/mod30 intermediario/catalogo-api
  avancado/mod19 avancado/mod20 avancado/mod21 avancado/mod22 avancado/mod23
  avancado/mod24 avancado/mod25 avancado/mod26 avancado/mod27 avancado/mod28
  extras/ia/estante
)

for modulo in "${modulos[@]}"; do
  echo "==> ${modulo}"
  (
    cd "${raiz}/${modulo}"
    cargo check --workspace --all-targets
    cargo test --workspace
  )
done

echo "Todos os módulos compilaram e passaram nos testes."
