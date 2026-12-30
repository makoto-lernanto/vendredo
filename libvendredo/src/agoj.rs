//! Entjeraj agoj: kvadrata radiko, LUT-oj kaj softmax.
//!
//! Ĉiuj tabeloj estas permane skribitaj `const`-tabeloj kun peco-lineara
//! interpolado; neniu glitkoma funkcio estas uzata.

use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::{Q16_UNU, dividi, multipliki, saturi_al_intervalon, saturi_i64, subtrahi};
use crate::limoj::{MAKSIMUMA_D_MODELO, MAKSIMUMA_VORTARO};

/// Tabelo de `exp(-x)` en Q16.16 por `x = i / 32`, `i = 0..=256`
/// (do `x` de 0 ĝis 8).
pub const EXP_NEG: [i32; 257] = [
    65536, 63520, 61565, 59671, 57835, 56056, 54331, 52660, 51039, 49469, 47947, 46472, 45042,
    43656, 42313, 41011, 39750, 38527, 37341, 36192, 35079, 34000, 32954, 31940, 30957, 30005,
    29081, 28187, 27319, 26479, 25664, 24875, 24109, 23368, 22649, 21952, 21276, 20622, 19987,
    19372, 18776, 18199, 17639, 17096, 16570, 16060, 15566, 15087, 14623, 14173, 13737, 13314,
    12905, 12508, 12123, 11750, 11388, 11038, 10698, 10369, 10050, 9741, 9441, 9151, 8869, 8596,
    8332, 8076, 7827, 7586, 7353, 7127, 6907, 6695, 6489, 6289, 6096, 5908, 5726, 5550, 5380, 5214,
    5054, 4898, 4747, 4601, 4460, 4323, 4190, 4061, 3936, 3815, 3697, 3584, 3473, 3366, 3263, 3162,
    3065, 2971, 2879, 2791, 2705, 2622, 2541, 2463, 2387, 2314, 2243, 2174, 2107, 2042, 1979, 1918,
    1859, 1802, 1746, 1693, 1641, 1590, 1541, 1494, 1448, 1403, 1360, 1318, 1278, 1238, 1200, 1163,
    1128, 1093, 1059, 1027, 995, 964, 935, 906, 878, 851, 825, 800, 775, 751, 728, 706, 684, 663,
    642, 623, 604, 585, 567, 550, 533, 516, 500, 485, 470, 456, 442, 428, 415, 402, 390, 378, 366,
    355, 344, 333, 323, 313, 303, 294, 285, 276, 268, 260, 252, 244, 236, 229, 222, 215, 209, 202,
    196, 190, 184, 178, 173, 168, 162, 157, 153, 148, 143, 139, 135, 131, 127, 123, 119, 115, 112,
    108, 105, 102, 99, 95, 93, 90, 87, 84, 82, 79, 77, 74, 72, 70, 68, 66, 64, 62, 60, 58, 56, 54,
    53, 51, 50, 48, 47, 45, 44, 42, 41, 40, 39, 37, 36, 35, 34, 33, 32, 31, 30, 29, 28, 27, 27, 26,
    25, 24, 23, 23, 22,
];

/// Entjera kvadrata radiko `floor(sqrt(n))` por ĉiu `u64`.
///
/// Uzas precize 32 paŝojn de la permana bitpara algoritmo; neniam panikas.
pub fn entjera_sqrt(n: u64) -> u32 {
    let mut resto = n;
    let mut radiko: u64 = 0;
    let mut unuo: u64 = 1 << 62;
    for _ in 0..32 {
        let provo = radiko | unuo;
        radiko >>= 1;
        if resto >= provo {
            resto -= provo;
            radiko |= unuo;
        }
        unuo >>= 2;
    }
    radiko as u32
}

/// Kvadrata radiko en Q16.16 por neegativa `x`.
///
/// # Eraroj
///
/// Redonas `Eraro::NegativaValoro`, se `x < 0`.
pub fn sqrt_q16(x: i32) -> Rezulto<i32> {
    if x < 0 {
        return Err(Eraro::NegativaValoro);
    }
    Ok(entjera_sqrt((x as u64) << 16) as i32)
}

