use crate::agoj::{elserci_linie, entjera_sqrt, exp_negativa, normaligi_pezon};
use crate::elektilo::{SPLITMIX_GAMA, Semilo};
use crate::eraro::Eraro;
use crate::fiksa::{
    Q16_DUONO, Q16_UNU, adicii, dividi, multipliki, saturi_al_intervalon, saturi_i64, subtrahi,
};

/// F01: adicio kaj subtraho de Q16.16 ne panikas kaj respektas saturigon.
#[kani::proof]
fn fiksa_adicio_sen_troo() {
    let a: i32 = kani::any();
    let b: i32 = kani::any();
    let sumo = i64::from(a) + i64::from(b);
    let diferenco = i64::from(a) - i64::from(b);
    assert_eq!(adicii(a, b), saturi_al_intervalon(sumo, i32::MIN, i32::MAX));
    assert_eq!(
        subtrahi(a, b),
        saturi_al_intervalon(diferenco, i32::MIN, i32::MAX)
    );
}

/// F02: multipliko de Q16.16 rondoigas duon-al-supren sen troo en `i64`
/// kaj saturigas la rezulton.
#[kani::proof]
fn fiksa_multobligo_rondoigo() {
    let a: i32 = kani::any();
    let b: i32 = kani::any();
    let produto = i64::from(a) * i64::from(b);
    let rondigita = (produto + i64::from(Q16_DUONO)) >> 16;
    assert_eq!(multipliki(a, b), saturi_i64(rondigita));
    assert_eq!(multipliki(Q16_UNU, a), a);
}

/// F03: divido per nulo estas rifuzata; por `b != 0` la operacio ĉiam
/// sukcesas sen paniko, kaj por `b = ±1` la saturigita kvociento estas
/// ekzakta.
#[kani::proof]
fn fiksa_divido_sen_nuldivizo() {
    let a: i32 = kani::any();
    assert_eq!(dividi(a, 0), Err(Eraro::DividoPerNulo));

    let b: i32 = kani::any();
    if b != 0 {
        assert!(dividi(a, b).is_ok());
    }

    assert_eq!(dividi(a, 1), Ok(saturi_i64(i64::from(a) << 16)));
    assert_eq!(dividi(a, -1), Ok(saturi_i64(-(i64::from(a) << 16))));
}

/// F04: la saturigaj funkcioj respektas la celan intervalon.
#[kani::proof]
fn fiksa_saturigo() {
    let valoro: i64 = kani::any();
    let saturita = saturi_i64(valoro);
    if valoro > i64::from(i32::MAX) {
        assert_eq!(saturita, i32::MAX);
    } else if valoro < i64::from(i32::MIN) {
        assert_eq!(saturita, i32::MIN);
    } else {
        assert_eq!(i64::from(saturita), valoro);
    }

    let min: i32 = kani::any();
    let max: i32 = kani::any();
    let limigita = saturi_al_intervalon(valoro, min, max);
    if min <= max {
        assert!(limigita >= min);
        assert!(limigita <= max);
    } else {
        assert_eq!(limigita, min);
    }
}

/// F05: la permana entjera kvadrata radiko konverĝas en 32 paŝoj kaj
/// redonas `floor(sqrt(n))`. La fina ekzaktiga proprieto estas pruvita
/// por `n <= u16::MAX`; pli grandaj enigoj estas kovritaj de oraj testoj.
#[kani::proof]
#[kani::unwind(35)]
fn entjera_sqrt_limoj() {
    let n: u64 = kani::any();
    kani::assume(n <= u64::from(u16::MAX));
    let radiko = u64::from(entjera_sqrt(n));
    assert!(radiko.wrapping_mul(radiko) <= n);
    let sekva = radiko + 1;
    assert!(sekva.wrapping_mul(sekva) > n);
}

/// F06: ĉiu LUT-eligilo restas ene de la tabelo, ankaŭ ĉe interpolado.
#[kani::proof]
#[kani::unwind(24)]
fn lut_eligilo() {
    let valoroj: [i32; 4] = kani::any();
    let pozicio: i32 = kani::any();
    let rezulto = elserci_linie(&valoroj, pozicio);
    let min = valoroj[0].min(valoroj[1]).min(valoroj[2]).min(valoroj[3]);
    let max = valoroj[0].max(valoroj[1]).max(valoroj[2]).max(valoroj[3]);
    assert!(rezulto >= min);
    assert!(rezulto <= max);

    let enigo: i32 = kani::any();
    let eksponento = exp_negativa(enigo);
    assert!(eksponento >= 22);
    assert!(eksponento <= Q16_UNU);
}

/// F07: normaligita pezo estas en `[0, Q16_UNU]`.
///
/// El tiu ĉi loka lemo por ĉiu pezo `0 <= p <= sumo` sekvas, per sumado
/// super la listo, ke la sumo de `V` normaligitaj pezoj estas en
/// `[Q16_UNU - V, Q16_UNU]`: ĉiu `floor(p_i · 2^16 / sumo)` estas
/// pli granda ol `p_i · 2^16 / sumo - 1`, kaj la ekzaktaj termoj sumiĝas
/// al `Q16_UNU`.
#[kani::proof]
fn softmax_sumo_limoj() {
    let pezo: i32 = kani::any();
    let sumo: i64 = kani::any();
    kani::assume(pezo >= 0);
    kani::assume(sumo > 0);
    kani::assume(i64::from(pezo) <= sumo);
    let rezulto = match normaligi_pezon(pezo, sumo) {
        Ok(rezulto) => rezulto,
        Err(_) => panic!("la enigoj estas en la dokumentita domajno"),
    };
    assert!(rezulto >= 0);
    assert!(rezulto <= Q16_UNU);
}

/// F08: semo 0 ne blokiĝas; la unuaj 16 eligoj de SplitMix64 kovras
/// ĉiun biton per 0 kaj per 1, du samaj semiloj kun semo 0 donas saman
/// sekvencon, kaj la stato antaŭeniras per `SPLITMIX_GAMA`.
#[kani::proof]
#[kani::unwind(24)]
fn prng_limoj() {
    let mut unua = Semilo::nova(0);
    let mut dua = Semilo::nova(0);
    let mut aux_ai = 0u64;
    let mut aux_kaj = u64::MAX;
    let mut indekso = 0;
    while indekso < 16 {
        let valoro = unua.sekva();
        assert_eq!(valoro, dua.sekva());
        aux_ai |= valoro;
        aux_kaj &= valoro;
        indekso += 1;
    }
    assert_eq!(aux_ai, u64::MAX);
    assert_eq!(aux_kaj, 0);
    assert_eq!(unua.stato(), 16u64.wrapping_mul(SPLITMIX_GAMA));
}
