//! Punkta produto kaj matrica-vektora multipliko.
//!
//! Aktivigoj estas Q16.16 (`i32`), pezoj estas kvantizitaj `i8`; la
//! produktoj akumuliĝas en `i64` kaj poste saturiĝas al `i32`.

use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::saturi_i64;
use crate::limoj::MAKSIMUMA_D_FF;

/// Punkta produto de Q16.16-aktivigoj kaj kvantizitaj `i8`-pezoj.
///
/// La longeco estas limigita per `MAKSIMUMA_D_FF`; por tiu limo la
/// `i64`-akumulilo neniam troas (maksimume `2^50`).
///
/// # Eraroj
///
/// Redonas `Eraro::NeakordajDimensioj` ĉe malsamaj longoj kaj
/// `Eraro::TroaValoro`, se la longeco superas `MAKSIMUMA_D_FF`.
pub fn punkta_produto(aktivigoj: &[i32], pezoj: &[i8]) -> Rezulto<i64> {
    let n = aktivigoj.len();
    if n != pezoj.len() {
        return Err(Eraro::NeakordajDimensioj);
    }
    if n > usize::from(MAKSIMUMA_D_FF) {
        return Err(Eraro::TroaValoro);
    }
    let mut sumo: i64 = 0;
    for (&a, &w) in aktivigoj.iter().zip(pezoj.iter()) {
        sumo = sumo.saturating_add(i64::from(a) * i64::from(w));
    }
    Ok(sumo)
}

/// Matrica-vektora produto: `eligo = saturi(pezaj × vektoro)`.
///
/// `pezaj` estas vico-prema matrico `linioj × vektoro.len()` el `i8`;
/// `eligo` havas `linioj` elementojn. Ĉiu eligo estas saturigita al
/// `i32`.
///
/// # Eraroj
///
/// `Eraro::TroaValoro` se `linioj` aŭ la kolumna dimensio superas
/// `MAKSIMUMA_D_FF`; `Eraro::NeakordajDimensioj` se `eligo.len() !=
/// linioj` aŭ `pezaj.len() != linioj × kolumnoj`.
pub fn matrica_vektora(
    pezaj: &[i8],
    vektoro: &[i32],
    eligo: &mut [i32],
    linioj: usize,
) -> Rezulto<()> {
    let kolumnoj = vektoro.len();
    if linioj > usize::from(MAKSIMUMA_D_FF) || kolumnoj > usize::from(MAKSIMUMA_D_FF) {
        return Err(Eraro::TroaValoro);
    }
    if eligo.len() != linioj {
        return Err(Eraro::NeakordajDimensioj);
    }
    let bezono = linioj.checked_mul(kolumnoj).ok_or(Eraro::TroaValoro)?;
    if pezaj.len() != bezono {
        return Err(Eraro::NeakordajDimensioj);
    }
    if kolumnoj == 0 {
        for cilo in eligo.iter_mut() {
            *cilo = 0;
        }
        return Ok(());
    }
    for (peco, cilo) in pezaj.chunks_exact(kolumnoj).zip(eligo.iter_mut()) {
        let sumo = punkta_produto(vektoro, peco)?;
        *cilo = saturi_i64(sumo);
    }
    Ok(())
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn punkta_produto_oraj_valoroj() {
        assert_eq!(punkta_produto(&[1, 2, 3], &[4, 5, 6]), Ok(32));
        assert_eq!(punkta_produto(&[], &[]), Ok(0));
        assert_eq!(
            punkta_produto(&[1, 2], &[1]),
            Err(Eraro::NeakordajDimensioj)
        );
    }

    #[test]
    fn matrica_vektora_oraj_valoroj() {
        // 2 × 2 matrico [[1, 2], [3, 4]] kaj [5, 6]
        let pezaj = [1i8, 2, 3, 4];
        let vektoro = [5i32, 6];
        let mut eligo = [0i32; 2];
        assert_eq!(matrica_vektora(&pezaj, &vektoro, &mut eligo, 2), Ok(()));
        assert_eq!(eligo, [17, 39]);
        assert_eq!(
            matrica_vektora(&pezaj, &vektoro, &mut [0i32; 1], 2),
            Err(Eraro::NeakordajDimensioj)
        );
        assert_eq!(
            matrica_vektora(&pezaj[..3], &vektoro, &mut eligo, 2),
            Err(Eraro::NeakordajDimensioj)
        );
        let mut nulo = [7i32; 2];
        assert_eq!(matrica_vektora(&[], &[], &mut nulo, 2), Ok(()));
        assert_eq!(nulo, [0, 0]);
        assert_eq!(
            matrica_vektora(&[], &[], &mut [], usize::from(MAKSIMUMA_D_FF) + 1),
            Err(Eraro::TroaValoro)
        );
    }

    #[test]
    fn saturigo_de_eligaj_valoroj() {
        let pezaj = [i8::MAX; 1];
        let vektoro = [i32::MAX];
        let mut eligo = [0i32; 1];
        assert_eq!(matrica_vektora(&pezaj, &vektoro, &mut eligo, 1), Ok(()));
        assert_eq!(eligo, [i32::MAX]);
        let pezaj = [i8::MIN; 1];
        let vektoro = [i32::MAX];
        let mut eligo = [0i32; 1];
        assert_eq!(matrica_vektora(&pezaj, &vektoro, &mut eligo, 1), Ok(()));
        assert_eq!(eligo, [i32::MIN]);
    }
}
