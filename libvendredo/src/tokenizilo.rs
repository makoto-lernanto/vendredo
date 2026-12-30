//! Bajtnivela tokenizilo kun nedeviga BPE-kunfandado.
//!
//! Ĉiu bajto `0..=255` estas ĵetono; la ses specialaj signoj havas
//! identigilojn `256..=261`. BPE-kunfandoj povas kunfandi apudajn ĵetonojn
//! laŭ la donita tabelo; la buklo ĉiam finiĝas en barita nombro da paŝoj.

use crate::eraro::{Eraro, Rezulto};
use crate::limoj::MAKSIMUMA_VORTARO;
use crate::vortaro::{BAJTA_VORTARO, JETONOJ_KOMUNAJ, Vortaro, speciala_teksto};

/// Unu BPE-kunfanda regulo: `maldekstra + dekstra -> rezulto`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kunfando {
    /// Maldekstra ĵetono.
    pub maldekstra: u16,
    /// Dekstra ĵetono.
    pub dekstra: u16,
    /// Rezulta ĵetono.
    pub rezulto: u16,
}

/// Validigas BPE-kunfandtabelon kontraŭ la statikaj limoj.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro`, se la tabelo superas `MAKSIMUMA_VORTARO`
/// aŭ se iu identigilo estas ekster la permesita vortaro.
pub fn validigi_kunfandojn(kunfandoj: &[Kunfando]) -> Rezulto<()> {
    let maks = u32::from(MAKSIMUMA_VORTARO);
    if kunfandoj.len() > usize::from(MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    for regulo in kunfandoj {
        if u32::from(regulo.maldekstra) >= maks
            || u32::from(regulo.dekstra) >= maks
            || u32::from(regulo.rezulto) >= maks
            || regulo.rezulto < JETONOJ_KOMUNAJ
        {
            return Err(Eraro::TroaValoro);
        }
    }
    Ok(())
}

/// Kodigas bajtsekcion per la bajtnivela tokenizilo kaj nedevigaj
/// BPE-kunfandoj.
///
/// La eliglongo neniam superas `enigo.len()`; se `eligo` ne sufiĉas,
/// redonas `Eraro::NesuficaBufro` sen skribi parte.
///
/// # Eraroj
///
/// `Eraro::NesuficaBufro` se `eligo.len() < enigo.len()`;
/// `Eraro::TroaValoro` se la kunfandtabelo estas nevalida.
pub fn kodigi(enigo: &[u8], kunfandoj: &[Kunfando], eligo: &mut [u16]) -> Rezulto<usize> {
    validigi_kunfandojn(kunfandoj)?;
    let komenca = enigo.len();
    if eligo.len() < komenca {
        return Err(Eraro::NesuficaBufro);
    }
    for (indekso, &bajto) in enigo.iter().enumerate() {
        eligo[indekso] = u16::from(bajto);
    }
    let mut longo = komenca;
    let mut restantaj = longo.saturating_sub(1);
    while longo > 1 && restantaj > 0 {
        restantaj -= 1;
        let mut trafis = false;
        'serci: for indekso in 0..longo - 1 {
            for regulo in kunfandoj {
                if regulo.maldekstra == eligo[indekso] && regulo.dekstra == eligo[indekso + 1] {
                    eligo[indekso] = regulo.rezulto;
                    for movo in indekso + 1..longo - 1 {
                        eligo[movo] = eligo[movo + 1];
                    }
                    longo -= 1;
                    trafis = true;
                    break 'serci;
                }
            }
        }
        if !trafis {
            break;
        }
    }
    Ok(longo)
}

