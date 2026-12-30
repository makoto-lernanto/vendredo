//! Permanaj hazardaj nombroj (SplitMix64) kaj elektilo de ĵetonoj.
//!
//! La elektilo subtenas avaran elekton, temperaturon, top-k kaj top-p.
//! Ĉiuj aritmetikoj estas entjeraj kaj determinismaj.

use crate::eraro::{Eraro, Rezulto};

/// Ora konstanto de SplitMix64.
pub const SPLITMIX_GAMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Semilo por SplitMix64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Semilo {
    stato: u64,
}

impl Semilo {
    /// Kreas semilon kun la donita semo.
    pub const fn nova(semo: u64) -> Self {
        Self { stato: semo }
    }

    /// Montras la nunan internan staton.
    pub const fn stato(&self) -> u64 {
        self.stato
    }

    /// Redonas la sekvan hazardan `u64`.
    pub fn sekva(&mut self) -> u64 {
        self.stato = self.stato.wrapping_add(SPLITMIX_GAMA);
        let mut z = self.stato;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Agordoj de la elektilo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sampolo {
    /// Se `true`, elekto estas avara (argmax) sendepende de la aliaj kampoj.
    pub avara: bool,
    /// Temperaturo en Q16.16; devas esti pozitiva se ne avara.
    pub temperaturo_q16: i32,
    /// Nombro da plej bonaj ĵetonoj konservotaj; `0` aŭ `>= n` sen limo.
    pub top_k: usize,
    /// Akumula probabla sojlo en Q16.16; `Q16_UNU` sen limo.
    pub top_p_q16: i32,
}

impl Sampolo {
    /// Apriora avara elekto.
    pub const fn avara() -> Self {
        Self {
            avara: true,
            temperaturo_q16: crate::fiksa::Q16_UNU,
            top_k: 0,
            top_p_q16: crate::fiksa::Q16_UNU,
        }
    }

    /// Kreas ĝeneralajn agordojn.
    pub const fn nova(avara: bool, temperaturo_q16: i32, top_k: usize, top_p_q16: i32) -> Self {
        Self {
            avara,
            temperaturo_q16,
            top_k,
            top_p_q16,
        }
    }
}

/// Avara elekto: redonas la indekson de la plej granda logito.
///
/// Ĉe egaleco redonas la unuan. La indekso ĉiam estas en la enigo.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro` por malplena aŭ tro longa tabelo.
pub fn argmax(logitoj: &[i32]) -> Rezulto<usize> {
    let n = logitoj.len();
    if n == 0 || n > usize::from(crate::limoj::MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    let mut plej_bona = *logitoj.first().ok_or(Eraro::TroaValoro)?;
    let mut indekso = 0usize;
    for (i, &logito) in logitoj.iter().enumerate().skip(1) {
        if logito > plej_bona {
            plej_bona = logito;
            indekso = i;
        }
    }
    Ok(indekso)
}

/// Sojlo de logitoj por top-k.
///
/// Redonas `i32::MIN` se `k == 0` aŭ `k >= n`; alie redonas la plej an
/// sojlon tian, ke almenaŭ `k` logitoj estas `>= sojlo`. Ĉe egalaj
/// logitoj povas resti pli ol `k` ĵetonoj.
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro` por malplena aŭ tro longa tabelo.
pub fn sojlo_topk(logitoj: &[i32], k: usize) -> Rezulto<i32> {
    let n = logitoj.len();
    if n == 0 || n > usize::from(crate::limoj::MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    if k == 0 || k >= n {
        return Ok(i32::MIN);
    }
    let mut malalta: i64 = i64::from(i32::MIN);
    let mut alta: i64 = i64::from(i32::MAX) + 1;
    while malalta + 1 < alta {
        let mezo = malalta + (alta - malalta) / 2;
        let mut nombro = 0usize;
        for &logito in logitoj {
            if i64::from(logito) >= mezo {
                nombro += 1;
            }
        }
        if nombro >= k {
            malalta = mezo;
        } else {
            alta = mezo;
        }
    }
    Ok(malalta as i32)
}

/// Sojlo de probabloj por top-p.
///
/// La probabloj devas esti en `[0, Q16_UNU]`. Redonas sojlon en
/// `[0, Q16_UNU]` tian, ke la sumo de probabloj `>= sojlo` estas almenaŭ
/// `p_q16` (kiam eblas); por `p_q16 <= 0`, `p_q16 >= Q16_UNU` aŭ troa
/// malgranda totala sumo redonas `0` (neniu filtrilo).
///
/// # Eraroj
///
/// Redonas `Eraro::TroaValoro` por malplena aŭ tro longa tabelo, negativa
/// aŭ tro granda probablo, aŭ `p_q16` ekster `[0, Q16_UNU]`.
pub fn sojlo_topp(probabloj: &[i32], p_q16: i32) -> Rezulto<i32> {
    let n = probabloj.len();
    if n == 0 || n > usize::from(crate::limoj::MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    if !(0..=crate::fiksa::Q16_UNU).contains(&p_q16) {
        return Err(Eraro::TroaValoro);
    }
    let mut sumo: i64 = 0;
    for &p in probabloj {
        if !(0..=crate::fiksa::Q16_UNU).contains(&p) {
            return Err(Eraro::TroaValoro);
        }
        sumo += i64::from(p);
    }
    if p_q16 <= 0 || p_q16 >= crate::fiksa::Q16_UNU || sumo < i64::from(p_q16) {
        return Ok(0);
    }
    let mut malalta: i32 = 0;
    let mut alta: i32 = crate::fiksa::Q16_UNU + 1;
    while malalta + 1 < alta {
        let mezo = malalta + (alta - malalta) / 2;
        let mut supera: i64 = 0;
        for &p in probabloj {
            if p >= mezo {
                supera += i64::from(p);
            }
        }
        if supera >= i64::from(p_q16) {
            malalta = mezo;
        } else {
            alta = mezo;
        }
    }
    Ok(malalta)
}

fn softmax_temperatura(logitoj: &[i32], temperaturo: i32, eligo: &mut [i32]) -> Rezulto<()> {
    if temperaturo <= 0 {
        return Err(Eraro::NegativaValoro);
    }
    let mut maks = i32::MIN;
    for &logito in logitoj {
        let skalita = crate::fiksa::dividi(logito, temperaturo)?;
        if skalita > maks {
            maks = skalita;
        }
    }
    let mut sumo: i64 = 0;
    for (indekso, &logito) in logitoj.iter().enumerate() {
        let skalita = crate::fiksa::dividi(logito, temperaturo)?;
        let pezo = crate::agoj::exp_negativa(crate::fiksa::subtrahi(maks, skalita));
        if let Some(loko) = eligo.get_mut(indekso) {
            *loko = pezo;
        } else {
            return Err(Eraro::NeakordajDimensioj);
        }
        sumo += i64::from(pezo);
    }
    if sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    for pezo in eligo.iter_mut() {
        *pezo = crate::agoj::normaligi_pezon(*pezo, sumo)?;
    }
    Ok(())
}

fn normaligi_sampolon(probabloj: &mut [i32]) -> Rezulto<()> {
    let mut sumo: i64 = 0;
    for &p in probabloj.iter() {
        if !(0..=crate::fiksa::Q16_UNU).contains(&p) {
            return Err(Eraro::TroaValoro);
        }
        sumo += i64::from(p);
    }
    if sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    for p in probabloj.iter_mut() {
        *p = crate::agoj::normaligi_pezon(*p, sumo)?;
    }
    Ok(())
}

/// Elektas ĵetonon el logitoj laŭ la agordoj kaj la semilo.
///
/// La funkcio skribas la laborajn probablojn en `probabloj` (sama longeco
/// kiel `logitoj`) kaj redonas indekson en `0..logitoj.len()`.
///
/// # Eraroj
///
/// `Eraro::TroaValoro` por malplena aŭ tro longa tabelo aŭ malvalidaj
/// agordoj; `Eraro::NeakordajDimensioj` se `probabloj` malsamas longe;
/// `Eraro::NegativaValoro` por nepozitiva temperaturo.
pub fn elekti(
    logitoj: &[i32],
    agordoj: &Sampolo,
    semilo: &mut Semilo,
    probabloj: &mut [i32],
) -> Rezulto<usize> {
    let n = logitoj.len();
    if n == 0 || n > usize::from(crate::limoj::MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    if probabloj.len() != n {
        return Err(Eraro::NeakordajDimensioj);
    }
    if agordoj.top_k > usize::from(crate::limoj::MAKSIMUMA_VORTARO) {
        return Err(Eraro::TroaValoro);
    }
    if agordoj.top_p_q16 < 0 || agordoj.top_p_q16 > crate::fiksa::Q16_UNU {
        return Err(Eraro::TroaValoro);
    }
    if agordoj.avara {
        return argmax(logitoj);
    }
    if agordoj.temperaturo_q16 <= 0 {
        return Err(Eraro::NegativaValoro);
    }
    let sojlo_logito = sojlo_topk(logitoj, agordoj.top_k)?;
    softmax_temperatura(logitoj, agordoj.temperaturo_q16, probabloj)?;
    if sojlo_logito != i32::MIN {
        for (indekso, &logito) in logitoj.iter().enumerate() {
            if logito < sojlo_logito
                && let Some(loko) = probabloj.get_mut(indekso)
            {
                *loko = 0;
            }
        }
        normaligi_sampolon(probabloj)?;
    }
    if agordoj.top_p_q16 < crate::fiksa::Q16_UNU {
        let sojlo_p = sojlo_topp(probabloj, agordoj.top_p_q16)?;
        if sojlo_p > 0 {
            for p in probabloj.iter_mut() {
                if *p < sojlo_p {
                    *p = 0;
                }
            }
            normaligi_sampolon(probabloj)?;
        }
    }
    let mut sumo: i64 = 0;
    for &p in probabloj.iter() {
        sumo += i64::from(p);
    }
    if sumo <= 0 {
        return Err(Eraro::TroaValoro);
    }
    let hazarda = semilo.sekva() % (sumo as u64);
    let celo = hazarda as i64;
    let mut akumulita: i64 = 0;
    let mut lasta: usize = 0;
    for (indekso, &p) in probabloj.iter().enumerate() {
        if p > 0 {
            lasta = indekso;
        }
        akumulita += i64::from(p);
        if celo < akumulita {
            return Ok(indekso);
        }
    }
    Ok(lasta)
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::fiksa::Q16_UNU;

    #[test]
    fn splitmix_oaraj_valoroj() {
        let mut semilo = Semilo::nova(0);
        assert_eq!(semilo.sekva(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(semilo.sekva(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(semilo.sekva(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn sama_semo_donas_saman_sekvencon() {
        let mut a = Semilo::nova(42);
        let mut b = Semilo::nova(42);
        for _ in 0..8 {
            assert_eq!(a.sekva(), b.sekva());
        }
        assert_ne!(Semilo::nova(42).stato(), Semilo::nova(43).stato());
    }

    #[test]
    fn argmax_kaj_sojloj() {
        assert_eq!(argmax(&[1, 5, 5, 2]), Ok(1));
        assert_eq!(argmax(&[]), Err(Eraro::TroaValoro));
        assert_eq!(sojlo_topk(&[1, 5, 3], 0), Ok(i32::MIN));
        assert_eq!(sojlo_topk(&[1, 5, 3], 3), Ok(i32::MIN));
        assert_eq!(sojlo_topk(&[1, 5, 3], 1), Ok(5));
        assert_eq!(sojlo_topk(&[1, 5, 3], 2), Ok(3));
        let p = [Q16_UNU / 2, Q16_UNU / 4, Q16_UNU / 4];
        assert_eq!(sojlo_topp(&p, 0), Ok(0));
        assert_eq!(sojlo_topp(&p, Q16_UNU), Ok(0));
        assert_eq!(sojlo_topp(&p, Q16_UNU / 2), Ok(Q16_UNU / 2));
        assert_eq!(sojlo_topp(&p, Q16_UNU - 1), Ok(Q16_UNU / 4));
    }

    #[test]
    fn elektilo_avara_kaj_sampolo() {
        let logitoj = [0, Q16_UNU, 0];
        let mut probs = [0i32; 3];
        let mut semilo = Semilo::nova(7);
        let avara = Sampolo::avara();
        assert_eq!(elekti(&logitoj, &avara, &mut semilo, &mut probs), Ok(1));
        let logitoj = [0, Q16_UNU, -Q16_UNU];
        let agordoj = Sampolo::nova(false, Q16_UNU, 2, Q16_UNU);
        let unua = elekti(&logitoj, &agordoj, &mut semilo, &mut probs);
        assert!(matches!(unua, Ok(0..=2)));
        assert_eq!(probs[2], 0);
        let mut a = Semilo::nova(123);
        let mut b = Semilo::nova(123);
        let mut pa = [0i32; 3];
        let mut pb = [0i32; 3];
        assert_eq!(
            elekti(&logitoj, &agordoj, &mut a, &mut pa),
            elekti(&logitoj, &agordoj, &mut b, &mut pb)
        );
        assert_eq!(a.stato(), b.stato());
    }
}
