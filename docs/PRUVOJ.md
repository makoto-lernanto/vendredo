# Pruvokatalogo

Ĉiu `#[kani::proof]` havas unu linion en ĉi tiu tabelo. `bash
tools/pruvoj.sh --kontroli` komparas la katalogon kun la atributoj en
`libvendredo/src` kaj malsukcesas ĉe manko aŭ troo. Kani ruliĝas nur en DI,
unu pruvo po tasko; la plena plano estas en [PLANO.md](PLANO.md) §7.

| Pruvo | Dosiero | Invarianto |
| --- | --- | --- |
| `penso_validigita` | `libvendredo/src/pruvoj/limoj.rs` | K02: `validigi_penson` akceptas ĝuste `0..=MAKSIMUMA_PENSO`; `Ok(p)` implicas `p <= 256`, `Err(TroaValoro)` implicas `valoro > 256`. |
