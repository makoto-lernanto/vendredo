//! Eraroj de la inferenca kerno.

/// Eraro, kiun la kerno povas redoni.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eraro {
    /// Valoro estas super la permesita limo.
    TroaValoro,
    /// Divido per nulo estis petita.
    DividoPerNulo,
    /// La dimensioj de la argumentoj ne kongruas.
    NeakordajDimensioj,
    /// Indekso estas ekster la limoj de la tensoro.
    IndeksoElLimoj,
    /// Enigo estas negativa aŭ ne pozitiva, kie tio ne estas permesita.
    NegativaValoro,
    /// Ĵetono ne apartenas al la vortaro.
    NevalidaJetono,
    /// La provizita eligbufro estas tro malgranda.
    NesuficaBufro,
    /// VRD1-unuaĵo aŭ sekcio ne kongruas kun la dosierformato.
    MalvalidaPesdosiero,
    /// La kontrolsumo de peza dosiero ne kongruas.
    MalkongruaKontrolsumo,
    /// La versio aŭ kvantigo de peza dosiero ne estas subtenata.
    NesubtenataPesversio,
}

/// Rezulto de la kernaj operacioj.
pub type Rezulto<T> = Result<T, Eraro>;
