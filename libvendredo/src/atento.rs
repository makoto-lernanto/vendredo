//! Kaŭza mem-atento, RoPE kaj pezita sumo de valoroj.
//!
//! Ĉiuj funkcioj estas skalaraj referencaj funkcioj super Q16.16-buferoj;
//! ili validigas dimensiojn kaj neniam panikas por enigoj en la
//! dokumentitaj limoj.

use crate::agoj::{exp_negativa, inversa_sqrt_q16, normaligi_pezon, rope_frekvenco, sin_kosinuso};
use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::{Q16_DUONO, adicii, multipliki, saturi_i64, subtrahi};
use crate::limoj::{MAKSIMUMA_D_MODELO, MAKSIMUMA_KUNTEKSTO};

/// Aplikas RoPE rotacion al ĉiu kapo de `vektoro` ĉe `pozicio`.
///
/// `vektoro` estas sinsekvo de kapoj, ĉiu kun `kapo_dimensio` elementoj
/// (la dimensio devas esti para). La rotacio uzas la turnan frekvencan
/// tabelon de `agoj`.
///
/// # Eraroj
///
/// `Eraro::NeakordajDimensioj` se la longoj ne kongruas aŭ la kapo ne
/// estas para; `Eraro::IndeksoElLimoj` se `pozicio` estas ekster la
/// statikaj limoj.
pub fn apliki_ropecion(vektoro: &mut [i32], kapo_dimensio: usize, pozicio: usize) -> Rezulto<()> {
    let n = vektoro.len();
    if n == 0 || n > usize::from(MAKSIMUMA_D_MODELO) {
        return Err(Eraro::TroaValoro);
    }
    if kapo_dimensio == 0
        || kapo_dimensio > n
        || !kapo_dimensio.is_multiple_of(2)
        || !n.is_multiple_of(kapo_dimensio)
    {
        return Err(Eraro::NeakordajDimensioj);
    }
    if pozicio >= usize::from(MAKSIMUMA_KUNTEKSTO) {
        return Err(Eraro::IndeksoElLimoj);
    }
    let kapoj = n / kapo_dimensio;
    for kapo in 0..kapoj {
        let bazo = kapo * kapo_dimensio;
        for paro in 0..kapo_dimensio / 2 {
            let frekvenco = rope_frekvenco(paro, kapo_dimensio)?;
            let fazo = ((pozicio as u64 * u64::from(frekvenco)) & 0xFFFF) as u16;
            let (sinuso, kosinuso) = sin_kosinuso(fazo);
            let i0 = bazo + 2 * paro;
            let i1 = i0 + 1;
            let x = *vektoro.get(i0).ok_or(Eraro::IndeksoElLimoj)?;
            let y = *vektoro.get(i1).ok_or(Eraro::IndeksoElLimoj)?;
            let nova_x = subtrahi(multipliki(x, kosinuso), multipliki(y, sinuso));
            let nova_y = adicii(multipliki(x, sinuso), multipliki(y, kosinuso));
            if let Some(loko) = vektoro.get_mut(i0) {
                *loko = nova_x;
            }
            if let Some(loko) = vektoro.get_mut(i1) {
                *loko = nova_y;
            }
        }
    }
    Ok(())
}

fn punkta_q16(a: &[i32], b: &[i32]) -> i32 {
    let n = a.len().min(b.len());
    let mut sumo: i64 = 0;
    for i in 0..n {
        let produto = i64::from(a[i]) * i64::from(b[i]);
        sumo = sumo.saturating_add(produto);
    }
    let rondigita = sumo.saturating_add(i64::from(Q16_DUONO)) >> 16;
    saturi_i64(rondigita)
}

