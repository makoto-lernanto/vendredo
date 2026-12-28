use crate::eraro::Eraro;
use crate::fiksa::saturi_i64;
use crate::limoj::MAKSIMUMA_D_FF;
use crate::matrico::{matrica_vektora, punkta_produto};
use crate::tensoro::Tensoro;

/// T02: la `i64`-akumulilo ne troas por la dokumentitaj limoj.
#[kani::proof]
fn punkta_produto_sen_troo() {
    let a: i32 = kani::any();
    let w: i8 = kani::any();
    let produto = i64::from(a) * i64::from(w);
    let limo = 1i64 << 38;
    assert!(produto >= -limo);
    assert!(produto <= limo);

    let totala_limo = limo * i64::from(MAKSIMUMA_D_FF);
    assert!(totala_limo < i64::MAX);
}

/// T03: la matrica-vektora produto respektas la eligajn limojn.
#[kani::proof]
#[kani::unwind(8)]
fn matrica_vektora_limoj() {
    let pezoj: [i8; 4] = kani::any();
    let vektoro: [i32; 2] = kani::any();
    let mut eligo = [0i32; 2];
    assert_eq!(matrica_vektora(&pezoj, &vektoro, &mut eligo, 2), Ok(()));

    let sumo0 =
        i64::from(vektoro[0]) * i64::from(pezoj[0]) + i64::from(vektoro[1]) * i64::from(pezoj[1]);
    let sumo1 =
        i64::from(vektoro[0]) * i64::from(pezoj[2]) + i64::from(vektoro[1]) * i64::from(pezoj[3]);
    assert_eq!(eligo[0], saturi_i64(sumo0));
    assert_eq!(eligo[1], saturi_i64(sumo1));

    let mut nulo = [7i32; 2];
    assert_eq!(matrica_vektora(&[], &[], &mut nulo, 2), Ok(()));
    assert_eq!(nulo[0], 0);
    assert_eq!(nulo[1], 0);
}

/// T04: malkongruaj dimensioj redonas `Eraro` kaj neniam panikas.
#[kani::proof]
#[kani::unwind(10)]
fn dimensiaj_eraroj_sen_paniko() {
    let a: [i32; 4] = kani::any();
    let w: [i8; 4] = kani::any();
    let la: usize = kani::any();
    let lw: usize = kani::any();
    kani::assume(la <= 4 && lw <= 4);
    let rezulto = punkta_produto(&a[..la], &w[..lw]);
    if la != lw {
        assert_eq!(rezulto, Err(Eraro::NeakordajDimensioj));
    } else {
        assert!(rezulto.is_ok());
    }

    let pezoj: [i8; 16] = kani::any();
    let vektoro: [i32; 4] = kani::any();
    let eligo_datumoj: [i32; 4] = kani::any();
    let mut eligo = eligo_datumoj;
    let linioj: usize = kani::any();
    let kolumnoj: usize = kani::any();
    let le: usize = kani::any();
    let lp: usize = kani::any();
    kani::assume(linioj <= 4 && kolumnoj <= 4 && le <= 4 && lp <= 16);
    let bezono = linioj * kolumnoj;
    let rezulto = matrica_vektora(&pezoj[..lp], &vektoro[..kolumnoj], &mut eligo[..le], linioj);
    if le != linioj || lp != bezono {
        assert!(rezulto.is_err());
    } else {
        assert!(rezulto.is_ok());
    }
    assert_eq!(
        matrica_vektora(&[], &[], &mut [], usize::from(MAKSIMUMA_D_FF) + 1),
        Err(Eraro::TroaValoro)
    );

    let formo: [usize; 2] = kani::any();
    kani::assume(formo[0] <= 4 && formo[1] <= 4);
    let datumoj: [i32; 16] = kani::any();
    let ld: usize = kani::any();
    kani::assume(ld <= 16);
    let produto = formo[0] * formo[1];
    match Tensoro::nova(&datumoj[..ld], &formo) {
        Ok(tensoro) => {
            assert_eq!(ld, produto);
            let indeksoj: [usize; 2] = kani::any();
            let _ = tensoro.legi(&indeksoj);
            let malbonaj = [0usize; 1];
            assert_eq!(tensoro.indekso(&malbonaj), Err(Eraro::NeakordajDimensioj));
        }
        Err(_) => assert!(ld != produto),
    }
    assert_eq!(Tensoro::nova(&[], &[usize::MAX, 2]), Err(Eraro::TroaValoro));
}
