//! Permanaj hazardaj nombroj: SplitMix64.
//!
//! En M1 nur la PRNG; la sampolo (avara, temperaturo, top-k, top-p) venas
//! en M2.

/// Ora konstanto de SplitMix64.
pub const SPLITMIX_GAMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Semilo por SplitMix64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Semilo {
    stato: u64,
}

impl Semilo {
    /// Kreas semilon kun la donita semo.
    pub const fn nova(semo: u64) -> Self {
        Self { stato: semo }
    }

    /// Montras la nunan internan staton.
    pub const fn stato(&self) -> u64 {
        self.stato
    }

    /// Redonas la sekvan hazardan `u64`.
    pub fn sekva(&mut self) -> u64 {
        self.stato = self.stato.wrapping_add(SPLITMIX_GAMA);
        let mut z = self.stato;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn splitmix_oaraj_valoroj() {
        let mut semilo = Semilo::nova(0);
        assert_eq!(semilo.sekva(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(semilo.sekva(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(semilo.sekva(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn sama_semo_donas_saman_sekvencon() {
        let mut a = Semilo::nova(42);
        let mut b = Semilo::nova(42);
        for _ in 0..8 {
            assert_eq!(a.sekva(), b.sekva());
        }
        assert_ne!(Semilo::nova(42).stato(), Semilo::nova(43).stato());
    }
}
