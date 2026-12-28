//! Entjera tensoro super buferoj.
//!
//! La formo estas vico de dimensioj; la datumoj estas en vico-prema
//! (C-stila) ordo. Ĉiu indekso estas kontrolata antaŭ uzo.

use crate::eraro::{Eraro, Rezulto};

/// Vidaĵo de tensoro: bufero de Q16.16-valoroj kaj ĝia formo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tensoro<'a> {
    datumoj: &'a [i32],
    formo: &'a [usize],
}

impl<'a> Tensoro<'a> {
    /// Kreas tensoron kaj kontrolas, ke la produto de la dimensioj
    /// egala al la longeco de la datumoj.
    ///
    /// # Eraroj
    ///
    /// Redonas `Eraro::TroaValoro`, se la produto de dimensioj troas
    /// `usize`, kaj `Eraro::NeakordajDimensioj`, se ĝi ne egala al
    /// `datumoj.len()`.
    pub fn nova(datumoj: &'a [i32], formo: &'a [usize]) -> Rezulto<Self> {
        let mut produto: usize = 1;
        for &dimensio in formo {
            produto = produto.checked_mul(dimensio).ok_or(Eraro::TroaValoro)?;
        }
        if produto != datumoj.len() {
            return Err(Eraro::NeakordajDimensioj);
        }
        Ok(Self { datumoj, formo })
    }

    /// Redonas la datumojn.
    pub const fn datumoj(&self) -> &'a [i32] {
        self.datumoj
    }

    /// Redonas la formon.
    pub const fn formo(&self) -> &'a [usize] {
        self.formo
    }

    /// Redonas la nombron de elementoj.
    pub const fn longo(&self) -> usize {
        self.datumoj.len()
    }

    /// Komputas la vican indekson por la donitaj koordinatoj.
    ///
    /// # Eraroj
    ///
    /// Redonas `Eraro::NeakordajDimensioj`, se la nombro da indeksoj
    /// ne egala al la rango; `Eraro::IndeksoElLimoj`, se iu koordinato
    /// estas ekster la dimensio; kaj `Eraro::TroaValoro` ĉe aritmetika
    /// troo.
    pub fn indekso(&self, indeksoj: &[usize]) -> Rezulto<usize> {
        if indeksoj.len() != self.formo.len() {
            return Err(Eraro::NeakordajDimensioj);
        }
        let mut indekso: usize = 0;
        for (&dimensio, &pozicio) in self.formo.iter().zip(indeksoj.iter()) {
            if pozicio >= dimensio {
                return Err(Eraro::IndeksoElLimoj);
            }
            indekso = indekso
                .checked_mul(dimensio)
                .and_then(|valoro| valoro.checked_add(pozicio))
                .ok_or(Eraro::TroaValoro)?;
        }
        Ok(indekso)
    }

    /// Legas la valoron ĉe la donitaj koordinatoj.
    ///
    /// # Eraroj
    ///
    /// La samaj kiel ĉe [`Tensoro::indekso`], plus `Eraro::IndeksoElLimoj`
    /// se la komputita indekso ne estus ene de la datumoj.
    pub fn legi(&self, indeksoj: &[usize]) -> Rezulto<i32> {
        let indekso = self.indekso(indeksoj)?;
        self.datumoj
            .get(indekso)
            .copied()
            .ok_or(Eraro::IndeksoElLimoj)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn tensoro_oraj_valoroj() {
        let datumoj = [1, 2, 3, 4, 5, 6];
        let formo = [2, 3];
        let tensoro = Tensoro::nova(&datumoj, &formo).unwrap();
        assert_eq!(tensoro.longo(), 6);
        assert_eq!(tensoro.indekso(&[0, 0]), Ok(0));
        assert_eq!(tensoro.indekso(&[1, 2]), Ok(5));
        assert_eq!(tensoro.legi(&[1, 0]), Ok(4));
        assert_eq!(tensoro.indekso(&[2, 0]), Err(Eraro::IndeksoElLimoj));
        assert_eq!(tensoro.indekso(&[0]), Err(Eraro::NeakordajDimensioj));
        assert_eq!(
            Tensoro::nova(&datumoj, &[4, 2]),
            Err(Eraro::NeakordajDimensioj)
        );
        assert_eq!(
            Tensoro::nova(&datumoj, &[usize::MAX, 2]),
            Err(Eraro::TroaValoro)
        );
    }

    #[test]
    fn skalaro_kaj_malplena_tensoro() {
        let datumoj = [42];
        let formo: [usize; 0] = [];
        let tensoro = Tensoro::nova(&datumoj, &formo).unwrap();
        assert_eq!(tensoro.legi(&[]), Ok(42));
        let malplena = Tensoro::nova(&[], &[0, 7]).unwrap();
        assert_eq!(malplena.longo(), 0);
        assert_eq!(malplena.indekso(&[0, 0]), Err(Eraro::IndeksoElLimoj));
    }
}
