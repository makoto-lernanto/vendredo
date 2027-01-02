# Mejloŝtonoj de Vendredo

> Stato: M3 Pezoj kaj komandoj finita loke (atendas DI) · Versio de la Cargo-laborloko: 0.3.0

La normiga plano estas [PLANO.md](PLANO.md). Versia skemo: **Mejloŝtono
`Mx` → `0.x.y`**; **Fazo `y+1` → `0.x.y`**. La unua stabila eldono post M7
estas `1.0.0`.

## M0 — Fundamento (`0.0.x`)

| Fazo | Versio | Enhavo | Stato |
| --- | --- | --- | --- |
| 1 | `0.0.0` | laborloko, `AGENTS.md`, `justfile`, `deny.toml`, DI-skizo, biblioteka skeleto (`no_std`, `forbid(unsafe_code)`), unua Kani-pruvo (`penso_validigita`), CLI-skeleto (`--helpo`, `--versio`), `tools/` | finita; unua DI verda (ĉiuj taskoj) |

Eliroj de M0:

- `just kontroli` verda loke;
- DI-matrico kun la pruvo `penso_validigita` verda;
- `miri-kontroli` kaj `permesiloj-kontroli` verda.

## M1 — Entjera kalkulo (`0.1.x`)

| Fazo | Versio | Enhavo | Stato |
| --- | --- | --- | --- |
| 1 | `0.1.0` | Q16.16 (`fiksa.rs`), saturigo kaj rondoigo, entjera sqrt/rsqrt, LUT-oj (`agoj.rs`), softmax, SplitMix64 (`elektilo.rs`), `tensoro.rs`, punkta produto kaj matrica-vektora multipliko (`matrico.rs`); pruvoj F01–F08 kaj T01–T04; oraj testoj | finita loke; atendas DI |

Eliroj de M1:

- `just kontroli` verda loke;
- DI-matrico kun la pruvoj F01–F08 kaj T01–T04 verda;
- `miri-kontroli` kaj `permesiloj-kontroli` verda.

## M2 — Transformila motoro (`0.2.x`)

| Fazo | Versio | Enhavo | Stato |
| --- | --- | --- | --- |
| 1 | `0.2.0` | bajtnivela tokenizilo kun nedevigaj BPE-kunfandoj (`tokenizilo.rs`, `vortaro.rs`), enigaĵo, RMSNorm, RoPE, kaŭza MHA (`atento.rs`), KV-kaŝmemoro (`kasmemoro.rs`), SwiGLU, eliga tavolo (`transformilo.rs`), elektilo kun avara/temperaturo/top-k/top-p (`elektilo.rs`); pruvoj A01–A05, V01–V04 kaj S01–S04; ludilo-transformilo generas tekston | finita loke; atendas DI |

Eliroj de M2:

- `just kontroli` verda loke;
- DI-matrico kun la pruvoj A01–A05, V01–V04 kaj S01–S04 verda;
- oraj elĉenoj de la ludilo-transformilo, bit-identaj sur `x86_64` kaj `arm64`;
- `miri-kontroli` kaj `permesiloj-kontroli` verda.

## M3 — Pezoj kaj komandoj (`0.3.x`)

| Fazo | Versio | Enhavo | Stato |
| --- | --- | --- | --- |
| 1 | `0.3.0` | VRD1-kapo kaj sekcioj, int8-kvantigo, apartaj Kodo/Vido-agordoj, Esperanta ordonparsero kaj REPL-skeleto kun simulita peza vojo | finita loke; atendas DI |

Eliroj de M3:

- `just kontroli` verda loke;
- DI-matrico kun la pruvoj P01–P04 kaj K01–K02 verda;
- oraj elĉenoj de int8-kvantigo kaj VRD1-kapo;
- `vendredo` REPL funkcias kun simulitaj pezoj.

## Pruvoj

Vidu [PRUVOJ.md](PRUVOJ.md).