/// Kalkulado de kaŭzaj atentaj pezoj por unu demando kaj unu kapo.
///
/// `klavoj` estas `n × kapo_dimensio` Q16.16-valoroj; `eligo` havas `n`
/// pezojn. Nur pozicioj `0..=pozicio` estas atentataj; ĉiuj estontaj
/// pozicioj ricevas pezon `0`. Ĉiu pezo estas en `[0, Q16_UNU]`.
///
/// # Eraroj
///
/// `Eraro::NeakordajDimensioj` se la longoj ne kongruas;
/// `Eraro::TroaValoro` por malplena aŭ tro longa sinsekvo;
/// `Eraro::IndeksoElLimoj` se `pozicio` ne estas en la sinsekvo.
pub fn atentaj_pezoj(
    demando: &[i32],
    klavoj: &[i32],
    pozicio: usize,
    kapo_dimensio: usize,
    eligo: &mut [i32],
) -> Rezulto<()> {
    if kapo_dimensio == 0 || kapo_dimensio > usize::from(MAKSIMUMA_D_MODELO) {
        return Err(Eraro::TroaValoro);
    }
    if demando.len() != kapo_dimensio {
        return Err(Eraro::NeakordajDimensioj);
    }
    if !klavoj.len().is_multiple_of(kapo_dimensio) {
        return Err(Eraro::NeakordajDimensioj);
    }
    let n = klavoj.len() / kapo_dimensio;
    if n == 0 || n > usize::from(MAKSIMUMA_KUNTEKSTO) {
        return Err(Eraro::TroaValoro);
    }
    if eligo.len() != n {
        return Err(Eraro::NeakordajDimensioj);
    }
    if pozicio >= n {
        return Err(Eraro::IndeksoElLimoj);
    }
    let kapo_q16 = i32::try_from(kapo_dimensio).map_err(|_| Eraro::TroaValoro)? << 16;
    let inverso = inversa_sqrt_q16(kapo_q16)?;
    for j in 0..=pozicio {
        let komenco = j.checked_mul(kapo_dimensio).ok_or(Eraro::TroaValoro)?;
        let fino = komenco
            .checked_add(kapo_dimensio)
            .ok_or(Eraro::TroaValoro)?;
        let klavo = klavoj.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)?;
        let punkto = punkta_q16(demando, klavo);
        let logito = multipliki(punkto, inverso);
        if let Some(loko) = eligo.get_mut(j) {
            *loko = logito;
        } else {
            return Err(Eraro::IndeksoElLimoj);
        }
    }
    let mut maks = *eligo.first().ok_or(Eraro::TroaValoro)?;
    for j in 0..=pozicio {
        let logito = *eligo.get(j).ok_or(Eraro::IndeksoElLimoj)?;
        if logito > maks {
            maks = logito;
        }
    }
    let mut sumo: i64 = 0;
    for j in 0..=pozicio {
        let logito = *eligo.get(j).ok_or(Eraro::IndeksoElLimoj)?;
        let pezo = exp_negativa(subtrahi(maks, logito));
        if let Some(loko) = eligo.get_mut(j) {
            *loko = pezo;
        }
        sumo += i64::from(pezo);
    }
    if sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    for j in 0..=pozicio {
        let pezo = *eligo.get(j).ok_or(Eraro::IndeksoElLimoj)?;
        let normigita = normaligi_pezon(pezo, sumo)?;
        if let Some(loko) = eligo.get_mut(j) {
            *loko = normigita;
        }
    }
    for j in pozicio + 1..n {
        if let Some(loko) = eligo.get_mut(j) {
            *loko = 0;
        }
    }
    Ok(())
}

