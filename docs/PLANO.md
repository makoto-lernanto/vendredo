# Vendredo — normiga plano

> **Stato:** aprobita plano; efektivigita ĝis M1 Fazo 1 (`0.1.0`). Ĉi tiu
> dokumento difinas la celtabulon, la arĥitekturon, la protokolon kaj la
> pordegojn de Vendredo. Ĝi estas ĝisdatigata en ĉiu mejloŝtono; la plano
> estas skribita laŭ la stilo de MiKerno kaj Lumo.

## 1. Celoj kaj neceloj

### Celoj

- Unu modelo **Vendredo** el du submodeloj:
  - **Kodo** — kodo, programlingvoj, oficeja laboro, strukturitaj dokumentoj;
  - **Vido** — ĉiutaga vivo, kompreno de homoj, emocioj kaj intencoj.
- **Dinamika pensintenseco**: laŭ la homa ordono, la disponilo mem atribuas
  pensbuĝeton al Kodo kaj al Vido; la uzanto ĉiam povas superregi.
- **Pura Rust**: neniu C/C++, neniu ekstera kesto, `no_std`, sen `alloc`,
  `#![forbid(unsafe_code)]`, nur entjera fiksa komo.
- **Esperantaj internaj komandoj kaj protokolo**; komandnomoj estas puraj
  ASCII-vortoj.
- **Formala pordego**: Kani-pruvoj en DI-matrico (po unu pruvo por tasko),
  Miri, Clippy `-D warnings`, `cargo deny`, oraj testoj kaj arka paritato.
- **Surloka kaj senreta**: la inferenco neniam aliras la reton.
- **Laŭetapa kresko**: la unue celata modelo estas malgranda, tute pruvebla
  kaj honeste mezurita (~2,6 M parametroj); poste oni eldonas modelojn kun
  ĉiam pli da parametroj — ĉiu eldono kun klara agordo, mezuroj kaj
  kontrolsumoj (vidu §9 kaj §11).

### Neceloj

- La unua eldono ne celas konkuri kun grandaj ĝeneralaj lingvomodeloj. Ĝi
  celas esti malgranda, honeste mezurebla, tute legebla kaj pruvebla modelo
  kun klara kreskvojo.
- Neniu GPU, neniu glitkomo en la inferenca biblioteko, neniu `build.rs`,
  neniu aŭtomata koda generado en la konstruado.

## 2. Nemalŝanĝeblaj limoj

| Limo | Regulo |
| --- | --- |
| Lingvo | Nur Rust (eldono 2024, `rust-version = "1.100"`). Neniu C/C++-fontoteksto, neniu `bindgen`, neniu C-ABI. |
| Dependaĵoj | `[dependencies]` kaj `[dev-dependencies]` malplenaj en ĉiuj laborlokaj membroj; `Cargo.lock` enhavas nur la membrojn. |
| Biblioteko | `libvendredo`: `#![no_std]`, `#![forbid(unsafe_code)]`, sen `alloc`, sen glitkomo. |
| Aritmetiko | Nur entjeroj en `libvendredo` kaj `vendredo`: Q16.16 en `i32`, akumulilo en `i64`, saturigo kaj rondoigo eksplicitaj; tabeloj (LUT) anstataŭ `exp`/`sin`/`sqrt`. |
| Trejnilo | `trejnilo` estas ekstera ilo (`std`) por la sensreta trejnado; ĝi **rajtas** uzi `f32`/`f64`. Ĝi neniam estas parto de la inferenca vojo nek de la Kani-pruvata kerno; la eksportitaj pezoj estas kvantigitaj al entjeraj VRD1-pezoj. |
| Komandlinio | `vendredo` (bin) rajtas uzi `std` nur por enigo/eligo, dosieroj kaj argumentoj; neniun glitkomon, neniun reton. |
| Komandoj | Internaj komandoj, protokolaj nomoj, specialaj signoj kaj CLI-flagoj estas Esperantaj kaj ASCII-aj. |
| Pruvado | Ĉiu publika aritmetika aŭ indeksa kerno havas Kani-pruvon aŭ estas kovrita de pruvita alvokanto; neniu senbaza `#[allow]`. |
| Paniko | Publikaj funkcioj ne panikas por ajna enigo ene de la dokumentitaj limoj; eraroj estas `Rezulto<T>` (`Result<T, Eraro>`). |

## 3. Arĥitekturo

```
               homa ordono
                    │
                    ▼
┌──────────────────────────────────────────────────────────────┐
│ vendredo (bin, std nur por E/E)                              │
│   protokolo.rs — Esperantaj komandoj, REPL, agordoj          │
└───────────────────────────┬──────────────────────────────────┘
                            ▼
┌──────────────────────────────────────────────────────────────┐
│ libvendredo (no_std, sen alloc, sen unsafe, nur entjeroj)    │
│                                                              │
│  disponilo.rs ──▶ Divido { kodo: u16, vido: u16 }            │
│        │                                                     │
│        ├──▶ kodo.rs  (Kodo-modelo) ──▶ pensado.rs (b_k)      │
│        └──▶ vido.rs  (Vido-modelo) ──▶ pensado.rs (b_v)      │
│                            │                                 │
│                            ▼                                 │
│                   kunfando.rs ──▶ elektilo.rs ──▶ teksto     │
│                                                              │
│  fiksa · tensoro · matrico · agoj · atento · transformilo    │
│  kaŝmemoro · vortaro · tokenizilo · pesilo · pesformato     │
│  pruvoj/ (#[cfg(kani)])                                      │
└──────────────────────────────────────────────────────────────┘
```

