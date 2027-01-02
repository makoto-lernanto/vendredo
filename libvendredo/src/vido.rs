//! Agordo de la submodelo Vido.

use crate::transformilo::Agordo;

/// Sistemprompto de Vido.
pub const ANTAVPROMPTO: &str =
    "Komprenu la homan intencion, ĉiutagan vivon kaj emociojn kun singardo.";

/// Agordo de la ludilo kaj estonta Vido-1-modelo.
pub fn agordo() -> Agordo {
    Agordo::nova(4, 192, 6, 512, 4096, 1024)
}