/// Malkodigas ĵetonojn al bajtoj laŭ la vortaro.
///
/// La funkcio unue kalkulas la necesan eliglongon kaj nur poste skribas,
/// do neniam skribas preter la eligbufron aŭ parte ĉe eraro.
///
/// # Eraroj
///
/// `Eraro::NevalidaJetono` se iu ĵetono ne estas en la vortaro;
/// `Eraro::NesuficaBufro` se `eligo` estas tro malgranda.
pub fn malkodigi(jetonoj: &[u16], vortaro: &Vortaro<'_>, eligo: &mut [u8]) -> Rezulto<usize> {
    let mut bezono: usize = 0;
    for &jetono in jetonoj {
        let longo = signifo_longo(jetono, vortaro)?;
        bezono = bezono.checked_add(longo).ok_or(Eraro::TroaValoro)?;
    }
    if eligo.len() < bezono {
        return Err(Eraro::NesuficaBufro);
    }
    let mut skribita = 0usize;
    for &jetono in jetonoj {
        if jetono < BAJTA_VORTARO {
            eligo[skribita] = jetono as u8;
            skribita += 1;
        } else if let Some(teksto) = speciala_teksto(jetono) {
            for &bajto in teksto {
                eligo[skribita] = bajto;
                skribita += 1;
            }
        } else {
            let indekso = usize::from(jetono - JETONOJ_KOMUNAJ);
            let teksto = *vortaro
                .signifoj()
                .get(indekso)
                .ok_or(Eraro::NevalidaJetono)?;
            for &bajto in teksto {
                eligo[skribita] = bajto;
                skribita += 1;
            }
        }
    }
    Ok(skribita)
}

fn signifo_longo(jetono: u16, vortaro: &Vortaro<'_>) -> Rezulto<usize> {
    if jetono < BAJTA_VORTARO {
        return Ok(1);
    }
    if let Some(teksto) = speciala_teksto(jetono) {
        return Ok(teksto.len());
    }
    let indekso = usize::from(jetono - JETONOJ_KOMUNAJ);
    vortaro
        .signifoj()
        .get(indekso)
        .map(|signifo| signifo.len())
        .ok_or(Eraro::NevalidaJetono)
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::vortaro::{ID_FINO, ID_KODO};

    #[test]
    fn bazaj_bajtoj_rondiras() {
        let enigo = b"Vendredo! \0\xff";
        let mut jetonoj = [0u16; 16];
        let longo = kodigi(enigo, &[], &mut jetonoj).unwrap();
        assert_eq!(longo, enigo.len());
        let vortaro = Vortaro::nova(&[], &[]).unwrap();
        let mut eligo = [0u8; 16];
        let malkodita = malkodigi(&jetonoj[..longo], &vortaro, &mut eligo).unwrap();
        assert_eq!(&eligo[..malkodita], enigo);
    }

    #[test]
    fn specialaj_kaj_kunfandaj_jetonoj() {
        let vortaro = Vortaro::nova(&[], &[]).unwrap();
        let jetonoj = [ID_KODO, u16::from(b'A'), ID_FINO];
        let mut eligo = [0u8; 32];
        let longo = malkodigi(&jetonoj, &vortaro, &mut eligo).unwrap();
        assert_eq!(&eligo[..longo], b"<kodo>A<fino>");

        let reguloj = [Kunfando {
            maldekstra: u16::from(b'a'),
            dekstra: u16::from(b'b'),
            rezulto: JETONOJ_KOMUNAJ,
        }];
        let signifo: &[u8] = b"ab";
        let signifoj = [signifo];
        let vortaro = Vortaro::nova(&reguloj, &signifoj).unwrap();
        let mut jetonoj = [0u16; 4];
        let longo = kodigi(b"abab", &reguloj, &mut jetonoj).unwrap();
        assert_eq!(&jetonoj[..longo], &[JETONOJ_KOMUNAJ, JETONOJ_KOMUNAJ]);
        let mut eligo = [0u8; 8];
        let malkodita = malkodigi(&jetonoj[..longo], &vortaro, &mut eligo).unwrap();
        assert_eq!(&eligo[..malkodita], b"abab");
    }

    #[test]
    fn eraroj_de_bufroj_kaj_jetonoj() {
        let mut jetonoj = [0u16; 2];
        assert_eq!(kodigi(b"abc", &[], &mut jetonoj), Err(Eraro::NesuficaBufro));
        let vortaro = Vortaro::nova(&[], &[]).unwrap();
        let mut eligo = [0u8; 2];
        assert_eq!(
            malkodigi(&[0, 0, 0], &vortaro, &mut eligo),
            Err(Eraro::NesuficaBufro)
        );
        assert_eq!(
            malkodigi(&[999], &vortaro, &mut eligo),
            Err(Eraro::NevalidaJetono)
        );
    }
}