/// Inversa kvadrata radiko en Q16.16 por pozitiva `x`.
///
/// # Eraroj
///
/// Redonas `Eraro::NegativaValoro`, se `x <= 0`.
pub fn inversa_sqrt_q16(x: i32) -> Rezulto<i32> {
    if x <= 0 {
        return Err(Eraro::NegativaValoro);
    }
    let radiko = entjera_sqrt((x as u64) << 16);
    if radiko == 0 {
        return Err(Eraro::TroaValoro);
    }
    let valoroj = (1u64 << 32) / u64::from(radiko);
    if valoroj > i32::MAX as u64 {
        return Err(Eraro::TroaValoro);
    }
    Ok(valoroj as i32)
}

/// Multiplikas `diferenco` per 16-bita `frakcio` per ŝovoj kaj adicioj
/// anstataŭ 64-bita multipliko; la rezulto estas ekzakta sen troo por
/// la diferencoj de `i32` kaj `frakcio` en `[0, 65535]`.
fn multipliki_frakcio(diferenco: i64, frakcio: i64) -> i64 {
    let mut termo = diferenco;
    let mut f = frakcio & 0xFFFF;
    let mut produto: i64 = 0;
    for _ in 0..16 {
        let masko = (f & 1).wrapping_neg();
        produto = produto.wrapping_add(termo & masko);
        termo = termo.wrapping_shl(1);
        f >>= 1;
    }
    produto
}

/// Peco-lineara elserĉo en tabelo de Q16.16-valoroj.
///
/// `pozicio` estas Q16.16-indekso: `0` estas la unua elemento,
/// `1 << 16` la dua. La enigo estas limigita al la tabelo, do ne ekzistas
/// eliro; tabelo malplena redonas `0`.
pub fn elserci_linie(valoroj: &[i32], pozicio: i32) -> i32 {
    if valoroj.is_empty() {
        return 0;
    }
    let last = valoroj.len() - 1;
    let poz = if pozicio < 0 { 0 } else { pozicio };
    let mut indekso = (poz >> 16) as usize;
    let mut frakcio = i64::from(poz & 0xFFFF);
    if indekso >= last {
        indekso = last;
        frakcio = 0;
    }
    let maldekstra = i64::from(valoroj[indekso]);
    let dekstra = if frakcio == 0 {
        maldekstra
    } else {
        i64::from(valoroj[indekso + 1])
    };
    let interpolita = multipliki_frakcio(dekstra - maldekstra, frakcio);
    let valoro = maldekstra.saturating_add(interpolita >> 16);
    saturi_i64(valoro)
}

/// Proksimuma `exp(-x)` en Q16.16 por `x >= 0` per `EXP_NEG`.
///
/// Por `x <= 0` redonas `1.0` (65536); por `x >= 8` redonas la lastan
/// tabelan valoron.
pub fn exp_negativa(x: i32) -> i32 {
    let limigita = x.clamp(0, 8 * Q16_UNU);
    let pozicio = limigita << 5;
    elserci_linie(&EXP_NEG, pozicio)
}

/// Normaligas unu nenegativan pezon per `sumo` en Q16.16.
///
/// La rezulto estas `floor(pezo * 2^16 / sumo)` kiam `0 <= pezo <= sumo`
/// (do en `[0, Q16_UNU]`); alie ĝi estas saturigita al `[0, Q16_UNU]`.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro`, se `pezo < 0` aŭ `sumo <= 0`.
pub fn normaligi_pezon(pezo: i32, sumo: i64) -> Rezulto<i32> {
    if pezo < 0 || sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    let valoro = (i64::from(pezo) << 16) / sumo;
    Ok(saturi_al_intervalon(valoro, 0, Q16_UNU))
}

/// Normaligas nenegativajn pezojn per unu fojaj `sumo` en Q16.16.
///
/// Ĉiu rezulto estas `floor(pezo * 2^16 / sumo)`, do en `[0, Q16_UNU]`
/// kiam `sumo` estas la sumo de la enigaj pezoj.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro` por malplena tabelo, tro longa tabelo,
/// `sumo <= 0` aŭ negativa pezo.
pub fn normaligi_pezojn(pezoj: &mut [i32], sumo: i64) -> Rezulto<()> {
    let n = pezoj.len();
    if n == 0 || n > usize::from(MAKSIMUMA_VORTARO) || sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    for pezo in pezoj.iter_mut() {
        *pezo = normaligi_pezon(*pezo, sumo)?;
    }
    Ok(())
}

