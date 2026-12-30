# AGENTS.md — Laborreguloj

Ĉi tiu dosiero difinas la laborfluon de la AI-asistanto en la deponejo
Vendredo. Krom la klaraj instrukcioj de la uzanto por la nuna tasko, ĉiam
sekvu ĉi tiun dosieron kaj la normigan planon `docs/PLANO.md`.

## Lingva regulo

- Ĉio — kodo, identigiloj, komentoj, dokumentaro, komitaj mesaĝoj, nomoj de
  protokoloj kaj testoj — estas verkata en Esperanto.
- Restas en la angla nur neŝanĝeblaj fakaj nomoj: `Rust`, `Kani`, `Miri`,
  `x86_64`, `arm64`, `no_std`.
- Komandnomoj, CLI-flagoj kaj protokolaj nomoj estas puraj ASCII-aj
  Esperantaj vortoj sen ĉapelitaj literoj kaj sen x-sistemo (`helpo`,
  `demandi`, `penso`, `divido`, `memdecido`, …).

## Nemalŝanĝeblaj limoj

- Nur Rust; neniu C/C++, `bindgen` aŭ C-ABI.
- Nul eksteraj dependaĵoj en ĉiuj laborlokaj membroj.
- `libvendredo`: `#![no_std]`, sen `alloc`, `#![forbid(unsafe_code)]`, nur
  entjera aritmetiko (`f32`/`f64` malpermesitaj).
- `vendredo` (CLI): `std` nur por enigo/eligo, dosieroj kaj argumentoj;
  neniu glitkomo, neniu reto.
- Nur la estonta ekstera `trejnilo` rajtas uzi `f32`/`f64` (Decidoj D-01–D-04
  en `docs/PLANO.md` §11).
- Ĉiuj statikaj limoj venas el `docs/PLANO.md` §6.1.

## Versioj

- La sola fonto de la versio estas `[workspace.package] version` en
  `Cargo.toml`.
- La versio devas kongrui en `README.md` (`**Versio:**`), `AGENTS.md`
  (`Nuna versio:`) kaj `docs/MEJLOSTONOJ.md` (`Versio de la
  Cargo-laborloko:`). `bash tools/versio.sh --kontroli` kontrolas ilin;
  `bash tools/versio.sh --skribi 0.x.y` skribas ilin.
- Mejloŝtono `Mx` → `0.x.y`; Fazo `y+1` → `0.x.y` (do M0 → `0.0.x`).

Nuna versio: `0.2.0` (M2, Fazo 1: transformila motoro).

## DI kaj formala pordego

- Kani ruliĝas nur en GitHub Actions (`.github/workflows/di.yml`): unu tasko
  po pruvo, `timeout -k 10 600 cargo kani -p libvendredo -Z
  unstable-options --exact --harness <pruvo>`, kaj la protokolo supreniĝas
  kiel artefakto. Loke oni **ne** rulas `cargo kani`.
- `just kontroli` estas la loka pordego sen Kani: versio, entjereco,
  pruvokatalogo, `cargo fmt`, Clippy `-D warnings`, testoj, dokumentaro kaj
  konstruo.
- Ĉiu `#[kani::proof]` havas linion en `docs/PRUVOJ.md`; `bash
  tools/pruvoj.sh --kontroli` komparas la katalogon kun la fontoj.
- Miri (`just miri`) kaj `cargo deny` (`just permesiloj`) ruliĝas en DI kaj
  loke kiam la iloj haveblas.
- Senbaza `#[allow]` estas malpermesita; novaj reguloj ricevu pruvon aŭ
  referencu la pruvitan alvokanton.

## Laborfluo por unu Fazo

1. Efektivigu nur la Fazon indikitan de la uzanto; ne komencu la sekvan.
2. Rulu loke `just kontroli` kaj certigu, ke ĝi pasas.
3. Ĝisdatigu la version (`bash tools/versio.sh --skribi …`),
   `docs/MEJLOSTONOJ.md` kaj `docs/VORTARO.md`.
4. **Haltu tuj**, raportu la rezulton kaj atendu pluajn instrukciojn.

## Komitaj reguloj

- Sen klara permeso de la uzanto («vi povas komiti»), **neniam** rulu
  `git commit` aŭ `git push`.
- Post la permeso, komitu ĉiujn ŝanĝojn de la nuna Fazo kaj puŝu ilin; la
  mesaĝo estu en Esperanto laŭ la stilo de la deponejo.
- Ne kunfandu plurajn Fazojn en unu komito, krom se la uzanto klare postulas
  tion.

## Vortaro

- Ĝisdatigu `docs/VORTARO.md` por novaj identigiloj kaj terminoj.
