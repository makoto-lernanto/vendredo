//! Oraj testoj: fiksaj enigoj kun fiksaj elĉenoj por la M1-kernoj.

use libvendredo::agoj::{entjera_sqrt, exp_negativa, inversa_sqrt_q16, softmax, sqrt_q16};
use libvendredo::elektilo::Semilo;
use libvendredo::eraro::Eraro;
use libvendredo::fiksa::{Q16_DUONO, Q16_UNU, adicii, dividi, multipliki};
use libvendredo::matrico::{matrica_vektora, punkta_produto};
use libvendredo::tensoro::Tensoro;

#[test]
fn fiksa_oraj_elcenoj() {
    assert_eq!(adicii(Q16_UNU, Q16_UNU), 2 * Q16_UNU);
    assert_eq!(multipliki(Q16_UNU / 4, Q16_UNU / 2), Q16_UNU / 8);
    assert_eq!(multipliki(-Q16_UNU, Q16_DUONO), -Q16_DUONO);
    assert_eq!(dividi(Q16_UNU, 2 * Q16_UNU), Ok(Q16_DUONO));
    assert_eq!(dividi(1, 0), Err(Eraro::DividoPerNulo));
}

#[test]
fn sqrt_kaj_lut_oraj_elcenoj() {
    assert_eq!(entjera_sqrt(1_000_000), 1000);
    assert_eq!(sqrt_q16(4 * Q16_UNU), Ok(2 * Q16_UNU));
    assert_eq!(inversa_sqrt_q16(4 * Q16_UNU), Ok(Q16_DUONO));
    assert_eq!(exp_negativa(Q16_UNU), 24109);
    assert_eq!(exp_negativa(8 * Q16_UNU), 22);
}

#[test]
fn softmax_oraj_elcenoj() {
    let mut eligo = [0i32; 2];
    softmax(&[0, Q16_UNU], &mut eligo).unwrap();
    assert_eq!(eligo, [17625, 47910]);

    let mut eligo = [0i32; 3];
    softmax(&[0, Q16_DUONO, -Q16_DUONO], &mut eligo).unwrap();
    assert_eq!(eligo, [20132, 33192, 12210]);
}

#[test]
fn prng_oraj_elcenoj() {
    let mut semilo = Semilo::nova(0);
    assert_eq!(semilo.sekva(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(semilo.sekva(), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(semilo.sekva(), 0x06C4_5D18_8009_454F);
}

#[test]
fn tensoro_kaj_matrico_oraj_elcenoj() {
    let datumoj = [10, 20, 30, 40, 50, 60];
    let tensoro = Tensoro::nova(&datumoj, &[2, 3]).unwrap();
    assert_eq!(tensoro.legi(&[1, 2]), Ok(60));
    assert_eq!(tensoro.legi(&[2, 0]), Err(Eraro::IndeksoElLimoj));

    assert_eq!(punkta_produto(&[1, 2, 3], &[4, 5, 6]), Ok(32));
    let pezaj = [1i8, 2, 3, 4];
    let vektoro = [5i32, 6];
    let mut eligo = [0i32; 2];
    matrica_vektora(&pezaj, &vektoro, &mut eligo, 2).unwrap();
    assert_eq!(eligo, [17, 39]);
}