| Tavolo | Enhavo |
| --- | --- |
| `vendredo/` | CLI kaj REPL: Esperanta ordonparsero, dosieroj, agordoj, eligo |
| `libvendredo/` | la tuta modelo: aritmetiko, transformilo, vortaro, pezformato, disponilo, pensado, kunfando, pruvoj |
| `trejnilo/` | ekstera ilo: datumtraktado, permane skribita dorsa propagado, kvantigo, eksporto al VRD1 |
| `modeloj/` | manifestoj kaj malgrandaj testaj pezoj; veraj pezoj estos alŝutitaj al Eldonoj |
| `docs/` | `PLANO.md`, poste `MEJLOSTONOJ.md`, `PRUVOJ.md`, `VORTARO.md`, `VENDREDO.md` |
| `tools/` | `versio.sh`, `dokumentaro.sh`, `kontroli-entjerecon.sh`, `kodlinioj.sh` |
| `justfile`, `deny.toml`, `.github/workflows/di.yml` | la loka kaj DI-pordego |

## 4. La modelo

### 4.1 Komuna motoro

Ambaŭ submodeloj uzas la saman motoron kaj la saman vortaron; ili malsamas nur
per la pezoj kaj per la sistema antaŭprompto.

- **Tokenizilo**: unue bajtnivela (256 bazaj signoj) por plej facila pruvado;
  poste permane skribita BPE kun lernita kunfandtabelo (celvortaro 4096).
  Ĉiu ajna bajtsekvenco estas kodebla kaj malkodebla; specialaj signoj ne
  povas esti generitaj el ordinaraj bajtoj.
- **Transformilo**: decoder-only, antaŭ-normiga RMSNorm, RoPE, kaŭza
  mem-atento MHA kun KV-kaŝmemoro, SwiGLU-MLP, ligitaj enigaj kaj eligaj
  pezoj, sen biasoj.
- **Specialaj signoj**: `<kodo>`, `<vido>`, `<penso>`, `<fino>`,
  `<uzanto>`, `<asistanto>`.
- **Kandidataj prototipaj agordoj** (ĝustigeblaj post mezurado):

  | Parametro | Kodo-1 / Vido-1 |
  | --- | --- |
  | tavoloj | 4 |
  | `d_model` | 192 |
  | kapoj | 6 |
  | `d_ff` | 512 |
  | vortaro | 4096 |
  | kunteksto | 1024 |
  | proksimumaj parametroj | ~2,6 M |
  | peza precizeco | int8 (kun entjeraj skaloj), poste int4/grupe |

### 4.2 Pezformato VRD1

- Unuaĵo `VRD1` (4 bajtoj), versio, endianeco (ĉiam eta-endiana),
  priskribo de dimensioj, priskribo de kvantigo, tabelo de sekcioj kun
  `offset` kaj `longo`, fina kontrolsumo.
- La ŝargilo legas rekte el `&[u8]` (sen `alloc`, sen mmap) per
  `from_le_bytes`; ĉiu `offset`/`longo` estas kontrolata kontraŭ la bufro
  antaŭ uzo.
- Kani pruvas, ke la ŝargilo neniam panikas por ajna bajtsekvenco, kaj ke
  malakceptitaj dosieroj ricevas precizan `Eraro`.

### 4.3 Pensintenseco

- **Pensunuo** (`1 unuo`) = unu interna penssigno (latenta pensado ĝis
  `<fino>`) aŭ unu revizia paŝo. La fina respondo ne estas pensunuo.
- `penso n` starigas la tutan buĝeton `A`; `0 <= A <= 256`
  (`MAKSIMUMA_PENSO`). Apriora valoro: `24`.
- Facilaj niveloj (konvertataj al unuoj): `malalta` = 8, `meza` = 24,
  `alta` = 64, `maksimuma` = 128.
- Ĉiu submodelo ricevas sian buĝeton `b_k` (Kodo) aŭ `b_v` (Vido) kaj
  pensas ĝis `b` penssignoj, aŭ ĝis ĝi eligas `<fino>`.
- **Gvidanto kaj kritikanto**: la submodelo kun pli granda buĝeto (ĉe egalo,
  laŭ pli alta takso) estas la gvidanto; la alia, se ĝi ricevis almenaŭ 1
  unuon, revizias la skizon (ĝi ne skribas la finan respondon mem).
- **Redisdonado**: se la gvidanto finiĝas frue kun `resto = b − uzitaj > 0`,
  `resto` povas esti donacita al la kritikanto ĝis ties kapo. La donacado
  estas finia (plej multaj 2 transigoj) kaj neniam superas `A`.
- Se `b_v == 0`, la respondo venas nur de Kodo (kaj inverse).

### 4.4 Disponilo (dinamika divido)

La disponilo transformas la ordonon en du taksojn `(s_k, s_v)` (kiom da
kodo-kapablo kaj kiom da homkompreno la ordono postulas) kaj poste en
buĝetan dividon.

**Takso.** Du anstataŭigeblaj malantaŭaĵoj, elektitaj per `enum Taksiilo`:

1. `Regula` (M4) — travidebla, permane skribita poentaro: strukturindicoj
   (kodekrampoj, `fn`, `def`, `class`, `SELECT`, `{}`, backtick), oficejaj
   vortoj, demandoj pri homoj/emocioj/ĉiutaga vivo. Ĉiu poento estas
   entjera.