/// Entjera softmax super `logitoj` en Q16.16.
///
/// La eligaj pezoj estas en `[0, Q16_UNU]` kaj ilia sumo estas en
/// `[Q16_UNU - V, Q16_UNU]`, kie `V` estas la nombro da logitoj.
///
/// # Eraroj
///
/// Redonas `Eraro::NeakordajDimensioj`, se la longoj malsamas, kaj
/// `Eraro::TroaValoro` por malplena aŭ tro longa enigo.
pub fn softmax(logitoj: &[i32], eligo: &mut [i32]) -> Rezulto<()> {
    let n = logitoj.len();
    if n == 0 || n > usize::from(MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    if eligo.len() != n {
        return Err(Eraro::NeakordajDimensioj);
    }
    let mut maks = logitoj[0];
    for &logito in &logitoj[1..] {
        if logito > maks {
            maks = logito;
        }
    }
    let mut sumo: i64 = 0;
    for (logito, cilo) in logitoj.iter().zip(eligo.iter_mut()) {
        let pezo = exp_negativa(subtrahi(maks, *logito));
        *cilo = pezo;
        sumo += i64::from(pezo);
    }
    if sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    normaligi_pezojn(eligo, sumo)
}

/// Tabelo de `sin(x)` en Q16.16 por kvarona turno `x = k * (π/2) / 256`,
/// `k = 0..=256`.
pub const SIN_KVARTO: [i32; 257] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3216, 3617, 4019, 4420, 4821, 5222, 5623, 6023,
    6424, 6824, 7224, 7623, 8022, 8421, 8820, 9218, 9616, 10014, 10411, 10808, 11204, 11600, 11996,
    12391, 12785, 13180, 13573, 13966, 14359, 14751, 15143, 15534, 15924, 16314, 16703, 17091,
    17479, 17867, 18253, 18639, 19024, 19409, 19792, 20175, 20557, 20939, 21320, 21699, 22078,
    22457, 22834, 23210, 23586, 23961, 24335, 24708, 25080, 25451, 25821, 26190, 26558, 26925,
    27291, 27656, 28020, 28383, 28745, 29106, 29466, 29824, 30182, 30538, 30893, 31248, 31600,
    31952, 32303, 32652, 33000, 33347, 33692, 34037, 34380, 34721, 35062, 35401, 35738, 36075,
    36410, 36744, 37076, 37407, 37736, 38064, 38391, 38716, 39040, 39362, 39683, 40002, 40320,
    40636, 40951, 41264, 41576, 41886, 42194, 42501, 42806, 43110, 43412, 43713, 44011, 44308,
    44604, 44898, 45190, 45480, 45769, 46056, 46341, 46624, 46906, 47186, 47464, 47741, 48015,
    48288, 48559, 48828, 49095, 49361, 49624, 49886, 50146, 50404, 50660, 50914, 51166, 51417,
    51665, 51911, 52156, 52398, 52639, 52878, 53114, 53349, 53581, 53812, 54040, 54267, 54491,
    54714, 54934, 55152, 55368, 55582, 55794, 56004, 56212, 56418, 56621, 56823, 57022, 57219,
    57414, 57607, 57798, 57986, 58172, 58356, 58538, 58718, 58896, 59071, 59244, 59415, 59583,
    59750, 59914, 60075, 60235, 60392, 60547, 60700, 60851, 60999, 61145, 61288, 61429, 61568,
    61705, 61839, 61971, 62101, 62228, 62353, 62476, 62596, 62714, 62830, 62943, 63054, 63162,
    63268, 63372, 63473, 63572, 63668, 63763, 63854, 63944, 64031, 64115, 64197, 64277, 64354,
    64429, 64501, 64571, 64639, 64704, 64766, 64827, 64884, 64940, 64993, 65043, 65091, 65137,
    65180, 65220, 65259, 65294, 65328, 65358, 65387, 65413, 65436, 65457, 65476, 65492, 65505,
    65516, 65525, 65531, 65535, 65536,
];

