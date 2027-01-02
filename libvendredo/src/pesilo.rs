//! Ŝargilo de int8-kvantigitaj pezoj sen `alloc`.

use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::Q16_DUONO;

/// Kvantigas Q16.16-valoron al int8.
pub fn kvantigi_i8(valoro: i32, absoluta_maksimo: i32) -> Rezulto<i8> {
    if absoluta_maksimo <= 0 {
        return Err(Eraro::NegativaValoro);
    }
    let maksimumo = i64::from(absoluta_maksimo);
    let n = i64::from(valoro).saturating_mul(127);
    let kvociento = n / maksimumo;
    let resto = n % maksimumo;
    let rondigita = if resto.abs() * 2 >= maksimumo {
        if kvociento >= 0 {
            kvociento + 1
        } else {
            kvociento - 1
        }
    } else {
        kvociento
    };
    if rondigita < i64::from(i8::MIN) {
        Ok(i8::MIN)
    } else if rondigita > i64::from(i8::MAX) {
        Ok(i8::MAX)
    } else {
        i8::try_from(rondigita).map_err(|_| Eraro::TroaValoro)
    }
}

/// Malkvantigas int8-pezon kun Q16.16-skalo.
pub fn malkvantigi_i8(valoro: i8, skalo: i32) -> i32 {
    let produto = i64::from(valoro) * i64::from(skalo);
    let rondigita = (produto + i64::from(Q16_DUONO)) >> 16;
    if rondigita > i64::from(i32::MAX) {
        i32::MAX
    } else if rondigita < i64::from(i32::MIN) {
        i32::MIN
    } else {
        rondigita as i32
    }
}

/// Kontrolas, ke int8-sekcio situas tute ene de dosiero.
pub fn sekcio_validigita(bufro_longo: usize, pozicio: usize, longo: usize) -> Rezulto<()> {
    let fino = pozicio.checked_add(longo).ok_or(Eraro::TroaValoro)?;
    if fino > bufro_longo {
        Err(Eraro::IndeksoElLimoj)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn kvantigo_kaj_malkvantigo() {
        assert_eq!(kvantigi_i8(65536, 65536), Ok(127));
        assert_eq!(kvantigi_i8(-65536, 65536), Ok(-127));
        assert_eq!(kvantigi_i8(32768, 65536), Ok(64));
        assert_eq!(malkvantigi_i8(127, 65536), 127);
        assert_eq!(malkvantigi_i8(-127, 65536), -127);
        assert_eq!(kvantigi_i8(1, 0), Err(Eraro::NegativaValoro));
    }

    #[test]
    fn sekcio_en_limoj() {
        assert_eq!(sekcio_validigita(100, 20, 80), Ok(()));
        assert_eq!(sekcio_validigita(100, 20, 81), Err(Eraro::IndeksoElLimoj));
    }
}
