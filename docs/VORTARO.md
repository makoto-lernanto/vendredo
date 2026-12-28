# Vortaro de Vendredo

| Esperanto | Angla | Rimarko |
| --- | --- | --- |
| Vendredo | Vendredo | la tuta modelo; la ĉefa projekto |
| Kodo | Kodo | submodelo por kodo kaj oficeja laboro |
| Vido | Vido | submodelo por ĉiutaga vivo kaj kompreno de homoj |
| disponilo | allocator / router | decidas la dividon de la pensbuĝeto |
| taksiilo | scorer | taksas ordonon: `Regula` aŭ `Lemita` |
| divido | split / allocation | `Divido { kodo, vido }` |
| statikaj limoj | static limits | fiksitaj supraj limoj de §6.1 de `PLANO.md` (`libvendredo/src/limoj.rs`) |
| `validigi_penson` | validate budget | entjera validigo de la pensbuĝeto (`0..=MAKSIMUMA_PENSO`); pruvo K02 |
| `Eraro` / `Rezulto` | error / result | erara tipo kaj `Result<T, Eraro>` de la kerno |
| laŭetapa eldonado | staged release | Kodo-1/Vido-1 → Kodo-2/Vido-2 → … |
| fiksita decido | fixed decision | D-01 … D-04 en `PLANO.md` §11 |
| pensbuĝeto | thinking budget | tuta kvanto da pensunuoj por unu demando |
| pensintenseco | thinking intensity | la buĝeto atribuita al submodelo |
| pensunuo | thinking unit | 1 interna penssigno aŭ 1 revizia paŝo |
| pensado | thinking loop | la interna buklado ĝis `<fino>` aŭ buĝeta fino |
| gvidanto | lead model | la submodelo, kiu kreas la respondon |
| kritikanto | critic | la alia submodelo, kiu revizias |
| kunfando | fusion | kuniĝo de la rezultoj de Kodo kaj Vido |
| memdecido | automatic mode | la disponilo elektas la dividon |
| reĝimo | mode | `Memdecido`, `NurKodo`, `NurVido`, `Divido` |
| superregado | override | uzanta komando superregas la disponilon |
| redisdonado | reallocation | donaci restan buĝeton al la alia submodelo |
| fiksa komo | fixed point | Q16.16 en `i32`, akumulilo en `i64` |
| transformilo | transformer | decoder-only transformilo |
| atento | attention | kaŭza mem-atento |
| kaŝmemoro | KV cache | KV-kaŝmemoro de la transformilo |
| vortaro | vocabulary / tokenizer | `vortaro.rs`, `tokenizilo.rs` |
| pesilo | weight loader | `pesilo.rs` |
| pezformato VRD1 | weight format VRD1 | `VRD1` + Esperanta kapo |
| elektilo | sampler | avara / temperaturo / top-k / top-p |
| pruvo | proof | Kani-harness kun identigilo (F01, T01, …) |
| pordego | gate | `just kontroli`, DI-matrico `kani-kontroli` |
| mejloŝtono | milestone | M0–M7; `Mx` → `0.x.y` |
| fazo | phase | unu paŝo ene de mejloŝtono |
| oraj testoj | golden tests | fiksaj enigoj/eligoj por regresokontrolo |
| arka paritato | cross-arch parity | samaj elĉenoj sur `x86_64` kaj `arm64` |
| nedifinita konduto | undefined behaviour | kaptata de Miri |
| laborspaco | workspace | la Cargo-laborloko |
| bufro | buffer | entjera tabelo |
| kesto | crate | ekz. `libvendredo` |
| permesilo | license | MIT |

## Reguloj

- Komandnomoj kaj CLI-flagoj: pura ASCII, Esperantaj vortoj sen ĉapelitaj
  literoj (`helpo`, `demandi`, `penso`, `divido`, `memdecido`, `stato`,
  `restarigu`, `legu`, `skribu`, `versio`, `eliro`); neniam x-sistemo.
- Dokumentaro, komentoj, mesaĝoj kaj identigiloj: Esperanto. Restas en la
  angla nur neŝanĝeblaj fakaj nomoj (`Rust`, `Kani`, `Miri`, `x86_64`).
- Specialaj signoj de la modelo: `<kodo>`, `<vido>`, `<penso>`, `<fino>`,
  `<uzanto>`, `<asistanto>`.
