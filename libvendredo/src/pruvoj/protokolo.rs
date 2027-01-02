//! Kani-pruvoj por la Esperanta ordonparsero.

use crate::protokolo::legi_ordono;

#[kani::proof]
#[kani::unwind(10)]
fn komandparsero_tuteca() {
    let linio: [u8; 8] = kani::any();
    let _ = legi_ordono(&linio);
}
