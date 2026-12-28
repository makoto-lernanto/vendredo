use crate::eraro::Eraro;
use crate::limoj::{MAKSIMUMA_PENSO, validigi_penson};

/// K02: `validigi_penson` akceptas ĝuste la valorojn `0..=MAKSIMUMA_PENSO`.
#[kani::proof]
fn penso_validigita() {
    let valoro: u32 = kani::any();
    match validigi_penson(valoro) {
        Ok(penso) => assert!(penso <= MAKSIMUMA_PENSO),
        Err(eraro) => {
            assert_eq!(eraro, Eraro::TroaValoro);
            assert!(valoro > u32::from(MAKSIMUMA_PENSO));
        }
    }
}
