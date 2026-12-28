//! Eraroj de la inferenca kerno.

/// Eraro, kiun la kerno povas redoni.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eraro {
    /// Valoro estas super la permesita limo.
    TroaValoro,
}

/// Rezulto de la kernaj operacioj.
pub type Rezulto<T> = Result<T, Eraro>;