2. `Lemita` (M5) — malgranda entjera MLP super la unuaj `N` ĵetonoj de la
   ordono, trejnita kune kun la disponilo; eligas du entjerajn poentarojn.

La taksoj estas en `[-1024, 1024]` (`TAKSO_MAKSO = 1024`); la buĝeta
algoritmo uzas `TAKSO_MEZO = 2048` kaj `MAKS_PEZO = 4096`, do
`w_k, w_v ∈ [1, 4096]` kaj `A · w <= 256 · 4096 = 2^20` — neniu troo.

La kvalito de la takso estas mezurata per etikeditaj ordonoj; ĝi estas
kvalita eco, ne pruvata en Kani. La buĝeta aritmetiko male estas pruvata.

**Reĝimoj** (`Reĝimo`):

| Reĝimo | Komando | Signifo |
| --- | --- | --- |
| `Memdecido` | `memdecido` | la disponilo dividas laŭ la takso |
| `NurKodo` | `kodo` | nur Kodo ricevas buĝeton |
| `NurVido` | `vido` | nur Vido ricevas buĝeton |
| `Divido` | `divido k v` | fiksa deklarita divido `(k, v)`, normigita al `A` |

**Buĝeta algoritmo (entjera, sen divido per nul):**

La kapoj estas `K_k = KAPO_KODO = 192` kaj `K_v = KAPO_VIDO = 192` (vidu
§6): unu submodelo neniam ricevas pli ol 192 pensunuojn, eĉ kiam la tuta
buĝeto estas 256. Tiel en `Memdecido` ĉiu submodelo ricevas almenaŭ 64
unuojn ĉe `A = 256`, kaj ankaŭ `NurKodo`/`NurVido` estas limigitaj per 192.

```
enigo: reĝimo, takso (s_k, s_v), buĝeto A, kapoj (K_k, K_v)
se reĝimo == NurKodo:  k = min(A, K_k);        v = 0
se reĝimo == NurVido:  k = 0;                  v = min(A, K_v)
se reĝimo == Divido(a, b):
    S = a + b            (se S == 0: k = 0, v = 0)
    k = min(A * a / S, K_k);  v = min(A - k, K_v)
se reĝimo == Memdecido:
    w_k = clamp(MEZO + s_k - s_v, 1, MAKS_PEZO)
    w_v = clamp(MEZO + s_v - s_k, 1, MAKS_PEZO)
    k = A * w_k / (w_k + w_v)       # 0 <= k <= A
    v = A - k                       # konservas la tutan buĝeton
    se k > K_k: k = K_k; v = min(A - k, K_v)
    se v > K_v: v = K_v; k = min(A - v, K_k)
```

Invariantoj (Kani-pruvataj, vidu D01–D06):

- `k + v <= A` ĉiam;
- `k <= K_k` kaj `v <= K_v` ĉiam;
- en `Memdecido`, se `A <= K_k + K_v`, tiam `k + v == A` (neniu buĝeto
  perdiĝas);
- neniu troo en `A * w / (w_k + w_v)` por `A <= 256` kaj `w <= 4096`;
- superregado ĉiam venkas la disponilon;
- monotonio: pligrandigo de `A` neniam malpligrandigas `k` aŭ `v` en
  `Memdecido` (kiam la kapoj ne tukas).

### 4.5 Ekzempla sesio

```
$ vendredo
Vendredo 0.1.0 — Kodo + Vido
> penso 32
Pensbuĝeto: 32 pensunuoj
> demandi Skribu Rust-funkcion, kiu inversigas liston
[disponilo] takso: Kodo 87 % · Vido 13 % → Kodo 28 · Vido 4
[Kodo] pensas 21/28 … <fino>
[Vido] revizias 3/4 … <fino>
<fina respondo>
> demandi Kion mi faru, se mia amiko estas malĝoja?
[disponilo] takso: Kodo 8 % · Vido 92 % → Kodo 2 · Vido 30
[Vido] pensas 19/30 … <fino>
[Kodo] revizias 2/2 … <fino>
<fina respondo>
> divido 16 16
> stato
reĝimo: Divido (Kodo 16 · Vido 16) · buĝeto 32 · disponilo: Regula
> eliro
```

## 5. Komandlinio kaj protokolo

### 5.1 Komandoj

| Komando | Argumentoj | Ago |
| --- | --- | --- |
| `helpo` | — | montras la Esperantan helpon |
| `versio` | — | montras version kaj modelajn identigilojn |
| `stato` | — | reĝimo, buĝeto, lasta divido, takso, konsumitaj unuoj |
| `demandi` | `<teksto>` | sendas demandon; linio sen komando estas same demando |
| `kodo` | — | reĝimo `NurKodo` |
| `vido` | — | reĝimo `NurVido` |
| `memdecido` | — | reĝimo `Memdecido` |
| `divido` | `<kodo> <vido>` | reĝimo `Divido` (entjeroj `0..256`) |
| `penso` | `<n>` aŭ nivelo | tuta buĝeto `0..256` aŭ `malalta/meza/alta/maksimuma` |
| `restarigu` | — | reŝargas aprioraĵojn (reĝimo `Memdecido`, buĝeto 24) |
| `legu` | `<dosiero>` | traktas dosieron de linioj kiel komandojn |
| `skribu` | `<dosiero>` | konservas la konversacion |
| `eliro` | — | finas |