/// Tabelo de turnaj frekvencoj por RoPE en Q16.16, indeksita per
/// `k = 0..=255`: `10000^(-k/256) / (2π) * 2^16`.
pub const ROPE_FREKV: [u16; 256] = [
    10430, 10062, 9706, 9363, 9032, 8713, 8405, 8108, 7822, 7545, 7279, 7021, 6773, 6534, 6303,
    6080, 5865, 5658, 5458, 5265, 5079, 4900, 4727, 4560, 4398, 4243, 4093, 3948, 3809, 3674, 3544,
    3419, 3298, 3182, 3069, 2961, 2856, 2755, 2658, 2564, 2473, 2386, 2302, 2220, 2142, 2066, 1993,
    1923, 1855, 1789, 1726, 1665, 1606, 1549, 1495, 1442, 1391, 1342, 1294, 1249, 1204, 1162, 1121,
    1081, 1043, 1006, 971, 936, 903, 871, 841, 811, 782, 755, 728, 702, 677, 653, 630, 608, 587,
    566, 546, 527, 508, 490, 473, 456, 440, 424, 409, 395, 381, 367, 354, 342, 330, 318, 307, 296,
    286, 276, 266, 256, 247, 239, 230, 222, 214, 207, 199, 192, 185, 179, 173, 167, 161, 155, 149,
    144, 139, 134, 129, 125, 120, 116, 112, 108, 104, 101, 97, 94, 90, 87, 84, 81, 78, 75, 73, 70,
    68, 65, 63, 61, 59, 57, 55, 53, 51, 49, 47, 46, 44, 42, 41, 39, 38, 37, 35, 34, 33, 32, 31, 30,
    29, 28, 27, 26, 25, 24, 23, 22, 21, 21, 20, 19, 19, 18, 17, 17, 16, 15, 15, 14, 14, 13, 13, 12,
    12, 12, 11, 11, 10, 10, 10, 9, 9, 9, 8, 8, 8, 8, 7, 7, 7, 7, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 4,
    4, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1,
];

/// Indekso en `SIN_KVARTO` por kvarona pozicio `0..=16384` (unu kvarona
/// turno estas `2^14` unuoj). Valoroj pli grandaj estas limigitaj al la
/// fino de la kvarona turno.
pub fn sin_tabela_indico(pozicio: u16) -> usize {
    usize::from(pozicio.min(16_384)) >> 6
}

/// Sinuso de kvarona turno `pozicio` (`0..=16384` estas `0..=π/2`).
fn sin_kvarono(pozicio: u16) -> i32 {
    let limigita = pozicio.min(16_384);
    let tabela_pozicio = i32::from(limigita) << 10;
    elserci_linie(&SIN_KVARTO, tabela_pozicio)
}

/// Sinuso kaj kosinuso de angulo `fazo` esprimita en Q16.16 turnoj
/// (`65536` estas plena turno).
///
/// La rezulto estas paro `(sin, cos)` en Q16.16. Ĉiu `u16` estas valida
/// fazo, do la funkcio neniam panikas.
pub fn sin_kosinuso(fazo: u16) -> (i32, i32) {
    let kvadranto = fazo >> 14;
    let resto = fazo & 0x3FFF;
    let komplemento = 16_384 - resto;
    match kvadranto {
        0 => (sin_kvarono(resto), sin_kvarono(komplemento)),
        1 => (sin_kvarono(komplemento), -sin_kvarono(resto)),
        2 => (-sin_kvarono(resto), -sin_kvarono(komplemento)),
        _ => (-sin_kvarono(komplemento), sin_kvarono(resto)),
    }
}

/// Sinuso de angulo `fazo` en Q16.16 turnoj.
pub fn sin_q16(fazo: u16) -> i32 {
    sin_kosinuso(fazo).0
}

/// Kosinuso de angulo `fazo` en Q16.16 turnoj.
pub fn kosinuso_q16(fazo: u16) -> i32 {
    sin_kosinuso(fazo).1
}

