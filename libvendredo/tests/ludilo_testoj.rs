//! Oraj testoj de la malgranda ludilo-transformilo.
//!
//! La pezoj estas generitaj permane per SplitMix64 el fiksa semo; la
//! eligo estas fiksa teksto kaj fiksaj ĵetonoj. Ĉar ĉiuj aritmetikoj estas
//! entjeraj, la elĉeno estas bit-identa sur `x86_64` kaj `arm64`.

use libvendredo::elektilo::{Sampolo, Semilo, elekti};
use libvendredo::eraro::Eraro;
use libvendredo::fiksa::Q16_UNU;
use libvendredo::kasmemoro::Kasmemoro;
use libvendredo::limoj::{MAKSIMUMA_KUNTEKSTO, MAKSIMUMA_VORTARO};
use libvendredo::tokenizilo::{kodigi, malkodigi};
use libvendredo::transformilo::{Agordo, Pezoj, antaueniri, laborspaca_bezono};
use libvendredo::vortaro::{JETONOJ_KOMUNAJ, Vortaro};

const SEMO_PEZOJ: u64 = 2814;
const SEMO_SAMPOLO: u64 = 99;
const PROMPTO: &[u8] = b"Vendredo";
const ORA_TEKSTO: &[u8] = b"VendredospCCvXvX";
const ORAJ_JETONOJ: [u16; 16] = [
    86, 101, 110, 100, 114, 101, 100, 111, 115, 112, 67, 67, 118, 88, 118, 88,
];

fn plenigi(bufro: &mut [i32], amplekso: i64, semilo: &mut Semilo) {
    let modulo = 2 * amplekso + 1;
    for loko in bufro.iter_mut() {
        let hazardo = (semilo.sekva() >> 24) as i64;
        let v = (hazardo % modulo) - amplekso;
        *loko = v as i32;
    }
}

fn plenigi_normojn(bufro: &mut [i32], semilo: &mut Semilo) {
    let modulo = 8193i64;
    for loko in bufro.iter_mut() {
        let hazardo = (semilo.sekva() >> 24) as i64;
        let v = (hazardo % modulo) - 4096 + i64::from(Q16_UNU);
        *loko = v as i32;
    }
}

fn generi() -> ([u16; 16], Vec<u8>) {
    let agordo = Agordo::nova(1, 8, 2, 16, usize::from(JETONOJ_KOMUNAJ), 16);
    let mut semilo = Semilo::nova(SEMO_PEZOJ);
    let mut enigo = vec![0i32; usize::from(JETONOJ_KOMUNAJ) * 8];
    let mut normo1 = vec![0i32; 8];
    let mut demandaj_pezoj = vec![0i32; 64];
    let mut klavaj_pezoj = vec![0i32; 64];
    let mut valoraj_pezoj = vec![0i32; 64];
    let mut eligaj_pezoj = vec![0i32; 64];
    let mut normo2 = vec![0i32; 8];
    let mut pordaj_pezoj = vec![0i32; 128];
    let mut supraj_pezoj = vec![0i32; 128];
    let mut subaj_pezoj = vec![0i32; 128];
    let mut normo_fina = vec![0i32; 8];
    let amplekso = i64::from(Q16_UNU) / 4;
    plenigi(&mut enigo, amplekso, &mut semilo);
    plenigi_normojn(&mut normo1, &mut semilo);
    plenigi(&mut demandaj_pezoj, amplekso, &mut semilo);
    plenigi(&mut klavaj_pezoj, amplekso, &mut semilo);
    plenigi(&mut valoraj_pezoj, amplekso, &mut semilo);
    plenigi(&mut eligaj_pezoj, amplekso, &mut semilo);
    plenigi_normojn(&mut normo2, &mut semilo);
    plenigi(&mut pordaj_pezoj, amplekso, &mut semilo);
    plenigi(&mut supraj_pezoj, amplekso, &mut semilo);
    plenigi(&mut subaj_pezoj, amplekso, &mut semilo);
    plenigi_normojn(&mut normo_fina, &mut semilo);
    let pezoj = Pezoj {
        eniga_tabelo: &enigo,
        normo1: &normo1,
        demandaj_pezoj: &demandaj_pezoj,
        klavaj_pezoj: &klavaj_pezoj,
        valoraj_pezoj: &valoraj_pezoj,
        eligaj_pezoj: &eligaj_pezoj,
        normo2: &normo2,
        pordaj_pezoj: &pordaj_pezoj,
        supraj_pezoj: &supraj_pezoj,
        subaj_pezoj: &subaj_pezoj,
        normo_fina: &normo_fina,
    };

    let mut klava_bufro = [0i32; 128];
    let mut valora_bufro = [0i32; 128];
    let mut kasmemoro = Kasmemoro::nova(&mut klava_bufro, &mut valora_bufro, 1, 2, 4, 16).unwrap();
    let mut laboro = vec![0i32; laborspaca_bezono(&agordo).unwrap()];
    let mut logitoj = vec![0i32; usize::from(JETONOJ_KOMUNAJ)];
    let mut probabloj = vec![0i32; usize::from(JETONOJ_KOMUNAJ)];
    let mut jetonoj = [0u16; 16];
    let longo = kodigi(PROMPTO, &[], &mut jetonoj).unwrap();
    assert_eq!(longo, PROMPTO.len());
    for (pozicio, &jetono) in jetonoj.iter().take(longo).enumerate() {
        antaueniri(
            &agordo,
            &pezoj,
            &mut kasmemoro,
            pozicio,
            jetono,
            &mut laboro,
            &mut logitoj,
        )
        .unwrap();
    }

    let mut semilo_sampolo = Semilo::nova(SEMO_SAMPOLO);
    let agordoj = Sampolo::nova(false, Q16_UNU, 8, Q16_UNU - 1);
    let mut skribita = longo;
    while skribita < jetonoj.len() {
        let rezulto = elekti(&logitoj, &agordoj, &mut semilo_sampolo, &mut probabloj).unwrap();
        if rezulto == usize::from(libvendredo::vortaro::ID_FINO) {
            break;
        }
        jetonoj[skribita] = rezulto as u16;
        antaueniri(
            &agordo,
            &pezoj,
            &mut kasmemoro,
            skribita,
            jetonoj[skribita],
            &mut laboro,
            &mut logitoj,
        )
        .unwrap();
        skribita += 1;
    }
    assert_eq!(skribita, jetonoj.len());

    let vortaro = Vortaro::nova(&[], &[]).unwrap();
    let mut teksto = vec![0u8; 64];
    let bajtoj = malkodigi(&jetonoj, &vortaro, &mut teksto).unwrap();
    teksto.truncate(bajtoj);
    (jetonoj, teksto)
}

