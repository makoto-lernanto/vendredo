use crate::agoj::{SIN_KVARTO, sin_kosinuso, sin_tabela_indico};
use crate::atento::{apliki_ropecion, atentaj_pezoj, atentaj_valoroj};
use crate::eraro::Eraro;
use crate::fiksa::Q16_UNU;
use crate::kasmemoro::Kasmemoro;
use crate::limoj::{MAKSIMUMA_KUNTEKSTO, validigi_kuntekston};

/// A01: la indico de RoPE en la sin/cos-tabelo ĉiam restas ene de
/// `SIN_KVARTO`, kaj tiuj funkcioj neniam panikas.
#[kani::proof]
#[kani::unwind(24)]
fn rospecia_indico() {
    let fazo: u16 = kani::any();
    assert!(sin_tabela_indico(fazo) < SIN_KVARTO.len());
    let (s, k) = sin_kosinuso(fazo);
    let _ = (s, k);
    assert_eq!(sin_kosinuso(0), (0, Q16_UNU));
    assert_eq!(sin_kosinuso(16_384), (Q16_UNU, 0));

    let mut vektoro: [i32; 2] = kani::any();
    let pozicio: usize = kani::any();
    kani::assume(pozicio < usize::from(MAKSIMUMA_KUNTEKSTO));
    assert!(apliki_ropecion(&mut vektoro, 2, pozicio).is_ok());
}

/// A02: skribo kaj legado de KV-kaŝmemoro respektas la longon kaj la
/// indeksojn de `MAKSIMUMA_KUNTEKSTO`.
#[kani::proof]
#[kani::unwind(18)]
fn kv_kasmemora_skribo() {
    let klavo: [i32; 2] = kani::any();
    let valoro: [i32; 2] = kani::any();
    let mut klava_bufro = [0i32; 8];
    let mut valora_bufro = [0i32; 8];
    let mut kasmemoro = match Kasmemoro::nova(&mut klava_bufro, &mut valora_bufro, 1, 1, 2, 4) {
        Ok(k) => k,
        Err(_) => panic!("valida kaŝmemoro"),
    };
    for pozicio in 0..4 {
        assert_eq!(kasmemoro.skribi(0, 0, pozicio, &klavo, &valoro), Ok(()));
    }
    for pozicio in 0..4 {
        match kasmemoro.klavo_pozicia(0, 0, pozicio) {
            Ok(v) => assert_eq!(v, &klavo[..]),
            Err(_) => panic!("la klavo estis skribita"),
        }
        match kasmemoro.valoro_pozicia(0, 0, pozicio) {
            Ok(v) => assert_eq!(v, &valoro[..]),
            Err(_) => panic!("la valoro estis skribita"),
        }
    }
    assert_eq!(
        kasmemoro.skribi(0, 0, 4, &klavo, &valoro),
        Err(Eraro::IndeksoElLimoj)
    );
    assert_eq!(
        kasmemoro.skribi(1, 0, 0, &klavo, &valoro),
        Err(Eraro::IndeksoElLimoj)
    );
    assert_eq!(
        kasmemoro.skribi(0, 0, 0, &klavo[..1], &valoro),
        Err(Eraro::NeakordajDimensioj)
    );
}

/// A03: la atentaj pezoj restas en `[0, Q16_UNU]` kaj ilia sumo ne
/// superas `Q16_UNU`; la pezita sumo de valoroj ne panikas.
#[kani::proof]
#[kani::unwind(40)]
fn atentaj_pezoj_limoj() {
    let demando: [i32; 2] = kani::any();
    let klavoj: [i32; 4] = kani::any();
    let pozicio: usize = kani::any();
    kani::assume(pozicio < 2);
    let mut pezoj = [0i32; 2];
    match atentaj_pezoj(&demando, &klavoj, pozicio, 2, &mut pezoj) {
        Ok(()) => {}
        Err(_) => panic!("la dimensioj estas validaj"),
    }
    let mut sumo: i64 = 0;
    for indekso in 0..2 {
        assert!(pezoj[indekso] >= 0);
        assert!(pezoj[indekso] <= Q16_UNU);
        sumo += i64::from(pezoj[indekso]);
    }
    assert!(sumo <= i64::from(Q16_UNU));
    for indekso in 0..2 {
        if indekso > pozicio {
            assert_eq!(pezoj[indekso], 0);
        }
    }
    let longo = pozicio + 1;
    let mut eligo = [0i32; 2];
    assert!(atentaj_valoroj(&pezoj[..longo], &klavoj[..longo * 2], longo, 2, &mut eligo).is_ok());
}

/// A04: estontaj pozicioj neniam estas atentataj, kaj ŝanĝi iliajn
/// klavojn ne ŝanĝas la pezojn de la pasinteco.
#[kani::proof]
#[kani::unwind(40)]
fn kauza_masko() {
    let demando: [i32; 1] = kani::any();
    let klavoj: [i32; 3] = kani::any();
    let pozicio: usize = kani::any();
    kani::assume(pozicio < 3);
    let mut pezoj = [0i32; 3];
    match atentaj_pezoj(&demando, &klavoj, pozicio, 1, &mut pezoj) {
        Ok(()) => {}
        Err(_) => panic!("la dimensioj estas validaj"),
    }
    for indekso in 0..3 {
        if indekso > pozicio {
            assert_eq!(pezoj[indekso], 0);
        }
    }
    if pozicio < 2 {
        let mut aliaj = klavoj;
        aliaj[2] = aliaj[2].wrapping_add(1);
        let mut pezoj2 = [0i32; 3];
        assert!(atentaj_pezoj(&demando, &aliaj, pozicio, 1, &mut pezoj2).is_ok());
        assert_eq!(pezoj, pezoj2);
    }
}

/// A05: pli longa aŭ malplena kunteksto estas rifuzata.
#[kani::proof]
fn kunteksta_limo() {
    let valoro: usize = kani::any();
    match validigi_kuntekston(valoro) {
        Ok(v) => {
            assert_eq!(v, valoro);
            assert!(v >= 1);
            assert!(v <= usize::from(MAKSIMUMA_KUNTEKSTO));
        }
        Err(eraro) => {
            assert_eq!(eraro, Eraro::TroaValoro);
            assert!(valoro == 0 || valoro > usize::from(MAKSIMUMA_KUNTEKSTO));
        }
    }
    let mut klava_bufro = [0i32; 8];
    let mut valora_bufro = [0i32; 8];
    let rezulto = Kasmemoro::nova(
        &mut klava_bufro,
        &mut valora_bufro,
        1,
        1,
        2,
        usize::from(MAKSIMUMA_KUNTEKSTO) + 1,
    );
    assert_eq!(rezulto.err(), Some(Eraro::TroaValoro));
}
