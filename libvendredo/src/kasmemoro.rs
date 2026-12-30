//! KV-kaŝmemoro de la kaŭza atento.
//!
//! La kunmeto estas `[tavolo][kapo][pozicio][kapo_dimensio]`; por unu kapo
//! la pozicioj estas sinsekvaj, do la atento povas legi ilin kiel unu
//! glitan pecon. Ĉiu aliro validigas la indeksojn kaj la akceptitan
//! kuntekston (`MAKSIMUMA_KUNTEKSTO`).

use crate::eraro::{Eraro, Rezulto};
use crate::limoj::{MAKSIMUMA_D_MODELO, MAKSIMUMA_KAPOJ, MAKSIMUMA_TAVOLOJ, validigi_kuntekston};

/// Mutebla KV-kaŝmemoro super du buferoj de Q16.16-valoroj.
#[derive(Debug)]
pub struct Kasmemoro<'a> {
    klavoj: &'a mut [i32],
    valoroj: &'a mut [i32],
    tavoloj: usize,
    kapoj: usize,
    kapo_dimensio: usize,
    kunteksto: usize,
    longo: usize,
}

impl<'a> Kasmemoro<'a> {
    /// Kreas kaŝmemoron kaj validigas la agordon kaj la buferojn.
    ///
    /// # Eraroj
    ///
    /// Redonas `Eraro::TroaValoro` aŭ `Eraro::NeakordajDimensioj`, se la
    /// agordo ne estas en la statikaj limoj aŭ la buferoj ne havas la
    /// postulatan longon.
    pub fn nova(
        klavoj: &'a mut [i32],
        valoroj: &'a mut [i32],
        tavoloj: usize,
        kapoj: usize,
        kapo_dimensio: usize,
        kunteksto: usize,
    ) -> Rezulto<Self> {
        if tavoloj == 0 || tavoloj > usize::from(MAKSIMUMA_TAVOLOJ) {
            return Err(Eraro::TroaValoro);
        }
        if kapoj == 0 || kapoj > usize::from(MAKSIMUMA_KAPOJ) {
            return Err(Eraro::TroaValoro);
        }
        if kapo_dimensio == 0 || kapo_dimensio > usize::from(MAKSIMUMA_D_MODELO) {
            return Err(Eraro::TroaValoro);
        }
        let d_modelo = kapoj.checked_mul(kapo_dimensio).ok_or(Eraro::TroaValoro)?;
        if d_modelo > usize::from(MAKSIMUMA_D_MODELO) {
            return Err(Eraro::TroaValoro);
        }
        let kunteksto = validigi_kuntekston(kunteksto)?;
        let bezono = tavoloj
            .checked_mul(kapoj)
            .and_then(|v| v.checked_mul(kunteksto))
            .and_then(|v| v.checked_mul(kapo_dimensio))
            .ok_or(Eraro::TroaValoro)?;
        if klavoj.len() != bezono || valoroj.len() != bezono {
            return Err(Eraro::NeakordajDimensioj);
        }
        Ok(Self {
            klavoj,
            valoroj,
            tavoloj,
            kapoj,
            kapo_dimensio,
            kunteksto,
            longo: 0,
        })
    }

    /// Nombro da tavoloj.
    pub const fn tavoloj(&self) -> usize {
        self.tavoloj
    }

    /// Nombro da kapoj por tavolo.
    pub const fn kapoj(&self) -> usize {
        self.kapoj
    }

    /// Dimensio de unu kapo.
    pub const fn kapo_dimensio(&self) -> usize {
        self.kapo_dimensio
    }

    /// Akceptita kunteksto.
    pub const fn kunteksto(&self) -> usize {
        self.kunteksto
    }

    /// Plej granda skribita pozicio plus unu (0 se nenio skribiĝis).
    pub const fn longo(&self) -> usize {
        self.longo
    }

    fn bazo(&self, tavolo: usize, kapo: usize, pozicio: usize) -> Rezulto<usize> {
        if tavolo >= self.tavoloj || kapo >= self.kapoj || pozicio >= self.kunteksto {
            return Err(Eraro::IndeksoElLimoj);
        }
        let indekso = tavolo
            .checked_mul(self.kapoj)
            .and_then(|v| v.checked_add(kapo))
            .and_then(|v| v.checked_mul(self.kunteksto))
            .and_then(|v| v.checked_add(pozicio))
            .and_then(|v| v.checked_mul(self.kapo_dimensio))
            .ok_or(Eraro::TroaValoro)?;
        Ok(indekso)
    }

