//! Kani-pruvoj por la Esperanta ordonparsero.

use crate::protokolo::legi_ordono;

#[kani::proof]
fn komandparsero_tuteca() {
    let linio: [u8; 32] = kani::any();
    let _ = legi_ordono(&linio);
}
