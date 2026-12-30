use crate::eraro::Eraro;
use crate::tokenizilo::{Kunfando, kodigi, malkodigi};
use crate::vortaro::{JETONOJ_KOMUNAJ, Vortaro};

/// V01: `malkode(tokenize(b)) == b` por ĉiu mallonga bajtsekvenco.
#[kani::proof]
#[kani::unwind(20)]
fn tokeniza_rondiro() {
    let enigo: [u8; 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let neniaj: [Kunfando; 0] = [];
    let signifoj: [&[u8]; 0] = [];
    let mut jetonoj = [0u16; 4];
    let mut eligo = [0u8; 4];
    let longo = match kodigi(&enigo[..n], &neniaj, &mut jetonoj[..n]) {
        Ok(l) => l,
        Err(_) => panic!("la eligbufro sufiĉas"),
    };
    assert_eq!(longo, n);
    let vortaro = match Vortaro::nova(&neniaj, &signifoj) {
        Ok(v) => v,
        Err(_) => panic!("la baza vortaro estas valida"),
    };
    let malkodita = match malkodigi(&jetonoj[..longo], &vortaro, &mut eligo[..n]) {
        Ok(l) => l,
        Err(_) => panic!("la eligbufro sufiĉas por malkodigi"),
    };
    assert_eq!(malkodita, n);
    for indekso in 0..n {
        assert_eq!(eligo[indekso], enigo[indekso]);
    }
}

/// V02: kodigo kaj malkodigo neniam panikas aŭ skribas preter la
/// eligbufro; tro malgranda bufro redonas `NesuficaBufro`.
#[kani::proof]
#[kani::unwind(32)]
fn tokenizilo_sen_eliro() {
    let enigo: [u8; 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let kapacito: usize = kani::any();
    kani::assume(kapacito <= 4);
    let neniaj: [Kunfando; 0] = [];
    let mut jetonoj = [0xAAu16; 4];
    let rezulto = kodigi(&enigo[..n], &neniaj, &mut jetonoj[..kapacito]);
    if kapacito < n {
        assert_eq!(rezulto, Err(Eraro::NesuficaBufro));
    } else {
        match rezulto {
            Ok(longo) => {
                assert_eq!(longo, n);
                for indekso in longo..kapacito {
                    assert_eq!(jetonoj[indekso], 0xAAu16);
                }
            }
            Err(_) => panic!("la bufro sufiĉas"),
        }
    }

    let enigaj_jetonoj: [u16; 2] = kani::any();
    let nombro: usize = kani::any();
    kani::assume(nombro <= 2);
    let eliga_kapacito: usize = kani::any();
    kani::assume(eliga_kapacito <= 8);
    let signifoj: [&[u8]; 0] = [];
    let vortaro = match Vortaro::nova(&neniaj, &signifoj) {
        Ok(v) => v,
        Err(_) => panic!("la baza vortaro estas valida"),
    };
    let mut eligo = [0xAAu8; 8];
    let rezulto = malkodigi(
        &enigaj_jetonoj[..nombro],
        &vortaro,
        &mut eligo[..eliga_kapacito],
    );
    match rezulto {
        Ok(longo) => {
            assert!(longo <= eliga_kapacito);
            for indekso in longo..eliga_kapacito {
                assert_eq!(eligo[indekso], 0xAAu8);
            }
        }
        Err(eraro) => {
            assert!(matches!(
                eraro,
                Eraro::NesuficaBufro | Eraro::NevalidaJetono
            ));
        }
    }
}

/// V03: la eliglongo de kodigo neniam superas la eniglongon.
#[kani::proof]
#[kani::unwind(30)]
fn tokeniza_eliglongo() {
    let enigo: [u8; 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= 4);
    let regulo = Kunfando {
        maldekstra: kani::any(),
        dekstra: kani::any(),
        rezulto: kani::any(),
    };
    kani::assume(u32::from(regulo.maldekstra) < 1000);
    kani::assume(u32::from(regulo.dekstra) < 1000);
    kani::assume(regulo.rezulto >= JETONOJ_KOMUNAJ);
    kani::assume(u32::from(regulo.rezulto) < 1000);
    let reguloj = [regulo];
    let mut jetonoj = [0u16; 4];
    let longo = match kodigi(&enigo[..n], &reguloj, &mut jetonoj[..n]) {
        Ok(l) => l,
        Err(_) => panic!("la regulo kaj bufro estas validaj"),
    };
    assert!(longo <= n);
    if n == 0 {
        assert_eq!(longo, 0);
    }
}

/// V04: la BPE-kunfanda buklo finiĝas en barita nombro da paŝoj.
#[kani::proof]
#[kani::unwind(30)]
fn kunfanda_buklo_finigas() {
    let enigo: [u8; 4] = kani::any();
    let regulo = Kunfando {
        maldekstra: kani::any(),
        dekstra: kani::any(),
        rezulto: kani::any(),
    };
    kani::assume(u32::from(regulo.maldekstra) < 1000);
    kani::assume(u32::from(regulo.dekstra) < 1000);
    kani::assume(regulo.rezulto >= JETONOJ_KOMUNAJ);
    kani::assume(u32::from(regulo.rezulto) < 1000);
    let mut eligo = [0u16; 4];
    let longo = match kodigi(&enigo, &[regulo], &mut eligo) {
        Ok(l) => l,
        Err(_) => panic!("la regulo kaj bufro estas validaj"),
    };
    assert!(longo <= 4);

    let fiksa = Kunfando {
        maldekstra: 0,
        dekstra: 0,
        rezulto: JETONOJ_KOMUNAJ,
    };
    let enigo_fiksa = [0u8, 0, 0];
    let mut eligo_fiksa = [0u16; 3];
    let longo_fiksa = match kodigi(&enigo_fiksa, &[fiksa], &mut eligo_fiksa) {
        Ok(l) => l,
        Err(_) => panic!("la fiksa regulo estas valida"),
    };
    assert_eq!(longo_fiksa, 2);
    assert_eq!(&eligo_fiksa[..longo_fiksa], &[JETONOJ_KOMUNAJ, 0]);
}
