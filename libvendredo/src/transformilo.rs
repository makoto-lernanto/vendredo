//! Decoder-only transformilo: tavoloj, antaŭeniro, RMSNorm, RoPE, kaŭza
//! MHA kun KV-kaŝmemoro, SwiGLU-MLP kaj ligitaj enigaj/eligaj pezoj.
//!
//! La funkcioj estas skalaraj referencaj funkcioj; ĉiuj aritmetikoj estas
//! entjeraj (Q16.16 por aktivigoj kaj pezoj) kaj determinismaj.

use crate::agoj::{rmsnorm, silu_q16};
use crate::atento::{apliki_ropecion, atentaj_pezoj, atentaj_valoroj};
use crate::eraro::{Eraro, Rezulto};
use crate::fiksa::{Q16_DUONO, adicii, multipliki, saturi_i64};
use crate::kasmemoro::Kasmemoro;
use crate::limoj::{
    MAKSIMUMA_D_FF, MAKSIMUMA_D_MODELO, MAKSIMUMA_KAPOJ, MAKSIMUMA_TAVOLOJ, MAKSIMUMA_VORTARO,
    validigi_kuntekston,
};
use crate::vortaro::JETONOJ_KOMUNAJ;

/// Agordo de transformilo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agordo {
    /// Nombro da transformilaj tavoloj.
    pub tavoloj: usize,
    /// Dimensio de la kaŝita stato.
    pub d_modelo: usize,
    /// Nombro da atentaj kapoj (`d_modelo` estas dividebla per ĝi).
    pub kapoj: usize,
    /// Interna dimensio de SwiGLU.
    pub d_ff: usize,
    /// Grandeco de la vortaro.
    pub vortaro: usize,
    /// Akceptita kunteksto (eno + eligo), en ĵetonoj.
    pub kunteksto: usize,
}

impl Agordo {
    /// Kreas agordon sen validigo; uzu [`Agordo::validigi`].
    pub const fn nova(
        tavoloj: usize,
        d_modelo: usize,
        kapoj: usize,
        d_ff: usize,
        vortaro: usize,
        kunteksto: usize,
    ) -> Self {
        Self {
            tavoloj,
            d_modelo,
            kapoj,
            d_ff,
            vortaro,
            kunteksto,
        }
    }

    /// Validigas la agordon kontraŭ la statikaj limoj (§6.1).
    ///
    /// # Eraroj
    ///
    /// `Eraro::TroaValoro` aŭ `Eraro::NeakordajDimensioj`, se iu valoro
    /// estas ekster la limoj aŭ `d_modelo` ne estas dividebla per `kapoj`
    /// kun para kapodimensio.
    pub fn validigi(&self) -> Rezulto<()> {
        if self.tavoloj == 0 || self.tavoloj > usize::from(MAKSIMUMA_TAVOLOJ) {
            return Err(Eraro::TroaValoro);
        }
        if self.d_modelo == 0 || self.d_modelo > usize::from(MAKSIMUMA_D_MODELO) {
            return Err(Eraro::TroaValoro);
        }
        if self.kapoj == 0 || self.kapoj > usize::from(MAKSIMUMA_KAPOJ) {
            return Err(Eraro::TroaValoro);
        }
        if !self.d_modelo.is_multiple_of(self.kapoj) {
            return Err(Eraro::NeakordajDimensioj);
        }
        let kapo_dimensio = self.d_modelo / self.kapoj;
        if kapo_dimensio == 0 || !kapo_dimensio.is_multiple_of(2) {
            return Err(Eraro::NeakordajDimensioj);
        }
        if self.d_ff == 0 || self.d_ff > usize::from(MAKSIMUMA_D_FF) {
            return Err(Eraro::TroaValoro);
        }
        if self.vortaro < usize::from(JETONOJ_KOMUNAJ)
            || self.vortaro > usize::from(MAKSIMUMA_VORTARO)
        {
            return Err(Eraro::TroaValoro);
        }
        validigi_kuntekston(self.kunteksto)?;
        Ok(())
    }

    /// Dimensio de unu atenta kapo.
    pub fn kapo_dimensio(&self) -> Rezulto<usize> {
        self.validigi()?;
        Ok(self.d_modelo / self.kapoj)
    }
}

