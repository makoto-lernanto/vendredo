# Vendredo

> «Vendredo — la helpanto, kiu pensas kune kun vi.»

Vendredo estas memstara artefarit-inteligenta modelo skribita tute en pura
Rust. Ĝi konsistas el du submodeloj:

- **Kodo** — specialigita por kodo kaj oficeja laboro;
- **Vido** — specialigita por ĉiutaga vivo kaj kompreno de homoj.

Laŭ la homa instrukcio, la **disponilo** de Vendredo mem decidas, kiom da
pensintenseco (pensunuoj) ricevas Kodo kaj kiom Vido.

> **Statuso:** M2 Transformila motoro — vortaro, tokenizilo, atento, KV-kaŝmemoro, SwiGLU kaj elektilo.
> **Versio:** 0.2.0 (Cargo-laborloko)

La normiga plano estas [docs/PLANO.md](docs/PLANO.md); la terminaro estas
[docs/VORTARO.md](docs/VORTARO.md); la progreso estas en
[docs/MEJLOSTONOJ.md](docs/MEJLOSTONOJ.md) kaj la pruvokatalogo en
[docs/PRUVOJ.md](docs/PRUVOJ.md).

## Nemalŝanĝeblaj limoj

- **Nur Rust** — neniu C/C++, neniu `bindgen`, neniu C-ABI-dependo.
- **Nul eksteraj dependaĵoj** — `libvendredo` estas `#![no_std]`, sen
  `alloc`, `#![forbid(unsafe_code)]`; la inferenca motoro estas skribita
  permane, sen glitkomo.
- **Entjera inferenco** — fiksa komo en `libvendredo`; la samaj enigoj
  donas la samajn elĉenojn sur `x86_64` kaj `arm64`. Nur la ekstera
  `trejnilo` rajtas uzi `f32`/`f64`.
- **Esperanto** — komandoj, protokolo, identigiloj, dokumentaro kaj testoj.
  Komandnomoj estas puraj ASCII (sen ĉapelitaj literoj kaj sen x-sistemo).
- **Formala pordego** — Kani-pruvoj (matrico po unu pruvo en DI), Miri,
  `cargo deny`, Clippy `-D warnings`; loka `just kontroli` sen Kani.

## Fiksitaj decidoj (2026-12-28)

1. **Laŭetapa kresko**: la unua celo estas malgranda, pruvebla kaj honeste
   mezurita modelo (~2,6 M parametroj); poste oni eldonas modelojn kun ĉiam
   pli da parametroj, ĉiun kun agordo, datumaro, mezuroj kaj SHA-256.
2. **Trejnado per `f32`/`f64`**: la ekstera `trejnilo` rajtas uzi
   glitkomon; `libvendredo` kaj la inferenca vojo restas pure entjeraj kaj
   Kani-pruvataj.
3. **Neniu lingva limigo por trejndatumoj**: la angla, franca, ĉina, japana,
   korea, rusa, Esperanto kaj aliaj lingvoj estas bonvenaj.
4. **Statikaj limoj**: `MAKSIMUMA_PENSO = 256`, `KAPO_KODO = KAPO_VIDO =
   192`, `MAKSIMUMA_KUNTEKSTO = 4096`, `MAKSIMUMA_VORTARO = 16384`,
   `MAKSIMUMA_TAVOLOJ = 32`, `MAKSIMUMA_D_MODELO = 1024`,
   `MAKSIMUMA_KAPOJ = 32`, `MAKSIMUMA_D_FF = 4096`,
   `MAKSIMUMA_ORDONO = 8192` (detaloj en
   [docs/PLANO.md §6.1](docs/PLANO.md)).

## Skizo

```
                         homa ordono (demando)
                                  │
                                  ▼
                    ┌──────────────────────────┐
                    │  vendredo (CLI / REPL)   │
                    │  Esperantaj komandoj     │
                    └────────────┬─────────────┘
                                 ▼
   ┌─────────────────────────────────────────────────────────┐
   │                 libvendredo (no_std)                    │
   │                                                         │
   │  disponilo ──▶ Divido { kodo: b_k, vido: b_v }          │
   │       │                                                 │
   │       ├──▶ Kodo (transformilo) ──▶ pensado (b_k unuoj) │
   │       └──▶ Vido (transformilo) ──▶ pensado (b_v unuoj) │
   │                       │                                 │
   │                       ▼                                 │
   │              kunfando ──▶ elektilo ──▶ teksto           │
   │                                                         │
   │  vortaro · pesilo · atento · fiksa komo · pruvoj        │
   └─────────────────────────────────────────────────────────┘
```

## Dokumentoj

| Vojo | Enhavo |
| --- | --- |
| `docs/PLANO.md` | la normiga plano: arĥitekturo, disponilo, protokolo, pruvoj, mejloŝtonoj |
| `docs/MEJLOSTONOJ.md` | la progreso de la mejloŝtonoj |
| `docs/PRUVOJ.md` | la pruvokatalogo (Kani-harnessoj) |
| `docs/VORTARO.md` | terminaro Esperanto / angla / rimarko |
| `AGENTS.md` | laborreguloj por la projekto |

## Rapida starto

```sh
just kontroli      # loka kvalita pordego (sen Kani)
cargo run -p vendredo -- --versio
cargo run -p vendredo -- --helpo
```
