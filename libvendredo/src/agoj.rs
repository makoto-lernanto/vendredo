//! Entjeraj agoj: kvadrata radiko, LUT-oj kaj softmax.
//!
//! Ĉiuj tabeloj estas permane skribitaj `const`-tabeloj kun peco-lineara
//! interpolado; neniu glitkoma funkcio estas uzata.

use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::{Q16_UNU, saturi_al_intervalon, saturi_i64, subtrahi};
use crate::limoj::MAKSIMUMA_KUNTEKSTO;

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
    if n == 0 || n > usize::from(MAKSIMUMA_KUNTEKSTO) || sumo <= 0 {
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
    if n == 0 || n > usize::from(MAKSIMUMA_KUNTEKSTO) {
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
}