#[test]
fn ludilo_oraj_elcenoj() {
    let (jetonoj, teksto) = generi();
    assert_eq!(jetonoj, ORAJ_JETONOJ);
    assert_eq!(teksto, ORA_TEKSTO);
    assert_eq!(std::str::from_utf8(&teksto).unwrap(), "VendredospCCvXvX");
    let (jetonoj2, teksto2) = generi();
    assert_eq!(jetonoj, jetonoj2);
    assert_eq!(teksto, teksto2);
}

#[test]
fn transformilaj_eraroj() {
    let agordo = Agordo::nova(1, 2, 1, 4, usize::from(JETONOJ_KOMUNAJ), 4);
    assert!(agordo.validigi().is_ok());
    assert_eq!(
        Agordo::nova(0, 2, 1, 4, usize::from(JETONOJ_KOMUNAJ), 4)
            .validigi()
            .err(),
        Some(Eraro::TroaValoro)
    );
    assert_eq!(
        Agordo::nova(1, 3, 2, 4, usize::from(JETONOJ_KOMUNAJ), 4)
            .validigi()
            .err(),
        Some(Eraro::NeakordajDimensioj)
    );
    assert_eq!(
        Agordo::nova(
            1,
            2,
            1,
            4,
            usize::from(JETONOJ_KOMUNAJ),
            usize::from(MAKSIMUMA_KUNTEKSTO) + 1
        )
        .validigi()
        .err(),
        Some(Eraro::TroaValoro)
    );
    assert_eq!(
        Agordo::nova(1, 2, 1, 4, usize::from(MAKSIMUMA_VORTARO) + 1, 4)
            .validigi()
            .err(),
        Some(Eraro::TroaValoro)
    );

    let enigo = vec![0i32; usize::from(JETONOJ_KOMUNAJ) * 2];
    let normo1 = vec![Q16_UNU; 2];
    let atentaj = vec![0i32; 4];
    let pordaj = vec![0i32; 8];
    let suben = vec![0i32; 8];
    let normo_fina = vec![Q16_UNU; 2];
    let pezoj = Pezoj {
        eniga_tabelo: &enigo,
        normo1: &normo1,
        demandaj_pezoj: &atentaj,
        klavaj_pezoj: &atentaj,
        valoraj_pezoj: &atentaj,
        eligaj_pezoj: &atentaj,
        normo2: &normo1,
        pordaj_pezoj: &pordaj,
        supraj_pezoj: &pordaj,
        subaj_pezoj: &suben,
        normo_fina: &normo_fina,
    };
    let mut klava_bufro = [0i32; 8];
    let mut valora_bufro = [0i32; 8];
    let mut kasmemoro = Kasmemoro::nova(&mut klava_bufro, &mut valora_bufro, 1, 1, 2, 4).unwrap();
    let mut logitoj = vec![0i32; usize::from(JETONOJ_KOMUNAJ)];
    let bezono = laborspaca_bezono(&agordo).unwrap();
    let mut laboro = vec![0i32; bezono];
    assert_eq!(
        antaueniri(
            &agordo,
            &pezoj,
            &mut kasmemoro,
            0,
            0,
            &mut laboro[..bezono - 1],
            &mut logitoj
        ),
        Err(Eraro::NesuficaBufro)
    );
    assert_eq!(
        antaueniri(
            &agordo,
            &pezoj,
            &mut kasmemoro,
            0,
            JETONOJ_KOMUNAJ,
            &mut laboro,
            &mut logitoj
        ),
        Err(Eraro::NevalidaJetono)
    );
    assert_eq!(
        antaueniri(
            &agordo,
            &pezoj,
            &mut kasmemoro,
            4,
            0,
            &mut laboro,
            &mut logitoj
        ),
        Err(Eraro::IndeksoElLimoj)
    );
}