- Komandnomoj kaj niveloj: puraj ASCII Esperantaj vortoj; neniu ĉapelita
  litero, neniu x-sistemo.
- Nevalidaj komandoj kaj eraroj estas Esperantaj; helpo estas Esperanta.
- La responda lingvo de la modelo sekvas la lingvon de la demando.

### 5.2 CLI-flagoj

```
vendredo [--helpo] [--versio] [--penso N]
         [--gvidilo kodo|vido|memdecido] [--unufoja "demando"]
         [--dosiero <vojo>] [--pezoj <dosiero>]
```

- `--helpo`, `--versio`: kiel la samnomaj komandoj.
- `--penso N`: tuta pensbuĝeto por la sesio.
- `--gvidilo`: elektas la reĝimon (`kodo` → `NurKodo`, `vido` → `NurVido`,
  `memdecido` → `Memdecido`).
- `--unufoja "demando"`: respondas unu demandon kaj finiĝas.
- `--dosiero <vojo>`: rulas komandodosieron (`legu`).
- `--pezoj <dosiero>`: agordas la vojon al la peza dosiero.

Ĉiuj flagnomoj estas puraj ASCII Esperantaj vortoj. La fina listo estas
fiksata en M3.

### 5.3 Protokolo

```
ordono  := "helpo" | "eliro" | "versio" | "stato" | "restarigu"
         | "kodo" | "vido" | "memdecido"
         | "penso" (entjero | "malalta" | "meza" | "alta" | "maksimuma")
         | "divido" entjero entjero
         | "demandi" teksto
         | "legu" vojo | "skribu" vojo
teksto  := ajna ne-malplena UTF-8 (ĝis `MAKSIMUMA_ORDONO`)
```

La ordonparsero estas totala funkcio: ajna bajtlinio neniam panikas; tro
longaj aŭ nevalidaj linioj ricevas Esperantan eraron.

## 6. Entjera aritmetiko kaj determinismo

- **Fiksa komo Q16.16** en `i32` por aktivigoj kaj akumulitaj valoroj;
  pezoj `i8`/`i4` kun entjera (potenca de 2) skalo; produktoj akumuliĝas en
  `i64`, poste rondoigataj per duon-al-supren (`(x + 2^(s-1)) >> s`) kaj
  saturigataj al la permesita intervalo.
- **LUT-oj**: `exp`, `sin`/`cos` (RoPE), `sqrt`/`rsqrt`, sigmo/SiLU/GELU —
  ĉiuj entjeraj tabeloj kun peco-lineara interpolado; la valoriganto estas
  permane skribita ilo (`tools/gen_lut.rs`) kaj la tabeloj estas enkorpigitaj
  kiel `const`-tabeloj (neniu `build.rs`).
- **Sampolo**: avara (apriora), temperaturo, top-k kaj top-p; PRNG estas
  permane skribita (SplitMix64) kun fiksebla semo.
- **Determinismo**: neniu glitkomo, ĉiam eta-endianaj pezoj, neniu
  nedifinita ordo; oraj elĉenoj devas esti bit-identaj sur `x86_64` kaj
  `arm64`.
### 6.1 Statikaj limoj (fiksitaj, Decido D-04)

Ĉi tiuj konstantoj estas parto de la normo; ĉiu publika API validigas la
argumentojn kontraŭ ili. La prototipaj agordoj (§4.1) restas multe sub la
limoj, do levado de la parametro-nombro ne postulas tuŝi la kernon — ĝis
la limoj. Superi ilin postulas novan decidon, ĝisdatigon de ĉi tiu tabelo
kaj re-pruvon de la tuŝitaj pruvoj.

| Konstanto | Valoro | Prototipo | Celas |
| --- | --- | --- | --- |
| `MAKSIMUMA_PENSO` | 256 | apriore 24 | tuta pensbuĝeto por unu demando |
| `KAPO_KODO` | 192 | — | plej multaj pensunuoj por Kodo |
| `KAPO_VIDO` | 192 | — | plej multaj pensunuoj por Vido |
| `MAKSIMUMA_KUNTEKSTO` | 4096 | 1024 | ĵetonoj en la kunteksto (eno + eligo) |
| `MAKSIMUMA_VORTARO` | 16384 | 4096 | grandeco de la vortaro |
| `MAKSIMUMA_TAVOLOJ` | 32 | 4 | nombro de transformilaj tavoloj |
| `MAKSIMUMA_D_MODELO` | 1024 | 192 | dimensio de la kaŝita stato |
| `MAKSIMUMA_KAPOJ` | 32 | 6 | nombro de atentaj kapoj (`d_model` estas dividebla per ĝi) |
| `MAKSIMUMA_D_FF` | 4096 | 512 | interna dimensio de SwiGLU |
| `MAKSIMUMA_ORDONO` | 8192 | — | bajtoj de unu komando aŭ demando |

Kial ĉi tiuj valoroj:

- Ĝi estas potencoj de 2 (krom la buĝetaj kapoj `3 × 2^6 = 192`), do la
  indeksaj kaj aritmetikaj pruvoj restas simplaj.
- Ili kovras la planitan kreskvojon de la kunteksto (`1024 → 4096`), de la
  vortaro (`4096 → 16384`) kaj de la larĝeco (`192 → 1024`).
- Ĉiu kalkulo en la dokumentitaj limoj restas sen troo en `i32`/`i64`: la
  plej granda akumulo estas `16384 × 65536 < 2^30` (softmaksaj pezoj) kaj
  la pezaj produktoj estas baritaj de `MAKSIMUMA_D_MODELO`-specifa
  antaŭkondiĉo de la matricaj kernoj.
