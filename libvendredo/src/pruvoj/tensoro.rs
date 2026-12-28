use crate::eraro::Eraro;
use crate::tensoro::Tensoro;

/// T01: tensora indeksado respektas la longojn aŭ redonas `Eraro`.
#[kani::proof]
#[kani::unwind(8)]
fn tensora_indico() {
    let d0: u8 = kani::any();
    let d1: u8 = kani::any();
    let d2: u8 = kani::any();
    kani::assume(d0 <= 4 && d1 <= 4 && d2 <= 4);
    let formo = [usize::from(d0), usize::from(d1), usize::from(d2)];
    let produto = usize::from(d0) * usize::from(d1) * usize::from(d2);
    let datumoj = [0i32; 64];
    let tensoro = match Tensoro::nova(&datumoj[..produto], &formo) {
        Ok(tensoro) => tensoro,
        Err(_) => panic!("la konstruita tensoro devas esti valida"),
    };

    let indeksoj: [usize; 3] = kani::any();
    match tensoro.indekso(&indeksoj) {
        Ok(indekso) => {
            assert!(indekso < tensoro.longo());
            assert!(tensoro.legi(&indeksoj).is_ok());
        }
        Err(eraro) => {
            assert!(matches!(eraro, Eraro::IndeksoElLimoj | Eraro::TroaValoro));
        }
    }

    let mallongaj = [0usize; 2];
    assert_eq!(tensoro.indekso(&mallongaj), Err(Eraro::NeakordajDimensioj));
}
