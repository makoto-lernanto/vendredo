//! Fiksa komo Q16.16, saturigo kaj rondoigo.
//!
//! `docs/PLANO.md` §6: ĉiuj valoroj estas Q16.16 en `i32`; produktoj
//! akumuliĝas en `i64`, rondoigataj per duon-al-supren
//! `(x + 2^(16-1)) >> 16` kaj saturigataj al `i32`.

use crate::eraro::{Eraro, Rezulto};

/// Nombro da frakciaj bitoj de Q16.16.
pub const Q16_BITOJ: u32 = 16;

/// Nombro da frakciaj bitoj kiel `i64` por ŝovoj.
pub const Q16_BITOJ_I64: i64 = 16;

/// La valoro `1.0` en Q16.16.
pub const Q16_UNU: i32 = 1 << Q16_BITOJ;

/// La valoro `0.5` en Q16.16, uzata por rondoigo duon-al-supren.
pub const Q16_DUONO: i32 = 1 << (Q16_BITOJ - 1);

/// Saturigas `valoro` al la fermita intervalo `[min, max]`.
///
/// Se `min > max`, redonas `min` sen paniko.
pub fn saturi_al_intervalon(valoro: i64, min: i32, max: i32) -> i32 {
    if min > max {
        return min;
    }
    if valoro < i64::from(min) {
        min
    } else if valoro > i64::from(max) {
        max
    } else {
        valoro as i32
    }
}

/// Saturigas `valoro` al la intervalo de `i32`.
pub fn saturi_i64(valoro: i64) -> i32 {
    saturi_al_intervalon(valoro, i32::MIN, i32::MAX)
}

/// Adicio en Q16.16 kun saturigo; neniam panikas.
pub fn adicii(a: i32, b: i32) -> i32 {
    a.saturating_add(b)
}

/// Subtraho en Q16.16 kun saturigo; neniam panikas.
pub fn subtrahi(a: i32, b: i32) -> i32 {
    a.saturating_sub(b)
}

/// Multipliko en Q16.16 kun rondoigo duon-al-supren kaj saturigo.
///
/// La produkto de du `i32` ĉiam envenas en `i64`; la rondoigo aldonas
/// `2^15` kaj ŝovas dekstren je 16 bitoj.
pub fn multipliki(a: i32, b: i32) -> i32 {
    let produto = i64::from(a) * i64::from(b);
    let rondigita = (produto + i64::from(Q16_DUONO)) >> Q16_BITOJ_I64;
    saturi_i64(rondigita)
}

/// Divido en Q16.16 kun saturigo.
///
/// # Eraroj
///
/// Redonas `Eraro::DividoPerNulo`, se `b == 0`.
pub fn dividi(a: i32, b: i32) -> Rezulto<i32> {
    if b == 0 {
        return Err(Eraro::DividoPerNulo);
    }
    let numeratoro = i64::from(a) << Q16_BITOJ_I64;
    let kvociento = numeratoro / i64::from(b);
    Ok(saturi_i64(kvociento))
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn adicio_kaj_subtraho_saturiĝas() {
        assert_eq!(adicii(1, 2), 3);
        assert_eq!(adicii(i32::MAX, 1), i32::MAX);
        assert_eq!(subtrahi(i32::MIN, 1), i32::MIN);
    }

    #[test]
    fn multipliko_rondoigas_duon_al_supren() {
        assert_eq!(multipliki(Q16_UNU, Q16_UNU), Q16_UNU);
        assert_eq!(multipliki(Q16_UNU, Q16_DUONO), Q16_DUONO);
        // 0.5 × 0.5 = 0.25
        assert_eq!(multipliki(Q16_DUONO, Q16_DUONO), Q16_UNU / 4);
        // 1 × x = x por negativaj kaj pozitivaj valoroj
        assert_eq!(multipliki(Q16_UNU, -12345), -12345);
        assert_eq!(multipliki(i32::MAX, i32::MAX), i32::MAX);
        assert_eq!(multipliki(i32::MIN, i32::MAX), i32::MIN);
    }

    #[test]
    fn divido_rifuzas_nulon_kaj_saturiĝas() {
        assert_eq!(dividi(1, 0), Err(Eraro::DividoPerNulo));
        assert_eq!(dividi(Q16_UNU, Q16_UNU), Ok(Q16_UNU));
        assert_eq!(dividi(Q16_UNU, Q16_DUONO), Ok(Q16_UNU * 2));
        assert_eq!(dividi(i32::MAX, 1), Ok(i32::MAX));
        assert_eq!(dividi(i32::MIN, 1), Ok(i32::MIN));
    }

    #[test]
    fn saturigo_respektas_la_intervalon() {
        assert_eq!(saturi_i64(i64::MAX), i32::MAX);
        assert_eq!(saturi_i64(i64::MIN), i32::MIN);
        assert_eq!(saturi_al_intervalon(5, 0, 10), 5);
        assert_eq!(saturi_al_intervalon(-1, 0, 10), 0);
        assert_eq!(saturi_al_intervalon(11, 0, 10), 10);
        assert_eq!(saturi_al_intervalon(11, 10, 0), 10);
    }
}