- `KAPO_KODO = KAPO_VIDO = 192` (75 % de 256) malhelpas, ke unu submodelo
  glutu la tutan buĝeton; ĉe `A = 256` ĉiu ricevas almenaŭ 64 unuojn, se
  ĝi partoprenas.
- La modelaj limoj estas **supraj limoj de validigo**, ne fiksaj bufro-
  grandecoj: la alvokanto provizas buferojn laŭ la reala agordo; la
  validigilo malakceptas agordon super la limoj per `Eraro`.

## 7. Formala pruvado kaj kvalita pordego

### 7.1 Iloj kaj pordegoj

| Ilo | Kio | Kie |
| --- | --- | --- |
| Kani | entjeraj kernoj, indeksoj, buĝetaj invariantoj, sen-panikeco de ŝargilo/tokenizilo/parsero | DI-matrico `kani-kontroli`, `just pruvoj` |
| Miri | nedifinita konduto en unu-testoj | DI `miri-kontroli`, `just miri` |
| Clippy | `-D warnings`; `float_arithmetic = "deny"` en la biblioteko | loka `just kontroli`, DI |
| `cargo deny` | permesiloj (MIT/Apache-2.0/BSD-3-Clause); nula dependaĵo | DI `permesiloj-kontroli` |
| Oraj testoj | fiksaj enigoj/eligoj, inkl. malĝustaj pezoj | `cargo test` |
| Arka paritato | samaj elĉenoj sur `x86_64` kaj `arm64` | DI (QEMU) aŭ fizika arm64 |
| `tools/kontroli-entjerecon.sh` | neniuj `f32`/`f64`/`unsafe`/`alloc` en `libvendredo` | loka `just kontroli` |

- La sola loko por Kani estas GitHub Actions (`.github/workflows/di.yml`):
  unu tasko por ĉiu pruvo,
  `timeout -k 10 600 cargo kani -p libvendredo --exact --harness <pruvo>`,
  suprenigo de protokolo kiel artefakto eĉ ĉe malsukceso.
- Loke oni **ne** rulas `cargo kani` (kiel en MiKerno kaj Lumo, pro memoro);
  `just kontroli` enhavas ĉion sen Kani.
- Rust 1.100.0, eldono 2024, Kani per `model-checking/kani-github-action@v1`.
- Ĉiu pruvo havas identigilon en `docs/PRUVOJ.md` (katalogo) kaj
  referencas sekcion de ĉi tiu plano.

### 7.2 Komenca katalogo de pruvoj

| ID | Pruvo (harness) | Kio estas pruvata |
| --- | --- | --- |
| F01 | `fiksa_adicio_sen_troo` | adicio/subtraho de Q16.16 ne panikas kaj respektas saturigon |
| F02 | `fiksa_multobligo_rondoigo` | rondoigo kaj limoj de multipliko; neniuj trooj en `i64` |
| F03 | `fiksa_divido_sen_nuldivizo` | divido per nul estas rifuzata; limoj de rezulto |
| F04 | `fiksa_saturigo` | saturigaj funkcioj respektas la celan intervalon |
| F05 | `entjera_sqrt_limoj` | permana entjera sqrt/rsqrt konverĝas en fiksita nombro da paŝoj |
| F06 | `lut_eligilo` | ĉiu LUT-eligilo estas ene de la tabelo, inkl. interpolado |
| F07 | `softmax_sumo_limoj` | pezoj en `[0, 1]` (Q16), sumo en `[2^16 − V, 2^16]` |
| F08 | `prng_limoj` | PRNG eligas ĉiun biton; semo 0 ne blokiĝas |
| T01 | `tensora_indico` | tensora indeksado respektas la longojn aŭ redonas `Eraro` |
| T02 | `punkta_produto_sen_troo` | `i64`-akumulilo ne troas por la dokumentitaj limoj |
| T03 | `matrica_vektora_limoj` | matrica-vektora produto respektas eligajn limojn |
| T04 | `dimensiaj_eraroj_sen_paniko` | malkongruaj dimensioj redonas `Eraro`, neniam panikas |
| A01 | `rospecia_indico` | RoPE-indico ĉiam estas ene de la sin/cos-tabelo |
| A02 | `kv_kasmemora_skribo` | skribo/legado de KV-kaŝmemoro respektas `MAKSIMUMA_KUNTEKSTO` |
| A03 | `atentaj_pezoj_limoj` | atentaj pezoj restas en `[0, Q16_1]` |
| A04 | `kauza_masko` | estontaj pozicioj neniam estas atentataj |
| A05 | `kunteksta_limo` | pli longa sinsekvo ol la kunteksto estas rifuzata |
| V01 | `tokeniza_rondiro` | `malkode(tokenize(b)) == b` por ĉiu bajtsekvenco |
| V02 | `tokenizilo_sen_eliro` | kodigo/malkodigo neniam panikas aŭ eliras la eligbufron |
| V03 | `tokeniza_eliglongo` | eliglongo estas barita per la eniga longo |
| V04 | `kunfanda_buklo_finigas` | BPE-kunfandado finiĝas en barita nombro da paŝoj |
| P01 | `pesformato_sen_paniko` | ŝargilo neniam panikas por ajna `&[u8]` |
| P02 | `offsetoj_en_limoj` | ĉiu sekcio estas plene ene de la bufro |
| P03 | `kontrolsumo` | kontrolsuma funkcio estas limigita kaj determinisma |
| P04 | `dimensioj_limaj` | dimensioj super la statikaj limoj estas malakceptitaj |
| D01 | `divido_sumo_ne_superas` | `kodo + vido <= buĝeto` |
| D02 | `divido_kapoj` | `kodo <= kapo_kodo` kaj `vido <= kapo_vido` |
| D03 | `superregado_prioritato` | reĝimoj `NurKodo`, `NurVido`, `Divido` respektas la uzanton |
| D04 | `memdecido_monotonio` | pli granda buĝeto ne malpligrandigas iun parton |
| D05 | `redisdonado_konservas` | redisdonado ne pliigas la tutan konsumon super la buĝeto |
| D06 | `takso_sen_troo` | buĝeta aritmetiko neniam troas aŭ dividas per nul |
| S01 | `elektita_indico_en_vortaro` | la elektita ĵetono estas ene de la vortaro |
| S02 | `topk_topp_limoj` | top-k/top-p sojloj respektas la probablolimojn |
| S03 | `avara_argmax` | avara elekto redonas validan indekson |
| S04 | `prng_determinismo` | sama semo kaj vokosekvenco donas saman eligon |
| E01 | `pensado_pasxoj_en_bugxeto` | la pensbuklo uzas plej multe `b` pensunuojn |
| E02 | `frua_fino` | `<fino>` tuj finas la pensadon |
| E03 | `redisdonado_en_pensado` | la transigita buĝeto ne superas la reston |
| K01 | `komandparsero_tuteca` | ajna eniglinio donas `Ordonon | Eraro`, neniam panikon |
| K02 | `penso_validigita` | `validigi_penson` akceptas ĝuste `0..=MAKSIMUMA_PENSO`; `Ok` ⇒ en limoj, `Err` ⇒ super la limo |
| M01 | `eniga_indico_en_vortaro` | enigaj ĵetonaj indeksoj estas validaj |
| M02 | `antaueniro_sen_paniko` | antaŭeniro neniam panikas por valida agordo |
| M03 | `eligaj_logitoj_longas_vortaron` | la eliga tavolo produktas precize `vortaro` logitojn |
| M04 | `tavolaj_kapaj_indicoj` | tavolaj/kapaj indeksoj restas en limoj |
| M05 | `signoj_en_kunteksto` | generado neniam superas la kuntekston |

