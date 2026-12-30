//! Vortaro kaj specialaj signoj de Vendredo.
//!
//! La unuaj 256 ĵetonoj estas la bajtoj `0..=255`; la sekvaj ses estas la
//! fiksaj specialaj signoj. BPE-kunfandaj ĵetonoj ricevas identigilojn ekde
//! `JETONOJ_KOMUNAJ = 262`.

use crate::eraro::{Eraro, Rezulto};
use crate::limoj::{MAKSIMUMA_ORDONO, MAKSIMUMA_VORTARO};
use crate::tokenizilo::Kunfando;

/// Nombro da bazaj bajtaj ĵetonoj.
pub const BAJTA_VORTARO: u16 = 256;

/// Identigilo de la speciala signo `<kodo>`.
pub const ID_KODO: u16 = 256;
/// Identigilo de la speciala signo `<vido>`.
pub const ID_VIDO: u16 = 257;
/// Identigilo de la speciala signo `<penso>`.
pub const ID_PENSO: u16 = 258;
/// Identigilo de la speciala signo `<fino>`.
pub const ID_FINO: u16 = 259;
/// Identigilo de la speciala signo `<uzanto>`.
pub const ID_UZANTO: u16 = 260;
/// Identigilo de la speciala signo `<asistanto>`.
pub const ID_ASISTANTO: u16 = 261;

/// La unuaj ĵetonoj, kiuj ne estas BPE-kunfandaj rezultoj.
pub const JETONOJ_KOMUNAJ: u16 = 262;

/// La fiksaj specialaj signoj de Vendredo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speciala {
    /// `<kodo>`
    Kodo,
    /// `<vido>`
    Vido,
    /// `<penso>`
    Penso,
    /// `<fino>`
    Fino,
    /// `<uzanto>`
    Uzanto,
    /// `<asistanto>`
    Asistanto,
}

impl Speciala {
    /// Redonas la identigilon de la speciala signo.
    pub const fn id(self) -> u16 {
        match self {
            Self::Kodo => ID_KODO,
            Self::Vido => ID_VIDO,
            Self::Penso => ID_PENSO,
            Self::Fino => ID_FINO,
            Self::Uzanto => ID_UZANTO,
            Self::Asistanto => ID_ASISTANTO,
        }
    }

    /// Redonas la bajtojn de la speciala signo.
    pub const fn teksto(self) -> &'static [u8] {
        match self {
            Self::Kodo => b"<kodo>",
            Self::Vido => b"<vido>",
            Self::Penso => b"<penso>",
            Self::Fino => b"<fino>",
            Self::Uzanto => b"<uzanto>",
            Self::Asistanto => b"<asistanto>",
        }
    }

    /// Redonas la specialan signon laŭ identigilo.
    pub const fn el_id(id: u16) -> Option<Self> {
        match id {
            ID_KODO => Some(Self::Kodo),
            ID_VIDO => Some(Self::Vido),
            ID_PENSO => Some(Self::Penso),
            ID_FINO => Some(Self::Fino),
            ID_UZANTO => Some(Self::Uzanto),
            ID_ASISTANTO => Some(Self::Asistanto),
            _ => None,
        }
    }
}

/// Redonas la tekstobajtojn de speciala ĵetono, se ĝi estas speciala.
pub fn speciala_teksto(id: u16) -> Option<&'static [u8]> {
    Speciala::el_id(id).map(Speciala::teksto)
}

/// Vortaro de ĵetonoj: kunfandtabelo kaj signifoj de kunfandaj ĵetonoj.
///
/// La `signifoj` estas indeksitaj per `id - JETONOJ_KOMUNAJ`; ili estas la
/// malvolvitaj bajtoj de BPE-kunfandaj ĵetonoj.
#[derive(Debug, Clone, Copy)]
pub struct Vortaro<'a> {
    kunfandoj: &'a [Kunfando],
    signifoj: &'a [&'a [u8]],
}

impl<'a> Vortaro<'a> {
    /// Kreas vortaron kaj kontrolas la statikajn limojn.
    ///
    /// # Eraroj
    ///
    /// Redonas `Eraro::TroaValoro`, se la kunfandtabelo aŭ la tabelo de
    /// signifoj superas la limojn de `MAKSIMUMA_VORTARO` aŭ se iu signifo
    /// superas `MAKSIMUMA_ORDONO`.
    pub fn nova(kunfandoj: &'a [Kunfando], signifoj: &'a [&'a [u8]]) -> Rezulto<Self> {
        if kunfandoj.len() > usize::from(MAKSIMUMA_VORTARO) {
            return Err(Eraro::TroaValoro);
        }
        if signifoj.len() > usize::from(MAKSIMUMA_VORTARO - JETONOJ_KOMUNAJ) {
            return Err(Eraro::TroaValoro);
        }
        for signifo in signifoj {
            if signifo.len() > usize::from(MAKSIMUMA_ORDONO) {
                return Err(Eraro::TroaValoro);
            }
        }
        Ok(Self {
            kunfandoj,
            signifoj,
        })
    }

    /// Redonas la kunfandtabelon.
    pub const fn kunfandoj(&self) -> &'a [Kunfando] {
        self.kunfandoj
    }

    /// Redonas la tabelon de signifoj de kunfandaj ĵetonoj.
    pub const fn signifoj(&self) -> &'a [&'a [u8]] {
        self.signifoj
    }

    /// Redonas la signifon de unu ĵetono, se ĝi estas kodigebla.
    pub fn signifo(&self, id: u16) -> Option<&'a [u8]> {
        if id < BAJTA_VORTARO {
            return None;
        }
        if let Some(teksto) = speciala_teksto(id) {
            return Some(teksto);
        }
        let indekso = usize::from(id - JETONOJ_KOMUNAJ);
        self.signifoj.get(indekso).copied()
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn specialaj_signoj_oraj() {
        assert_eq!(Speciala::Kodo.id(), ID_KODO);
        assert_eq!(Speciala::Fino.teksto(), b"<fino>");
        assert_eq!(Speciala::el_id(ID_VIDO), Some(Speciala::Vido));
        assert_eq!(Speciala::el_id(999), None);
        assert_eq!(speciala_teksto(ID_ASISTANTO), Some(&b"<asistanto>"[..]));
    }

    #[test]
    fn vortaro_baza_kaj_limoj() {
        let vortaro = Vortaro::nova(&[], &[]).unwrap();
        assert!(vortaro.signifoj().is_empty());
        assert!(vortaro.signifo(ID_KODO).is_some());
        assert!(vortaro.signifo(300).is_none());
        let signifo: &[u8] = b"abc";
        assert!(
            Vortaro::nova(&[], &[signifo])
                .unwrap()
                .signifo(262)
                .is_some()
        );
    }
}
