#!/usr/bin/env python3
"""Espelha os snippets de `static/code` do site do curso para este repositório.

O site (`Rust-curso-pt-br/static/code`) é a fonte de verdade. O arquivo
`mapa.json`, ao lado deste script, diz para onde cada snippet foi levado ao ser
organizado em projetos Cargo.

- `arquivos`: cópias fiéis, verificadas byte a byte (e recopiadas sem `--check`).
- `adaptados`: arquivos derivados de um snippet com pequenos ajustes de
  scaffold (ex.: `Cargo.toml` do workspace com um membro a mais). O script só
  confere que o destino existe; o motivo fica registrado no próprio mapa.

Uso:
    python3 scripts/espelhar.py --site-dir ../Rust-curso-pt-br
    python3 scripts/espelhar.py --site-dir ../Rust-curso-pt-br --check

Sem `--check`, copia os arquivos (sem apagar destinos extras). Com `--check`,
apenas verifica se os destinos existem e são idênticos à origem, e se todos os
snippets do site estão mapeados.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
MAPA_PADRAO = Path(__file__).resolve().parent / "mapa.json"


def carregar_mapa(caminho: Path) -> tuple[dict[str, list[str]], dict[str, dict]]:
    dados = json.loads(caminho.read_text(encoding="utf-8"))
    arquivos = dados.get("arquivos")
    if not isinstance(arquivos, dict) or not arquivos:
        raise SystemExit(f"mapa inválido em {caminho}: campo 'arquivos' ausente ou vazio")
    normalizado: dict[str, list[str]] = {}
    for origem, destinos in arquivos.items():
        if isinstance(destinos, str):
            destinos = [destinos]
        if not isinstance(destinos, list) or not destinos:
            raise SystemExit(f"mapa inválido para {origem}: esperado lista de destinos")
        normalizado[origem] = destinos
    adaptados = dados.get("adaptados", {})
    if not isinstance(adaptados, dict):
        raise SystemExit(f"mapa inválido em {caminho}: campo 'adaptados' deve ser objeto")
    for origem, info in adaptados.items():
        if not isinstance(info, dict) or not isinstance(info.get("destino"), str):
            raise SystemExit(f"mapa inválido em {origem}: 'adaptados' exige 'destino'")
        if origem in normalizado:
            raise SystemExit(f"mapa inválido: {origem} aparece em 'arquivos' e em 'adaptados'")
    return normalizado, adaptados


def caminhos_do_site(site_dir: Path) -> dict[str, Path]:
    base = site_dir / "static" / "code"
    if not base.is_dir():
        raise SystemExit(f"diretório de snippets não encontrado: {base}")
    encontrados: dict[str, Path] = {}
    for caminho in sorted(base.rglob("*")):
        if caminho.is_file():
            encontrados[caminho.relative_to(base).as_posix()] = caminho
    return encontrados


def principal() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    padrao = os.environ.get("RUST_CURSO_DIR", str(RAIZ.parent / "Rust-curso-pt-br"))
    parser.add_argument("--site-dir", default=padrao, help="caminho do repositório do site")
    parser.add_argument("--mapa", default=str(MAPA_PADRAO), help="arquivo mapa.json")
    parser.add_argument("--check", action="store_true", help="apenas verifica divergências")
    args = parser.parse_args()

    site_dir = Path(args.site_dir).resolve()
    mapa, adaptados = carregar_mapa(Path(args.mapa))
    origens = caminhos_do_site(site_dir)

    problemas = 0
    copiados = 0

    sem_mapa = sorted(set(origens) - set(mapa) - set(adaptados))
    for origem in sem_mapa:
        print(f"ERRO snippet do site sem destino no mapa: {origem}", file=sys.stderr)
        problemas += 1

    inexistentes = sorted((set(mapa) | set(adaptados)) - set(origens))
    for origem in inexistentes:
        print(f"ERRO origem do mapa não existe no site: {origem}", file=sys.stderr)
        problemas += 1

    for origem, info in sorted(adaptados.items()):
        if origem not in origens:
            continue
        destino = RAIZ / info["destino"]
        if args.check and not destino.is_file():
            print(
                f"ERRO destino adaptado ausente: {info['destino']} (origem {origem})",
                file=sys.stderr,
            )
            problemas += 1

    for origem in sorted(set(mapa) & set(origens)):
        conteudo = origens[origem].read_bytes()
        for destino_rel in mapa[origem]:
            destino = RAIZ / destino_rel
            if args.check:
                if not destino.is_file():
                    print(f"DIVERGENTE destino ausente: {destino_rel} (origem {origem})", file=sys.stderr)
                    problemas += 1
                elif destino.read_bytes() != conteudo:
                    print(f"DIVERGENTE conteúdo diferente: {destino_rel} (origem {origem})", file=sys.stderr)
                    problemas += 1
            else:
                destino.parent.mkdir(parents=True, exist_ok=True)
                atual = destino.read_bytes() if destino.is_file() else None
                if atual != conteudo:
                    destino.write_bytes(conteudo)
                    print(f"espelhado {origem} -> {destino_rel}")
                    copiados += 1

    if problemas:
        print(f"{problemas} problema(s) de espelhamento.", file=sys.stderr)
        return 1
    if args.check:
        total = sum(len(v) for v in mapa.values())
        print(
            f"espelhamento ok: {len(origens)} snippets do site, {total} destinos fiéis "
            f"e {len(adaptados)} adaptado(s) documentado(s)."
        )
    else:
        print(f"espelhamento concluído: {copiados} arquivo(s) atualizado(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(principal())