### 7.3 Kion la pordego ne pruvas

- Kani pruvas **sen-panikecon, limojn kaj la buĝetajn invariantojn** sur
  simbolaj enigoj ene de la dokumentitaj limoj; ĝi ne pruvas la kvaliton de
  la respondoj aŭ la trejnadon.
- Sen glitkomo en `libvendredo` kaj `vendredo`; `trejnilo` estas ekstera
  ilo, kiu rajtas uzi `f32`/`f64` kaj ne estas pruvata de Kani (Decido
  D-02, §11).
- Senfinaj bukloj kaj grandaj matricoj bezonas `#[kani::unwind(N)]` aŭ
  abstraktadon; tial la kernoj estas malgrandaj, puraj funkcioj super
  buferoj, kaj la tuta modelo estas kovrita per oraj testoj + arka paritato
  + Miri.

## 8. Deponea strukturo (cela)

```
vendredo/
├── AGENTS.md                 # laborreguloj por kontribuantoj (kreota en M0)
├── Cargo.toml                # laborloko, versio, lints
├── Cargo.lock
├── justfile
├── deny.toml
├── README.md
├── LICENSE
├── .github/workflows/di.yml
├── libvendredo/
│   ├── Cargo.toml            # no_std, neniuj dependaĵoj
│   └── src/
│       ├── lib.rs
│       ├── eraro.rs
│       ├── limoj.rs          # statikaj limoj kaj validigo (M0)
│       ├── fiksa.rs          # Q16.16, saturigo, rondoigo
│       ├── tensoro.rs
│       ├── matrico.rs        # punkta produto, matrica-vektora
│       ├── agoj.rs           # RMSNorm, LUT-oj, RoPE, SwiGLU
│       ├── atento.rs         # kaŭza MHA
│       ├── kasmemoro.rs      # KV-kaŝmemoro
│       ├── transformilo.rs   # tavolo, antaŭeniro
│       ├── vortaro.rs        # vortaro, specialaj signoj
│       ├── tokenizilo.rs     # BPE, kodigo/malkodigo
│       ├── elektilo.rs       # avara/temperaturo/top-k/top-p, PRNG
│       ├── pesformato.rs     # VRD1-kapo, kontrolsumo
│       ├── pesilo.rs         # ŝargilo, kvantizitaj pezoj
│       ├── kodo.rs           # Kodo-agordo kaj antaŭprompto
│       ├── vido.rs           # Vido-agordo kaj antaŭprompto
│       ├── disponilo.rs      # takso, reĝimoj, buĝeta divido
│       ├── pensado.rs        # pensbuklo, frua fino, redisdonado
│       ├── kunfando.rs       # gvidanto/kritikanto, kuniĝo
│       ├── protokolo.rs      # ordonparsero (sen E/E)
│       └── pruvoj/           # #[cfg(kani)] harnessoj
│           ├── limoj.rs      # K02 (M0)
│           ├── aritmetiko.rs
│           ├── tensoro.rs
│           ├── atento.rs
│           ├── vortaro.rs
│           ├── pezoj.rs
│           ├── dispono.rs
│           ├── elektilo.rs
│           ├── pensado.rs
│           ├── protokolo.rs
│           └── modelo.rs
├── vendredo/
│   ├── Cargo.toml            # bin; std nur por E/E/dosieroj
│   └── src/main.rs
├── trejnilo/
│   ├── Cargo.toml            # ekstera ilo, std
│   └── src/
│       ├── main.rs
│       ├── datumoj.rs
│       ├── dorsa.rs          # permana dorsa propagado
│       ├── optimalizilo.rs   # AdamW permane
│       ├── bpe.rs            # lernado de la kunfandtabelo
│       └── kvantigo.rs       # eksporto al VRD1
├── modeloj/
│   ├── manifestoj.toml       # agordoj de Kodo-1, Vido-1, ...
│   └── testaj/               # malgrandaj oraj pezoj
├── docs/
│   ├── PLANO.md
│   ├── VENDREDO.md           # fiksita normo post M4
│   ├── MEJLOSTONOJ.md
│   ├── PRUVOJ.md
│   ├── DATUMOJ.md
│   └── VORTARO.md
├── tools/
│   ├── versio.sh
│   ├── kontroli-entjerecon.sh
│   ├── gen_lut.rs            # permane rulata generatoro de LUT-oj
│   └── kodlinioj.sh
└── tradukoj/                 # laŭbezone
```

