# Pruvokatalogo

Ĉiu `#[kani::proof]` havas unu linion en ĉi tiu tabelo. `bash
tools/pruvoj.sh --kontroli` komparas la katalogon kun la atributoj en
`libvendredo/src` kaj malsukcesas ĉe manko aŭ troo. Kani ruliĝas nur en DI,
unu pruvo po tasko; la plena plano estas en [PLANO.md](PLANO.md) §7.

| Pruvo | Dosiero | Invarianto |
| --- | --- | --- |
| `penso_validigita` | `libvendredo/src/pruvoj/limoj.rs` | K02: `validigi_penson` akceptas ĝuste `0..=MAKSIMUMA_PENSO`; `Ok(p)` implicas `p <= 256`, `Err(TroaValoro)` implicas `valoro > 256`. |
| `fiksa_adicio_sen_troo` | `libvendredo/src/pruvoj/aritmetiko.rs` | F01: `adicii`/`subtrahi` neniam panikas kaj egalas la saturigitan `i64`-rezulton. |
| `fiksa_multobligo_rondoigo` | `libvendredo/src/pruvoj/aritmetiko.rs` | F02: `multipliki` egalas `(a·b + 2^15) >> 16` saturigita al `i32`; neniu troo en `i64`; `1.0 × a == a`. |
| `fiksa_divido_sen_nuldivizo` | `libvendredo/src/pruvoj/aritmetiko.rs` | F03: `dividi(a, 0) == Err(DividoPerNulo)`; por `b ≠ 0` ĝi sukcesas sen paniko; por `b = ±1` la saturigita kvociento estas ekzakta. Aliaj divedantoj estas kovritaj de oraj testoj. |
| `fiksa_saturigo` | `libvendredo/src/pruvoj/aritmetiko.rs` | F04: `saturi_i64` kaj `saturi_al_intervalon` respektas sian celan intervalon (aŭ `min` se `min > max`). |
| `entjera_sqrt_limoj` | `libvendredo/src/pruvoj/aritmetiko.rs` | F05: `entjera_sqrt(n)` konverĝas en 32 paŝoj (fiksita buklo, sendependa de `n`) kaj redonas `floor(sqrt(n))`; la ekzaktiga proprieto estas pruvita por `n ≤ u16::MAX`, pli grandaj enigoj de oraj testoj. |
| `lut_eligilo` | `libvendredo/src/pruvoj/aritmetiko.rs` | F06: `elserci_linie` kun ajna `pozicio` neniam preterpasas la tabelon (inkl. la najbaran elementon ĉe interpolado); malplena tabelo redonas 0; `exp_negativa` restas ene de `EXP_NEG` por ĉiu enigo, kaj la finpunktoj estas `65536` ĉe `0` kaj `22` ĉe `8.0`. |
| `softmax_sumo_limoj` | `libvendredo/src/pruvoj/aritmetiko.rs` | F07: por ĉiu `0 ≤ p ≤ sumo` la normaligilo redonas `r ∈ [0, 65536]`; per sumado sekvas, ke la sumo de `V` pezoj estas en `[65536 − V, 65536]`. |
| `prng_limoj` | `libvendredo/src/pruvoj/aritmetiko.rs` | F08: semo 0 ne blokiĝas; la unuaj 16 eligoj de SplitMix64 kovras ĉiun biton per 0 kaj per 1; du samaj semiloj kun semo 0 donas saman sekvencon; la stato antaŭeniras per `SPLITMIX_GAMA`. |
| `tensora_indico` | `libvendredo/src/pruvoj/tensoro.rs` | T01: por valida 3-dimensia tensoro `indekso` redonas indekson sub `longo` aŭ `Eraro`; la legado ne panikas; malĝusta nombro da koordinatoj estas malakceptata. |
| `punkta_produto_sen_troo` | `libvendredo/src/pruvoj/matrico.rs` | T02: `|i32 × i8| ≤ 2^38` kaj `MAKSIMUMA_D_FF × 2^38 < i64::MAX`; la `saturating_add`-akumulilo neniam troas aŭ panikas. |
| `matrica_vektora_limoj` | `libvendredo/src/pruvoj/matrico.rs` | T03: 2 × 2 matrica-vektora produto skribas la saturigitan punktan produton en ĉiun eligon; nula kolumna dimensio skribas nulojn. |
| `dimensiaj_eraroj_sen_paniko` | `libvendredo/src/pruvoj/matrico.rs` | T04: malkongruaj longoj de `punkta_produto`, `matrica_vektora` kaj `Tensoro::nova` redonas `Eraro` sen paniko; troaj dimensioj kaj troa formo redonas `TroaValoro`. |