/// Pezoj de unu transformilo, ĉiuj en Q16.16 (ligitaj enigaj kaj eligaj
/// pezoj).
#[derive(Debug, Clone, Copy)]
pub struct Pezoj<'a> {
    /// Eniga tabelo `vortaro × d_modelo`.
    pub eniga_tabelo: &'a [i32],
    /// Normigaj pezoj de la unua normigilo por ĉiu tavolo
    /// (`tavoloj × d_modelo`).
    pub normo1: &'a [i32],
    /// Demanda projekcio `tavoloj × d_modelo × d_modelo`.
    pub demandaj_pezoj: &'a [i32],
    /// Klava projekcio `tavoloj × d_modelo × d_modelo`.
    pub klavaj_pezoj: &'a [i32],
    /// Valora projekcio `tavoloj × d_modelo × d_modelo`.
    pub valoraj_pezoj: &'a [i32],
    /// Eliga atenta projekcio `tavoloj × d_modelo × d_modelo`.
    pub eligaj_pezoj: &'a [i32],
    /// Normigaj pezoj de la dua normigilo por ĉiu tavolo.
    pub normo2: &'a [i32],
    /// Porda projekcio de SwiGLU `tavoloj × d_ff × d_modelo`.
    pub pordaj_pezoj: &'a [i32],
    /// Supra projekcio de SwiGLU `tavoloj × d_ff × d_modelo`.
    pub supraj_pezoj: &'a [i32],
    /// Malsupra projekcio de SwiGLU `tavoloj × d_modelo × d_ff`.
    pub subaj_pezoj: &'a [i32],
    /// Fina normiga pezo `d_modelo`.
    pub normo_fina: &'a [i32],
}

fn multiplu(a: usize, b: usize) -> Rezulto<usize> {
    a.checked_mul(b).ok_or(Eraro::TroaValoro)
}

fn bezono_de_pezoj(agordo: &Agordo) -> Rezulto<[usize; 6]> {
    let d = agordo.d_modelo;
    let ff = agordo.d_ff;
    let t = agordo.tavoloj;
    let enigo = multiplu(agordo.vortaro, d)?;
    let normoj = multiplu(t, d)?;
    let atentaj = multiplu(multiplu(t, d)?, d)?;
    let swiglu = multiplu(multiplu(t, ff)?, d)?;
    let suben = multiplu(multiplu(t, d)?, ff)?;
    Ok([enigo, normoj, atentaj, swiglu, suben, d])
}

impl Pezoj<'_> {
    /// Validigas la longojn de ĉiuj pezaj tabeloj kontraŭ la agordo.
    ///
    /// # Eraroj
    ///
    /// `Eraro::TroaValoro` se agordo aŭ buklo superas limojn;
    /// `Eraro::NeakordajDimensioj` se iu tabelo malkongruas.
    pub fn validigi(&self, agordo: &Agordo) -> Rezulto<()> {
        agordo.validigi()?;
        let bezono = bezono_de_pezoj(agordo)?;
        let [enigo, normoj, atentaj, swiglu, suben, normo_fina] = bezono;
        kontroli_longon(self.eniga_tabelo.len(), enigo)?;
        kontroli_longon(self.normo1.len(), normoj)?;
        kontroli_longon(self.demandaj_pezoj.len(), atentaj)?;
        kontroli_longon(self.klavaj_pezoj.len(), atentaj)?;
        kontroli_longon(self.valoraj_pezoj.len(), atentaj)?;
        kontroli_longon(self.eligaj_pezoj.len(), atentaj)?;
        kontroli_longon(self.normo2.len(), normoj)?;
        kontroli_longon(self.pordaj_pezoj.len(), swiglu)?;
        kontroli_longon(self.supraj_pezoj.len(), swiglu)?;
        kontroli_longon(self.subaj_pezoj.len(), suben)?;
        kontroli_longon(self.normo_fina.len(), normo_fina)?;
        Ok(())
    }
}

fn kontroli_longon(havita: usize, bezonata: usize) -> Rezulto<()> {
    if havita == bezonata {
        Ok(())
    } else {
        Err(Eraro::NeakordajDimensioj)
    }
}

/// Longo de la laborspaco bezonata de [`antaueniri`].
///
/// # Eraroj
///
/// La samaj kiel [`Agordo::validigi`], plus `Eraro::TroaValoro` ĉe
/// aritmetika troo.
pub fn laborspaca_bezono(agordo: &Agordo) -> Rezulto<usize> {
    agordo.validigi()?;
    let d = agordo.d_modelo;
    let ff = agordo.d_ff;
    let ses_d = multiplu(d, 6)?;
    let tri_ff = multiplu(ff, 3)?;
    ses_d
        .checked_add(agordo.kunteksto)
        .and_then(|v| v.checked_add(tri_ff))
        .ok_or(Eraro::TroaValoro)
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

fn matrica_vektora_q16(
    pezaj: &[i32],
    vektoro: &[i32],
    eligo: &mut [i32],
    linioj: usize,
    kolumnoj: usize,
) -> Rezulto<()> {
    if vektoro.len() != kolumnoj || eligo.len() != linioj {
        return Err(Eraro::NeakordajDimensioj);
    }
    let bezono = multiplu(linioj, kolumnoj)?;
    if pezaj.len() != bezono {
        return Err(Eraro::NeakordajDimensioj);
    }
    for linio in 0..linioj {
        let komenco = multiplu(linio, kolumnoj)?;
        let fino = komenco.checked_add(kolumnoj).ok_or(Eraro::TroaValoro)?;
        let peco = pezaj.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)?;
        let valoro = punkta_q16(vektoro, peco);
        if let Some(loko) = eligo.get_mut(linio) {
            *loko = valoro;
        } else {
            return Err(Eraro::IndeksoElLimoj);
        }
    }
    Ok(())
}