## 9. Mejloŝtonoj

Versia skemo: **Mejloŝtono `Mx` → `0.x.y`**; **Fazo `y+1` → `0.x.y`**
(do M0 → `0.0.x`, M1 Fazo 1 → `0.1.0`, M4 Fazo 2 → `0.4.1`). Unua stabila
eldono post M7: `1.0.0`.

| Mejloŝtono | Versio | Enhavo | Eliro |
| --- | --- | --- | --- |
| **M0 Fundamento** | `0.0.x` | laborloko, `AGENTS.md`, `justfile`, `deny.toml`, DI-skizo, biblioteka skeleto (`no_std`, `forbid(unsafe)`), unua Kani-pruvo kaj Miri, `tools/` | `just kontroli` verda; DI-matrico kun 1 pruvo verda |
| **M1 Entjera kalkulo** | `0.1.x` | Q16.16, saturigo/rondoigo, tensoro, punkta produto, matrica-vektora, LUT-oj, entjera sqrt, PRNG | pruvoj F01–F08, T01–T04; oraj testoj |
| **M2 Transformila motoro** | `0.2.x` | bajtnivela tokenizilo, enigaĵo, RMSNorm, RoPE, kaŭza MHA, KV-kaŝmemoro, SwiGLU, eliga tavolo, elektilo; skalaraj referencaj funkcioj | pruvoj A01–A05, V01–V04, S01–S04; malgranda ludilo-transformilo generas tekston; paritato x86_64/arm64 |
| **M3 Pezoj kaj komandoj** | `0.3.x` | pezformato VRD1, ŝargilo, kvantigo int8, du agordoj (Kodo/Vido), CLI-skeleto kun Esperantaj komandoj (`helpo`, `demandi`, `stato`, `eliro`) | pruvoj P01–P04, K01–K02, M01–M05; oraj generoj; `vendredo` REPL funkcias kun simulitaj pezoj |
| **M4 Disponilo kaj pensado** | `0.4.x` | regula taksiilo, reĝimoj, buĝeta dispono, pensbuklo kun frua fino kaj redisdonado, gvidanto/kritikanto, ĉiuj komandoj (`penso`, `divido`, `kodo`, `vido`, `memdecido`, `restarigu`, `legu`, `skribu`) | pruvoj D01–D06, E01–E03; elĉena sesio kiel §4.5; dokumentado `VENDREDO.md` + `PRUVOJ.md` |
| **M5 Trejnilo kaj unuaj modeloj** | `0.5.x` | `trejnilo` (permane skribita; `f32`/`f64` permesitaj): datumŝargado, permana dorsa propagado, AdamW, BPE-lernado, kvantigo; plurlingva datumkolekto kaj etikedo por Kodo/Vido; trejnado de **Kodo-1** kaj **Vido-1** (~2,6 M); lemta taksiilo | `DATUMOJ.md`; eksportitaj VRD1-pezoj; honestaj mezuroj pri kodo/oficejo (Kodo) kaj kompreno/emocio (Vido); taksa precizeco |
| **M6 Efikeco kaj skalo** | `0.6.x` | laborspaca reuzo, int4/grupa kvantigo, pli longa kunteksto, rapidecmezuroj, arka paritato en DI; **laŭetapaj eldonoj** de pli grandaj modeloj (**Kodo-2/Vido-2**, …) ĝis la statikaj limoj | buĝetaj mezuroj; ĉiuj oraj elĉenoj paritataj; ĉiu pli granda eldono raportas agordon, datumaron, mezurojn kaj SHA-256 |
| **M7 Pordego kaj 1.0** | `0.7.x` → `1.0.0` | kompletigo de la pruvokatalogo, fuzaj testoj, retejo/dokumentaro, eldonoj kun kontrolsumoj, `README` fina | tuta DI-matrico verda; `1.0.0`-eldono kun pezoj kaj dosieroj |

Ĉiu Fazo estas aparta tasko; oni efektivigas nur la Fazon indikitan de la
uzanto (kiel en MiKerno).