/// Turna frekvenco de RoPE por paro `paro` en kapo de dimensio
/// `kapo_dimensio`.
///
/// # Eraroj
///
/// Redonas `Eraro::NeakordajDimensioj`, se `kapo_dimensio` ne estas
/// para aŭ estas ekster la statikaj limoj, kaj `Eraro::IndeksoElLimoj`,
/// se `paro` estas ekster `0..kapo_dimensio / 2`.
pub fn rope_frekvenco(paro: usize, kapo_dimensio: usize) -> Rezulto<u16> {
    if kapo_dimensio == 0
        || kapo_dimensio > usize::from(MAKSIMUMA_D_MODELO)
        || !kapo_dimensio.is_multiple_of(2)
    {
        return Err(Eraro::NeakordajDimensioj);
    }
    let duono = kapo_dimensio / 2;
    if paro >= duono {
        return Err(Eraro::IndeksoElLimoj);
    }
    let indekso = (paro * 2 * 256) / kapo_dimensio;
    ROPE_FREKV
        .get(indekso)
        .copied()
        .ok_or(Eraro::IndeksoElLimoj)
}

/// RMSNorm: normaligas per la inversa kvadrata mezo kaj multiplikas per
/// la pezaj `pezoj` (Q16.16).
///
/// La normigilo estas antaŭ-normiga kaj neniam panikas por longoj en la
/// dokumentitaj limoj.
///
/// # Eraroj
///
/// `Eraro::TroaValoro` se `enigo` estas malplena aŭ tro longa;
/// `Eraro::NeakordajDimensioj` se la longoj de la tri argumentoj ne
/// kongruas.
pub fn rmsnorm(enigo: &[i32], pezoj: &[i32], eligo: &mut [i32]) -> Rezulto<()> {
    let n = enigo.len();
    if n == 0 || n > usize::from(MAKSIMUMA_D_MODELO) {
        return Err(Eraro::TroaValoro);
    }
    if pezoj.len() != n || eligo.len() != n {
        return Err(Eraro::NeakordajDimensioj);
    }
    let mut sumo: i64 = 0;
    for &x in enigo {
        sumo = sumo.saturating_add(i64::from(multipliki(x, x)));
    }
    let mezo = sumo / (n as i64);
    let kun_eps = mezo.saturating_add(1);
    let rms = sqrt_q16(saturi_i64(kun_eps))?;
    let inverso = dividi(Q16_UNU, rms)?;
    for ((&x, &w), cilo) in enigo.iter().zip(pezoj.iter()).zip(eligo.iter_mut()) {
        let normigita = multipliki(x, inverso);
        *cilo = multipliki(normigita, w);
    }
    Ok(())
}

/// Sigmoido en Q16.16 per la tabelo `EXP_NEG`.
fn sigmo_q16(x: i32) -> i32 {
    let limo = 8 * Q16_UNU;
    if x >= limo {
        return Q16_UNU;
    }
    if x <= -limo {
        return 0;
    }
    let e = if x >= 0 {
        exp_negativa(x)
    } else {
        exp_negativa(-x)
    };
    let numeratoro = if x >= 0 {
        i64::from(Q16_UNU) << 16
    } else {
        i64::from(e) << 16
    };
    let denominatoro = i64::from(Q16_UNU) + i64::from(e);
    (numeratoro / denominatoro) as i32
}

