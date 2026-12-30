//! Statikaj limoj de Vendredo (`docs/PLANO.md` §6.1) kaj ilia validigo.

use crate::eraro::{Eraro, Rezulto};

/// Plej granda tuta pensbuĝeto por unu demando, en pensunuoj.
pub const MAKSIMUMA_PENSO: u16 = 256;

/// Plej multaj pensunuoj, kiujn Kodo povas ricevi.
pub const KAPO_KODO: u16 = 192;

/// Plej multaj pensunuoj, kiujn Vido povas ricevi.
pub const KAPO_VIDO: u16 = 192;

/// Plej granda kunteksto (eno + eligo), en ĵetonoj.
pub const MAKSIMUMA_KUNTEKSTO: u16 = 4096;

/// Plej granda vortaro, en ĵetonoj.
pub const MAKSIMUMA_VORTARO: u16 = 16_384;

/// Plej multaj transformilaj tavoloj.
pub const MAKSIMUMA_TAVOLOJ: u8 = 32;

/// Plej granda dimensio de la kaŝita stato.
pub const MAKSIMUMA_D_MODELO: u16 = 1024;

/// Plej multaj atentaj kapoj.
pub const MAKSIMUMA_KAPOJ: u8 = 32;

/// Plej granda interna dimensio de SwiGLU.
pub const MAKSIMUMA_D_FF: u16 = 4096;

/// Plej multaj bajtoj de unu komando aŭ demando.
pub const MAKSIMUMA_ORDONO: u16 = 8192;

/// Validigas la totale elektitan pensbuĝeton.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro`, se `valoro` superas `MAKSIMUMA_PENSO`.
pub fn validigi_penson(valoro: u32) -> Rezulto<u16> {
    if valoro > u32::from(MAKSIMUMA_PENSO) {
        Err(Eraro::TroaValoro)
    } else {
        u16::try_from(valoro).map_err(|_| Eraro::TroaValoro)
    }
}

/// Validigas la longon de kunteksto (eno + eligo).
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro`, se `valoro` estas nulo aŭ superas
/// `MAKSIMUMA_KUNTEKSTO`.
pub fn validigi_kuntekston(valoro: usize) -> Rezulto<usize> {
    if valoro == 0 || valoro > usize::from(MAKSIMUMA_KUNTEKSTO) {
        Err(Eraro::TroaValoro)
    } else {
        Ok(valoro)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn akceptas_la_limojn() {
        assert_eq!(validigi_penson(0), Ok(0));
        assert_eq!(validigi_penson(24), Ok(24));
        assert_eq!(
            validigi_penson(u32::from(MAKSIMUMA_PENSO)),
            Ok(MAKSIMUMA_PENSO)
        );
    }

    #[test]
    fn rifuzas_troan_valoron() {
        assert_eq!(
            validigi_penson(u32::from(MAKSIMUMA_PENSO) + 1),
            Err(Eraro::TroaValoro)
        );
        assert_eq!(validigi_penson(u32::MAX), Err(Eraro::TroaValoro));
    }

    #[test]
    fn kunteksto_validigita() {
        assert_eq!(validigi_kuntekston(0), Err(Eraro::TroaValoro));
        assert_eq!(validigi_kuntekston(1), Ok(1));
        let maks = usize::from(MAKSIMUMA_KUNTEKSTO);
        assert_eq!(validigi_kuntekston(maks), Ok(maks));
        assert_eq!(validigi_kuntekston(maks + 1), Err(Eraro::TroaValoro));
    }
}