/// Pezita sumo de atentaj valoroj por unu kapo.
///
/// `pezoj` havas `longo` pezojn; `valoroj` estas
/// `longo × kapo_dimensio` Q16.16-valoroj; `eligo` havas `kapo_dimensio`
/// elementojn. Ĉiu eligvaloroj estas la Q16.16-peza mezo de la valoroj.
///
/// # Eraroj
///
/// `Eraro::NeakordajDimensioj` aŭ `Eraro::TroaValoro` se la longoj ne
/// kongruas aŭ superas la statikajn limojn.
pub fn atentaj_valoroj(
    pezoj: &[i32],
    valoroj: &[i32],
    longo: usize,
    kapo_dimensio: usize,
    eligo: &mut [i32],
) -> Rezulto<()> {
    if longo == 0 || longo > usize::from(MAKSIMUMA_KUNTEKSTO) {
        return Err(Eraro::TroaValoro);
    }
    if kapo_dimensio == 0 || kapo_dimensio > usize::from(MAKSIMUMA_D_MODELO) {
        return Err(Eraro::TroaValoro);
    }
    if pezoj.len() != longo || eligo.len() != kapo_dimensio {
        return Err(Eraro::NeakordajDimensioj);
    }
    let bezono = longo.checked_mul(kapo_dimensio).ok_or(Eraro::TroaValoro)?;
    if valoroj.len() != bezono {
        return Err(Eraro::NeakordajDimensioj);
    }
    for i in 0..kapo_dimensio {
        let mut sumo: i64 = 0;
        for j in 0..longo {
            let pezo = pezoj.get(j).copied().ok_or(Eraro::IndeksoElLimoj)?;
            let pozicio = j
                .checked_mul(kapo_dimensio)
                .and_then(|v| v.checked_add(i))
                .ok_or(Eraro::TroaValoro)?;
            let valoro = valoroj.get(pozicio).copied().ok_or(Eraro::IndeksoElLimoj)?;
            sumo = sumo.saturating_add(i64::from(pezo) * i64::from(valoro));
        }
        let rondigita = sumo.saturating_add(i64::from(Q16_DUONO)) >> 16;
        let valoro = saturi_i64(rondigita);
        if let Some(loko) = eligo.get_mut(i) {
            *loko = valoro;
        }
    }
    Ok(())
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::fiksa::Q16_UNU;

    #[test]
    fn ropecia_rotacio_oraj() {
        let mut v = [Q16_UNU, 0];
        apliki_ropecion(&mut v, 2, 0).unwrap();
        assert_eq!(v, [Q16_UNU, 0]);
        let mut v = [Q16_UNU, 0];
        apliki_ropecion(&mut v, 2, 4).unwrap();
        let fazo = ((4u64 * u64::from(rope_frekvenco(0, 2).unwrap())) & 0xFFFF) as u16;
        let (s, c) = sin_kosinuso(fazo);
        assert_eq!(v, [c, s]);
        assert_eq!(
            apliki_ropecion(&mut [0; 2], 3, 0),
            Err(Eraro::NeakordajDimensioj)
        );
        assert_eq!(
            apliki_ropecion(&mut [0; 2], 2, usize::from(MAKSIMUMA_KUNTEKSTO)),
            Err(Eraro::IndeksoElLimoj)
        );
    }

    #[test]
    fn atentaj_pezoj_kaj_kauzo() {
        let demando = [Q16_UNU, 0];
        let klavoj = [Q16_UNU, 0, 0, 0, Q16_UNU, 0];
        let mut pezoj = [0i32; 3];
        atentaj_pezoj(&demando, &klavoj, 1, 2, &mut pezoj).unwrap();
        assert_eq!(pezoj[2], 0);
        let sumo: i64 = pezoj.iter().map(|&p| i64::from(p)).sum();
        assert!(sumo <= i64::from(Q16_UNU));
        assert!(sumo >= i64::from(Q16_UNU) - 3);
        assert!(pezoj[0] > pezoj[1]);
    }

    #[test]
    fn atentaj_valoroj_oraj() {
        let pezoj = [Q16_UNU / 2, Q16_UNU / 2];
        let valoroj = [Q16_UNU, 2 * Q16_UNU, 3 * Q16_UNU, 4 * Q16_UNU];
        let mut eligo = [0i32; 2];
        atentaj_valoroj(&pezoj, &valoroj, 2, 2, &mut eligo).unwrap();
        assert_eq!(eligo, [2 * Q16_UNU, 3 * Q16_UNU]);
    }
}