fn aldoni_staton(stato: &mut [i32], aldonoj: &[i32]) -> Rezulto<()> {
    if stato.len() != aldonoj.len() {
        return Err(Eraro::NeakordajDimensioj);
    }
    for i in 0..stato.len() {
        let malnova = *stato.get(i).ok_or(Eraro::IndeksoElLimoj)?;
        let aldono = *aldonoj.get(i).ok_or(Eraro::IndeksoElLimoj)?;
        if let Some(loko) = stato.get_mut(i) {
            *loko = adicii(malnova, aldono);
        }
    }
    Ok(())
}

fn parto(tabelo: &[i32], indekso: usize, longo: usize) -> Rezulto<&[i32]> {
    let komenco = multiplu(indekso, longo)?;
    let fino = komenco.checked_add(longo).ok_or(Eraro::TroaValoro)?;
    tabelo.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)
}

/// Antaŭeniro de unu ĵetono ĉe `pozicio` por ĉiuj tavoloj.
///
/// La funkcio skribas la klavojn kaj valorojn en la KV-kaŝmemoron kaj la
/// eligajn logitojn (longo `vortaro`) en `logitoj`. La laborspaco devas
/// havi almenaŭ [`laborspaca_bezono`] elementojn.
///
/// # Eraroj
///
/// `Eraro::NevalidaJetono` se `jetono >= vortaro`; `Eraro::IndeksoElLimoj`
/// se `pozicio >= kunteksto`; `Eraro::NeakordajDimensioj` por malkongrua
/// kaŝmemoro aŭ bufroj; `Eraro::NesuficaBufro` se la laborspaco tro
/// malgrandas; `Eraro::TroaValoro` por malvalida agordo.
pub fn antaueniri(
    agordo: &Agordo,
    pezaj: &Pezoj<'_>,
    kasmemoro: &mut Kasmemoro<'_>,
    pozicio: usize,
    jetono: u16,
    laboro: &mut [i32],
    logitoj: &mut [i32],
) -> Rezulto<()> {
    agordo.validigi()?;
    pezaj.validigi(agordo)?;
    let jetono_uzo = usize::from(jetono);
    if jetono_uzo >= agordo.vortaro {
        return Err(Eraro::NevalidaJetono);
    }
    if pozicio >= agordo.kunteksto {
        return Err(Eraro::IndeksoElLimoj);
    }
    if logitoj.len() != agordo.vortaro {
        return Err(Eraro::NeakordajDimensioj);
    }
    let d = agordo.d_modelo;
    let ff = agordo.d_ff;
    let hd = agordo.kapo_dimensio()?;
    if kasmemoro.tavoloj() != agordo.tavoloj
        || kasmemoro.kapoj() != agordo.kapoj
        || kasmemoro.kapo_dimensio() != hd
        || kasmemoro.kunteksto() != agordo.kunteksto
    {
        return Err(Eraro::NeakordajDimensioj);
    }
    let bezono = laborspaca_bezono(agordo)?;
    if laboro.len() < bezono {
        return Err(Eraro::NesuficaBufro);
    }

    let (stato, resto) = laboro.split_at_mut(d);
    let (normita, resto) = resto.split_at_mut(d);
    let (q, resto) = resto.split_at_mut(d);
    let (k, resto) = resto.split_at_mut(d);
    let (v, resto) = resto.split_at_mut(d);
    let (atenta_eligo, resto) = resto.split_at_mut(d);
    let (atento_pezoj, resto) = resto.split_at_mut(agordo.kunteksto);
    let (pordo, resto) = resto.split_at_mut(ff);
    let (supre, resto) = resto.split_at_mut(ff);
    let (mezo, _) = resto.split_at_mut(ff);

    let eniga_komenco = multiplu(jetono_uzo, d)?;
    let eniga_fino = eniga_komenco.checked_add(d).ok_or(Eraro::TroaValoro)?;
    let eniga_peco = pezaj
        .eniga_tabelo
        .get(eniga_komenco..eniga_fino)
        .ok_or(Eraro::IndeksoElLimoj)?;
    stato.copy_from_slice(eniga_peco);

    for tavolo in 0..agordo.tavoloj {
        let normo1 = parto(pezaj.normo1, tavolo, d)?;
        rmsnorm(stato, normo1, normita)?;
        let demandaj = parto(pezaj.demandaj_pezoj, tavolo, multiplu(d, d)?)?;
        let klavaj = parto(pezaj.klavaj_pezoj, tavolo, multiplu(d, d)?)?;
        let valoraj = parto(pezaj.valoraj_pezoj, tavolo, multiplu(d, d)?)?;
        matrica_vektora_q16(demandaj, normita, q, d, d)?;
        matrica_vektora_q16(klavaj, normita, k, d, d)?;
        matrica_vektora_q16(valoraj, normita, v, d, d)?;
        apliki_ropecion(q, hd, pozicio)?;
        apliki_ropecion(k, hd, pozicio)?;
        for kapo in 0..agordo.kapoj {
            let komenco = multiplu(kapo, hd)?;
            let fino = komenco.checked_add(hd).ok_or(Eraro::TroaValoro)?;
            let kpeco = k.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)?;
            let vpeco = v.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)?;
            kasmemoro.skribi(tavolo, kapo, pozicio, kpeco, vpeco)?;
        }
        let n = pozicio.checked_add(1).ok_or(Eraro::TroaValoro)?;
        let n_hd = multiplu(n, hd)?;
        for kapo in 0..agordo.kapoj {
            let komenco = multiplu(kapo, hd)?;
            let fino = komenco.checked_add(hd).ok_or(Eraro::TroaValoro)?;
            let qpeco = q.get(komenco..fino).ok_or(Eraro::IndeksoElLimoj)?;
            let klavo_peco = kasmemoro
                .klavo(tavolo, kapo)?
                .get(..n_hd)
                .ok_or(Eraro::IndeksoElLimoj)?;
            let valoro_peco = kasmemoro
                .valoro(tavolo, kapo)?
                .get(..n_hd)
                .ok_or(Eraro::IndeksoElLimoj)?;
            let pezo_peco = atento_pezoj.get_mut(..n).ok_or(Eraro::IndeksoElLimoj)?;
            atentaj_pezoj(qpeco, klavo_peco, pozicio, hd, pezo_peco)?;
            let elig_peco = atenta_eligo
                .get_mut(komenco..fino)
                .ok_or(Eraro::IndeksoElLimoj)?;
            atentaj_valoroj(pezo_peco, valoro_peco, n, hd, elig_peco)?;
        }
        let eligaj = parto(pezaj.eligaj_pezoj, tavolo, multiplu(d, d)?)?;
        matrica_vektora_q16(eligaj, atenta_eligo, q, d, d)?;
        aldoni_staton(stato, q)?;

        let normo2 = parto(pezaj.normo2, tavolo, d)?;
        rmsnorm(stato, normo2, normita)?;
        let pordaj = parto(pezaj.pordaj_pezoj, tavolo, multiplu(ff, d)?)?;
        let supraj = parto(pezaj.supraj_pezoj, tavolo, multiplu(ff, d)?)?;
        matrica_vektora_q16(pordaj, normita, pordo, ff, d)?;
        matrica_vektora_q16(supraj, normita, supre, ff, d)?;
        for i in 0..ff {
            let p = *pordo.get(i).ok_or(Eraro::IndeksoElLimoj)?;
            let u = *supre.get(i).ok_or(Eraro::IndeksoElLimoj)?;
            let valoro = multipliki(silu_q16(p), u);
            if let Some(loko) = mezo.get_mut(i) {
                *loko = valoro;
            }
        }
        let subaj = parto(pezaj.subaj_pezoj, tavolo, multiplu(d, ff)?)?;
        matrica_vektora_q16(subaj, mezo, normita, d, ff)?;
        aldoni_staton(stato, normita)?;
    }

    rmsnorm(stato, pezaj.normo_fina, normita)?;
    for indekso in 0..agordo.vortaro {
        let komenco = multiplu(indekso, d)?;
        let fino = komenco.checked_add(d).ok_or(Eraro::TroaValoro)?;
        let peco = pezaj
            .eniga_tabelo
            .get(komenco..fino)
            .ok_or(Eraro::IndeksoElLimoj)?;
        let logito = punkta_q16(normita, peco);
        if let Some(loko) = logitoj.get_mut(indekso) {
            *loko = logito;
        } else {
            return Err(Eraro::IndeksoElLimoj);
        }
    }
    Ok(())
}
