//! Kani-pruvoj por la VRD1-pezoj.

use crate::pesformato::{Kapo, Sekcio, validigi_sekciojn};

#[kani::proof]
fn pesformato_sen_paniko() {
    let bufro: [u8; 64] = kani::any();
    let _ = Kapo::legi(&bufro);
}

#[kani::proof]
fn offsetoj_en_limoj() {
    let bufro_longo: usize = kani::any();
    let pozicio: u32 = kani::any();
    let longo: u32 = kani::any();
    let sekcioj = [Sekcio {
        tipo: 1,
        pozicio,
        longo,
        skalo: 65536,
    }];
    let _ = validigi_sekciojn(bufro_longo, &sekcioj);
}

#[kani::proof]
fn kontrolsumo() {
    let bufro: [u8; 16] = kani::any();
    let sumo = crate::pesformato::kontrolsumo(&bufro);
    assert_eq!(sumo, crate::pesformato::kontrolsumo(&bufro));
}

#[kani::proof]
fn dimensioj_limaj() {
    let tavoloj: u16 = kani::any();
    let d_modelo: u16 = kani::any();
    let kapoj: u16 = kani::any();
    let d_ff: u16 = kani::any();
    let vortaro: u16 = kani::any();
    let kunteksto: u16 = kani::any();
    let agordo = crate::transformilo::Agordo::nova(
        usize::from(tavoloj),
        usize::from(d_modelo),
        usize::from(kapoj),
        usize::from(d_ff),
        usize::from(vortaro),
        usize::from(kunteksto),
    );
    let _ = agordo.validigi();
}