/// SiLU (Swish) en Q16.16: `x · σ(x)`.
pub(crate) fn silu_q16(x: i32) -> i32 {
    multipliki(x, sigmo_q16(x))
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn sqrt_kaj_rsqrt_oraj_valoroj() {
        assert_eq!(entjera_sqrt(0), 0);
        assert_eq!(entjera_sqrt(1), 1);
        assert_eq!(entjera_sqrt(15), 3);
        assert_eq!(entjera_sqrt(16), 4);
        assert_eq!(entjera_sqrt(u64::MAX), u32::MAX);
        assert_eq!(sqrt_q16(0), Ok(0));
        assert_eq!(sqrt_q16(Q16_UNU), Ok(256 * 256));
        assert_eq!(sqrt_q16(-1), Err(Eraro::NegativaValoro));
        assert_eq!(inversa_sqrt_q16(0), Err(Eraro::NegativaValoro));
        assert_eq!(inversa_sqrt_q16(Q16_UNU), Ok(Q16_UNU));
        assert_eq!(inversa_sqrt_q16(-1), Err(Eraro::NegativaValoro));
    }

    #[test]
    fn lut_oraj_valoroj() {
        assert_eq!(exp_negativa(0), 65536);
        assert_eq!(exp_negativa(-100), 65536);
        assert_eq!(exp_negativa(Q16_UNU), 24109);
        assert_eq!(exp_negativa(8 * Q16_UNU), 22);
        assert_eq!(exp_negativa(i32::MAX), 22);
        assert_eq!(elserci_linie(&[], 123), 0);
        assert_eq!(elserci_linie(&[10], i32::MAX), 10);
        assert_eq!(elserci_linie(&[0, 100], -5), 0);
        assert_eq!(elserci_linie(&[0, 100], Q16_UNU / 2), 50);
    }

    #[test]
    fn softmax_oraj_valoroj() {
        let mut eligo = [0i32; 2];
        assert!(softmax(&[0, 0], &mut eligo).is_ok());
        assert_eq!(eligo, [Q16_UNU / 2, Q16_UNU / 2]);
        let mut eligo = [0i32; 1];
        assert!(softmax(&[123], &mut eligo).is_ok());
        assert_eq!(eligo, [Q16_UNU]);
        let mut eligo = [0i32; 3];
        assert_eq!(softmax(&[1, 2], &mut eligo), Err(Eraro::NeakordajDimensioj));
        assert_eq!(softmax(&[], &mut []), Err(Eraro::TroaValoro));
        let mut eligo = [0i32; 4];
        assert!(softmax(&[0, Q16_UNU, -Q16_UNU, 0], &mut eligo).is_ok());
        let sumo: i64 = eligo.iter().map(|&v| i64::from(v)).sum();
        assert!(sumo <= i64::from(Q16_UNU));
        assert!(sumo >= i64::from(Q16_UNU) - 4);
    }

    #[test]
    fn sin_kaj_kosinuso_oraj_valoroj() {
        assert_eq!(sin_kosinuso(0), (0, Q16_UNU));
        assert_eq!(sin_kosinuso(16_384), (Q16_UNU, 0));
        assert_eq!(sin_kosinuso(32_768), (0, -Q16_UNU));
        assert_eq!(sin_kosinuso(49_152), (-Q16_UNU, 0));
        assert_eq!(sin_tabela_indico(0), 0);
        assert_eq!(sin_tabela_indico(16_384), 256);
        assert_eq!(sin_tabela_indico(u16::MAX), 256);
        assert_eq!(sin_q16(8192), kosinuso_q16(8192));
        assert_eq!(kosinuso_q16(8192), sin_q16(8192));
    }

    #[test]
    fn rope_frekvenco_oraj_valoroj() {
        assert_eq!(rope_frekvenco(0, 4), Ok(10430));
        assert_eq!(rope_frekvenco(1, 4), Ok(ROPE_FREKV[128]));
        assert_eq!(rope_frekvenco(2, 4), Err(Eraro::IndeksoElLimoj));
        assert_eq!(rope_frekvenco(0, 3), Err(Eraro::NeakordajDimensioj));
        assert_eq!(rope_frekvenco(0, 0), Err(Eraro::NeakordajDimensioj));
    }

    #[test]
    fn rmsnorm_oraj_valoroj() {
        let enigo = [Q16_UNU, Q16_UNU];
        let pezoj = [Q16_UNU, Q16_UNU];
        let mut eligo = [0i32; 2];
        assert_eq!(rmsnorm(&enigo, &pezoj, &mut eligo), Ok(()));
        assert!((eligo[0] - Q16_UNU).abs() <= 2);
        assert!((eligo[1] - Q16_UNU).abs() <= 2);
        let nulo = [0i32; 2];
        assert_eq!(rmsnorm(&nulo, &pezoj, &mut eligo), Ok(()));
        assert_eq!(eligo, [0, 0]);
        assert_eq!(rmsnorm(&[], &[], &mut []), Err(Eraro::TroaValoro));
        assert_eq!(
            rmsnorm(&enigo, &pezoj[..1], &mut eligo),
            Err(Eraro::NeakordajDimensioj)
        );
    }

    #[test]
    fn silu_oraj_valoroj() {
        assert_eq!(silu_q16(0), 0);
        assert!(silu_q16(Q16_UNU) > 0);
        assert!(silu_q16(-Q16_UNU) < 0);
        assert_eq!(sigmo_q16(0), Q16_UNU / 2);
        assert_eq!(sigmo_q16(8 * Q16_UNU), Q16_UNU);
        assert_eq!(sigmo_q16(-8 * Q16_UNU), 0);
    }
}