**Laŭetapa eldonado de modeloj (Decido D-01).** La unua publika modelo
estas la malgranda, pruvebla, honeste mezurita **Kodo-1/Vido-1** (~2,6 M
parametroj). Poste oni eldonas laŭvice modelojn kun pli da parametroj
(Kodo-2/Vido-2, Kodo-3/Vido-3, …), ĉiufoje kiel apartan pezan eldonon
(kaj, se necese, novan kodaĵversion) kun propra `manifestoj.toml`-agordo,
propra mezurraporto kaj SHA-256. La kresko okazas laŭ la statikaj limoj
de §6.1; superi ilin postulas decidon, ĝisdatigon de la tabelo kaj
re-pruvon.

## 10. Trejnado kaj datumoj

- `trejnilo` estas permane skribita, sen eksteraj kestoj; ĝi uzas la saman
  modelan difinon kiel `libvendredo` (komuna geometrio, sed sendependaj
  koderoj pro la `no_std`/`std`-disiĝo).
- **Aritmetiko de trejnado (Decido D-02)**: `trejnilo` rajtas uzi
  `f32`/`f64` en `std`. La inferenca biblioteko kaj la CLI restas tute
  entjeraj (`f32`/`f64` malpermesitaj); la eksporto al VRD1 kvantigas la
  lernitajn pezojn al `i8`/`i4` kun entjeraj skaloj.
- **Datumoj**:
  - Kodo: permesile liberigitaj kodprojektoj, oficejaj taskoj, strukturitaj
    dokumentoj, kodaj demandoj/respondoj;
  - Vido: ĉiutagaj konsiloj, kompreno de emocioj/intencoj, konversaciaj
    ekzemploj; neniuj personaj datumoj sen konsento.
  - **Lingvoj (Decido D-03)**: neniu lingva limigo — la datumaro povas
    enhavi la anglan, francan, ĉinan, japanan, korean, rusan, Esperanton
    kaj aliajn lingvojn. La bajtnivela tokenizilo povas kodi ĉiun
    UTF-8-ĉenon; la BPE-kunfandtabelo estas lernata sur la elektita
    plurlingva miksaĵo.
  - La fontoj, lingvoj, permesiloj kaj etikedo estas dokumentitaj en
    `docs/DATUMOJ.md`.
- **Etikedoj por la disponilo**: ĉiu trejna demando ricevas du etikedojn
  `(bezono_kodo, bezono_vido)`; la lemta taksiilo estas trejnita sur ili.
- **Honesteco**: mezuroj estos raportitaj kun la agordo, la datumaro kaj la
  limoj; oni ne prezentos la prototipon kiel ĝeneralan modelon. Ĉiu pli
  granda modelo eldoniĝas nur post propra mezurraporto.

## 11. Fiksitaj decidoj (2026-12-28)

| ID | Decido |
| --- | --- |
| D-01 | La unua celo estas **malgranda, pruvebla kaj honeste mezurita modelo (~2,6 M parametroj)**; poste oni eldonas laŭetape modelojn kun ĉiam pli da parametroj, ĉiu kun agordo, datumaro, mezuroj kaj SHA-256. |
| D-02 | `trejnilo` (ekstera, `std`, sensreta) **rajtas uzi `f32`/`f64`**; `libvendredo` kaj la tuta inferenca vojo restas pure entjeraj kaj Kani-pruvataj. |
| D-03 | **Neniu lingva limigo por trejndatumoj**: la angla, franca, ĉina, japana, korea, rusa, Esperanto kaj aliaj lingvoj estas bonvenaj. |
| D-04 | La statikaj limoj de §6.1 estas fiksitaj: `MAKSIMUMA_PENSO = 256`, `KAPO_KODO = KAPO_VIDO = 192`, `MAKSIMUMA_KUNTEKSTO = 4096`, `MAKSIMUMA_VORTARO = 16384`, `MAKSIMUMA_TAVOLOJ = 32`, `MAKSIMUMA_D_MODELO = 1024`, `MAKSIMUMA_KAPOJ = 32`, `MAKSIMUMA_D_FF = 4096`, `MAKSIMUMA_ORDONO = 8192`. |

## 12. Restantaj riskoj kaj malfermitaj punktoj

1. **Efikeco**: malgranda modelo (~2,6 M) estos limigita; la celo de M5–M6
   estas honestaj prototipaj kapabloj, ne komparebleco kun grandaj modeloj.
   La kresko dependas de datumoj, komputado kaj mezuroj.
2. **Trejnado kaj datumoj**: grandaj plurlingvaj datumoj postulas
   komputadon kaj zorgan traktadon de permesiloj; `DATUMOJ.md` devas resti
   ĝisdatigita. La kvalito de la etikedoj por la disponilo rekte influas
   la prudenton de la buĝetdivido.
3. **Surlokaj rimedoj**: ĉu la CLI mem estu iam `no_std`/sen `alloc` (ekz.
   por integriĝo kun MiKerno/Horizonto)? La plano tenas la bibliotekon
   tute sendependan kaj la CLI-on simpla; tio restas malfermita punkto.
4. **Pezoj en la deponejo**: grandaj pezoj ne apartenas al git; ili iros al
   Eldonoj kun SHA-256, kiel la ISO-oj de MiKerno.
5. **Pruvaj limoj**: Kani kovras la entjerajn kernojn kaj la buĝetajn
   invariantojn, ne la kvaliton de la respondoj; Miri, oraj testoj kaj arka
   paritato restas devigaj.
