use crate::elektilo::{Sampolo, Semilo, argmax, elekti, sojlo_topk, sojlo_topp};
use crate::fiksa::Q16_UNU;

/// S01: la elektita ĵetono ĉiam estas ene de la vortaro.
#[kani::proof]
#[kani::unwind(24)]
fn elektita_indico_en_vortaro() {
    let logitoj: [i32; 2] = kani::any();
    let mut probabloj = [0i32; 2];
    match argmax(&logitoj) {
        Ok(indekso) => assert!(indekso < 2),
        Err(_) => panic!("la tabelo ne estas malplena"),
    }
    let agordoj = Sampolo::nova(false, Q16_UNU, 0, Q16_UNU);
    let mut semilo = Semilo::nova(0);
    match elekti(&logitoj, &agordoj, &mut semilo, &mut probabloj) {
        Ok(indekso) => assert!(indekso < 2),
        Err(_) => panic!("la agordoj estas validaj"),
    }
    let avara = Sampolo::avara();
    let mut semilo = Semilo::nova(0);
    match elekti(&logitoj, &avara, &mut semilo, &mut probabloj) {
        Ok(indekso) => assert!(indekso < 2),
        Err(_) => panic!("la agordoj estas validaj"),
    }
}

/// S02: la sojloj de top-k kaj top-p respektas la probablolimojn.
#[kani::proof]
#[kani::unwind(40)]
fn topk_topp_limoj() {
    let a: i32 = kani::any();
    let b: i32 = kani::any();
    let logitoj = [a, b];
    assert_eq!(sojlo_topk(&logitoj, 0), Ok(i32::MIN));
    assert_eq!(sojlo_topk(&logitoj, 2), Ok(i32::MIN));
    let sojlo = match sojlo_topk(&logitoj, 1) {
        Ok(s) => s,
        Err(_) => panic!("la tabelo estas valida"),
    };
    let maks = if a >= b { a } else { b };
    assert_eq!(sojlo, maks);

    let p0: i32 = kani::any();
    let p1: i32 = kani::any();
    let pp: i32 = kani::any();
    kani::assume(p0 >= 0 && p0 <= Q16_UNU);
    kani::assume(p1 >= 0 && p1 <= Q16_UNU);
    kani::assume(pp >= 0 && pp <= Q16_UNU);
    let probabloj = [p0, p1];
    let sojlo_p = match sojlo_topp(&probabloj, pp) {
        Ok(s) => s,
        Err(_) => panic!("la probabloj estas validaj"),
    };
    assert!(sojlo_p >= 0);
    assert!(sojlo_p <= Q16_UNU);
    if pp == 0 || pp == Q16_UNU {
        assert_eq!(sojlo_p, 0);
    }
}

/// S03: avara elekto redonas validan indekson kun la plej granda logito.
#[kani::proof]
#[kani::unwind(12)]
fn avara_argmax() {
    let logitoj: [i32; 4] = kani::any();
    let n: usize = kani::any();
    kani::assume(n >= 1);
    kani::assume(n <= 4);
    let indekso = match argmax(&logitoj[..n]) {
        Ok(i) => i,
        Err(_) => panic!("la tabelo ne estas malplena"),
    };
    assert!(indekso < n);
    for alia in 0..n {
        assert!(logitoj[indekso] >= logitoj[alia]);
    }
}

/// S04: sama semo kaj sama vokosekvenco donas saman eligon.
#[kani::proof]
#[kani::unwind(24)]
fn prng_determinismo() {
    let semo: u64 = kani::any();
    let logitoj = [0i32, 0];
    let agordoj = Sampolo::nova(false, Q16_UNU, 0, Q16_UNU);
    let mut unua = Semilo::nova(semo);
    let mut dua = Semilo::nova(semo);
    let mut p1 = [0i32; 2];
    let mut p2 = [0i32; 2];
    for _ in 0..3 {
        let r1 = elekti(&logitoj, &agordoj, &mut unua, &mut p1);
        let r2 = elekti(&logitoj, &agordoj, &mut dua, &mut p2);
        assert_eq!(r1, r2);
        assert_eq!(p1, p2);
    }
    assert_eq!(unua.stato(), dua.stato());
}