    /// Skribas `klavo` kaj `valoro` ĉe la donita loko.
    ///
    /// # Eraroj
    ///
    /// `Eraro::IndeksoElLimoj` por nevalida loko; `Eraro::NeakordajDimensioj`
    /// se la longoj ne egalas `kapo_dimensio`.
    pub fn skribi(
        &mut self,
        tavolo: usize,
        kapo: usize,
        pozicio: usize,
        klavo: &[i32],
        valoro: &[i32],
    ) -> Rezulto<()> {
        let d = self.kapo_dimensio;
        if klavo.len() != d || valoro.len() != d {
            return Err(Eraro::NeakordajDimensioj);
        }
        let bazo = self.bazo(tavolo, kapo, pozicio)?;
        let fino = bazo.checked_add(d).ok_or(Eraro::TroaValoro)?;
        self.klavoj
            .get_mut(bazo..fino)
            .ok_or(Eraro::IndeksoElLimoj)?
            .copy_from_slice(klavo);
        self.valoroj
            .get_mut(bazo..fino)
            .ok_or(Eraro::IndeksoElLimoj)?
            .copy_from_slice(valoro);
        if pozicio + 1 > self.longo {
            self.longo = pozicio + 1;
        }
        Ok(())
    }

    /// Redonas la klavojn de unu kapo por ĉiuj pozicioj (longo
    /// `kunteksto × kapo_dimensio`).
    pub fn klavo(&self, tavolo: usize, kapo: usize) -> Rezulto<&[i32]> {
        let ba = self.bazo(tavolo, kapo, 0)?;
        let longo = self
            .kunteksto
            .checked_mul(self.kapo_dimensio)
            .ok_or(Eraro::TroaValoro)?;
        let fino = ba.checked_add(longo).ok_or(Eraro::TroaValoro)?;
        self.klavoj.get(ba..fino).ok_or(Eraro::IndeksoElLimoj)
    }

    /// Redonas la valorojn de unu kapo por ĉiuj pozicioj.
    pub fn valoro(&self, tavolo: usize, kapo: usize) -> Rezulto<&[i32]> {
        let ba = self.bazo(tavolo, kapo, 0)?;
        let longo = self
            .kunteksto
            .checked_mul(self.kapo_dimensio)
            .ok_or(Eraro::TroaValoro)?;
        let fino = ba.checked_add(longo).ok_or(Eraro::TroaValoro)?;
        self.valoroj.get(ba..fino).ok_or(Eraro::IndeksoElLimoj)
    }

    /// Redonas la klavon de unu kapo ĉe unu pozicio.
    pub fn klavo_pozicia(&self, tavolo: usize, kapo: usize, pozicio: usize) -> Rezulto<&[i32]> {
        let ba = self.bazo(tavolo, kapo, pozicio)?;
        let fino = ba
            .checked_add(self.kapo_dimensio)
            .ok_or(Eraro::TroaValoro)?;
        self.klavoj.get(ba..fino).ok_or(Eraro::IndeksoElLimoj)
    }

    /// Redonas la valoron de unu kapo ĉe unu pozicio.
    pub fn valoro_pozicia(&self, tavolo: usize, kapo: usize, pozicio: usize) -> Rezulto<&[i32]> {
        let ba = self.bazo(tavolo, kapo, pozicio)?;
        let fino = ba
            .checked_add(self.kapo_dimensio)
            .ok_or(Eraro::TroaValoro)?;
        self.valoroj.get(ba..fino).ok_or(Eraro::IndeksoElLimoj)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::limoj::MAKSIMUMA_KUNTEKSTO;

    #[test]
    fn skribo_kaj_legado() {
        let mut klava_bufro = [0i32; 16];
        let mut valora_bufro = [0i32; 16];
        let mut kasmemoro =
            Kasmemoro::nova(&mut klava_bufro, &mut valora_bufro, 2, 2, 2, 2).unwrap();
        assert_eq!(kasmemoro.kunteksto(), 2);
        assert_eq!(kasmemoro.longo(), 0);
        kasmemoro.skribi(0, 1, 1, &[11, 12], &[21, 22]).unwrap();
        assert_eq!(kasmemoro.longo(), 2);
        assert_eq!(kasmemoro.klavo_pozicia(0, 1, 1), Ok(&[11, 12][..]));
        assert_eq!(kasmemoro.valoro_pozicia(0, 1, 1), Ok(&[21, 22][..]));
        assert_eq!(kasmemoro.klavo_pozicia(0, 0, 1), Ok(&[0, 0][..]));
        assert_eq!(kasmemoro.klavo(0, 1), Ok(&[0, 0, 11, 12][..]));
        assert_eq!(
            kasmemoro.skribi(0, 0, 2, &[1, 2], &[1, 2]),
            Err(Eraro::IndeksoElLimoj)
        );
        assert_eq!(
            kasmemoro.skribi(0, 0, 0, &[1], &[1, 2]),
            Err(Eraro::NeakordajDimensioj)
        );
    }

    #[test]
    fn limoj_kaj_bufroj() {
        let mut klava_bufro = [0i32; 4];
        let mut valora_bufro = [0i32; 4];
        assert_eq!(
            Kasmemoro::nova(&mut klava_bufro, &mut valora_bufro, 1, 1, 2, 3).err(),
            Some(Eraro::NeakordajDimensioj)
        );
        assert_eq!(
            Kasmemoro::nova(
                &mut klava_bufro,
                &mut valora_bufro,
                1,
                1,
                2,
                usize::from(MAKSIMUMA_KUNTEKSTO) + 1
            )
            .err(),
            Some(Eraro::TroaValoro)
        );
    }
}
