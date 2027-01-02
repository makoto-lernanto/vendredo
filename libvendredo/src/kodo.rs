//! Agordo de la submodelo Kodo.

use crate::transformilo::Agordo;

/// Sistemprompto de Kodo.
pub const ANTAVPROMPTO: &str =
    "Respondu precize, strukturite kaj fideble pri kodo kaj oficeja laboro.";

/// Agordo de la ludilo kaj estonta Kodo-1-modelo.
pub fn agordo() -> Agordo {
    Agordo::nova(4, 192, 6, 512, 4096, 1024)
}
