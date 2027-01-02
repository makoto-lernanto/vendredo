//! VRD1-peza dosierformato.

use crate::eraro::{Eraro, Rezulto};
use crate::transformilo::Agordo;

/// Unuaĵoj de VRD1.
pub const MAGIO_VRD1: [u8; 4] = *b"VRD1";
/// Nuna VRD1-versio.
pub const VRD1_VERSIO: u16 = 1;
/// ETA-endianeca indikilo en dosierkapo.
pub const ETENDIANEC0: u16 = 1;
/// Kodo por int8-kvantigo.
pub const KVANTIGO_INT8: u16 = 8;
/// Longo de la fiksita dosierkapo.
pub const KAPO_LONGO: usize = 32;
/// Longo de unu sekciopriskaĵo.
pub const SEKCI0_LONGO: usize = 16;
/// Nombro de pezaj sekcioj en VRD1 M3.
pub const SEKCI0_NOMBRO: usize = 11;

/// Priskribo de VRD1-sekcio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sekcio {
    /// Sekcia tipo.
    pub tipo: u16,
    /// Bajta pozicio en la dosiero.
    pub pozicio: u32,
    /// Longo en bajtoj.
    pub longo: u32,
    /// Q16.16-skalo de la sekcio.
    pub skalo: i32,
}

/// Valida kapo de VRD1-peza dosiero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kapo {
    /// Versio.
    pub versio: u16,
    /// Transformila agordo.
    pub agordo: Agordo,
    /// Kvantiga precizeco.
    pub kvantigo: u16,
    /// En bufron skribenda sekcioro.
    pub sekcioj: u16,
    /// Longo de la pezaj datumoj.
    pub datumlongo: u32,
}

fn legu_u16(bufro: &[u8], pozicio: usize) -> Rezulto<u16> {
    let b = bufro
        .get(pozicio..pozicio + 2)
        .ok_or(Eraro::MalvalidaPesdosiero)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn legu_u32(bufro: &[u8], pozicio: usize) -> Rezulto<u32> {
    let b = bufro
        .get(pozicio..pozicio + 4)
        .ok_or(Eraro::MalvalidaPesdosiero)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn metu_u16(bufro: &mut [u8], pozicio: usize, valoro: u16) -> Rezulto<()> {
    let b = bufro
        .get_mut(pozicio..pozicio + 2)
        .ok_or(Eraro::MalvalidaPesdosiero)?;
    b.copy_from_slice(&valoro.to_le_bytes());
    Ok(())
}

fn metu_u32(bufro: &mut [u8], pozicio: usize, valoro: u32) -> Rezulto<()> {
    let b = bufro
        .get_mut(pozicio..pozicio + 4)
        .ok_or(Eraro::MalvalidaPesdosiero)?;
    b.copy_from_slice(&valoro.to_le_bytes());
    Ok(())
}

/// Kalkulas determinisman kontrolsumon kiel sumon de ĉiuj bajtoj mod `2^32`.
pub fn kontrolsumo(bufro: &[u8]) -> u32 {
    let mut sumo: u32 = 0;
    for bajto in bufro {
        sumo = sumo.wrapping_add(u32::from(*bajto));
    }
    sumo
}

impl Kapo {
    /// Legas kaj validigas VRD1-kapon.
    pub fn legi(bufro: &[u8]) -> Rezulto<Self> {
        if bufro.len() < KAPO_LONGO {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        if bufro.get(0..4) != Some(MAGIO_VRD1.as_slice()) {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        let versio = legu_u16(bufro, 4)?;
        if versio != VRD1_VERSIO {
            return Err(Eraro::NesubtenataPesversio);
        }
        if legu_u16(bufro, 6)? != ETENDIANEC0 {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        let agordo = Agordo::nova(
            usize::from(legu_u16(bufro, 8)?),
            usize::from(legu_u16(bufro, 10)?),
            usize::from(legu_u16(bufro, 12)?),
            usize::from(legu_u16(bufro, 14)?),
            usize::from(legu_u16(bufro, 16)?),
            usize::from(legu_u16(bufro, 18)?),
        );
        agordo.validigi()?;
        let kvantigo = legu_u16(bufro, 20)?;
        if kvantigo != KVANTIGO_INT8 {
            return Err(Eraro::NesubtenataPesversio);
        }
        let sekcioj = legu_u16(bufro, 22)?;
        if usize::from(sekcioj) != SEKCI0_NOMBRO {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        let datumlongo = legu_u32(bufro, 24)?;
        Ok(Self {
            versio,
            agordo,
            kvantigo,
            sekcioj,
            datumlongo,
        })
    }

    /// Skribas la kapon en kelkan bufron.
    pub fn skribi(&self, bufro: &mut [u8]) -> Rezulto<()> {
        if bufro.len() < KAPO_LONGO {
            return Err(Eraro::NesuficaBufro);
        }
        bufro
            .get_mut(0..4)
            .ok_or(Eraro::MalvalidaPesdosiero)?
            .copy_from_slice(&MAGIO_VRD1);
        metu_u16(bufro, 4, self.versio)?;
        metu_u16(bufro, 6, ETENDIANEC0)?;
        metu_u16(
            bufro,
            8,
            self.agordo
                .tavoloj
                .try_into()
                .map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(
            bufro,
            10,
            self.agordo
                .d_modelo
                .try_into()
                .map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(
            bufro,
            12,
            self.agordo
                .kapoj
                .try_into()
                .map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(
            bufro,
            14,
            self.agordo.d_ff.try_into().map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(
            bufro,
            16,
            self.agordo
                .vortaro
                .try_into()
                .map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(
            bufro,
            18,
            self.agordo
                .kunteksto
                .try_into()
                .map_err(|_| Eraro::TroaValoro)?,
        )?;
        metu_u16(bufro, 20, self.kvantigo)?;
        metu_u16(bufro, 22, self.sekcioj)?;
        metu_u32(bufro, 24, self.datumlongo)?;
        metu_u32(bufro, 28, 0)?;
        Ok(())
    }

    /// Kreas kapon por valida agordo.
    pub fn nova(agordo: Agordo, datumlongo: u32) -> Rezulto<Self> {
        agordo.validigi()?;
        Ok(Self {
            versio: VRD1_VERSIO,
            agordo,
            kvantigo: KVANTIGO_INT8,
            sekcioj: SEKCI0_NOMBRO as u16,
            datumlongo,
        })
    }
}

impl Sekcio {
    /// Legas unu sekciopriskaĵon el la sekcioro de dosiero.
    pub fn legi(bufro: &[u8], indekso: usize) -> Rezulto<Self> {
        if indekso >= SEKCI0_NOMBRO {
            return Err(Eraro::TroaValoro);
        }
        let pozicio = KAPO_LONGO
            .checked_add(indekso * SEKCI0_LONGO)
            .ok_or(Eraro::TroaValoro)?;
        let fino = pozicio.checked_add(SEKCI0_LONGO).ok_or(Eraro::TroaValoro)?;
        if fino > bufro.len() {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        Ok(Self {
            tipo: legu_u16(bufro, pozicio)?,
            pozicio: legu_u32(bufro, pozicio + 2)?,
            longo: legu_u32(bufro, pozicio + 6)?,
            skalo: legu_u32(bufro, pozicio + 10)? as i32,
        })
    }

    /// Skribas unu sekciopriskaĵon en la sekcioron.
    pub fn skribi(&self, bufro: &mut [u8], indekso: usize) -> Rezulto<()> {
        if indekso >= SEKCI0_NOMBRO {
            return Err(Eraro::TroaValoro);
        }
        let pozicio = KAPO_LONGO
            .checked_add(indekso * SEKCI0_LONGO)
            .ok_or(Eraro::TroaValoro)?;
        let fino = pozicio.checked_add(SEKCI0_LONGO).ok_or(Eraro::TroaValoro)?;
        if fino > bufro.len() {
            return Err(Eraro::NesuficaBufro);
        }
        metu_u16(bufro, pozicio, self.tipo)?;
        metu_u32(bufro, pozicio + 2, self.pozicio)?;
        metu_u32(bufro, pozicio + 6, self.longo)?;
        metu_u32(bufro, pozicio + 10, self.skalo as u32)?;
        Ok(())
    }
}

/// Kontrolas, ke sekcioj estas tute ene de la bufron kaj ne kovras unu la alian.
pub fn validigi_sekciojn(bufro_longo: usize, sekcioj: &[Sekcio]) -> Rezulto<()> {
    let mut antaŭa_fino = KAPO_LONGO;
    for sekcio in sekcioj {
        let pozicio = usize::try_from(sekcio.pozicio).map_err(|_| Eraro::TroaValoro)?;
        let longo = usize::try_from(sekcio.longo).map_err(|_| Eraro::TroaValoro)?;
        let fino = pozicio.checked_add(longo).ok_or(Eraro::TroaValoro)?;
        if pozicio < antaŭa_fino || fino > bufro_longo {
            return Err(Eraro::MalvalidaPesdosiero);
        }
        antaŭa_fino = fino;
    }
    Ok(())
}

/// Validigas la finan kontrolsumon de la dosiero.
pub fn validigi_kontrolsumon(bufro: &[u8]) -> Rezulto<()> {
    if bufro.len() < 4 {
        return Err(Eraro::MalvalidaPesdosiero);
    }
    let atendata = legu_u32(bufro, bufro.len() - 4)?;
    let korpo = bufro
        .get(0..bufro.len() - 4)
        .ok_or(Eraro::MalvalidaPesdosiero)?;
    if kontrolsumo(korpo) == atendata {
        Ok(())
    } else {
        Err(Eraro::MalkongruaKontrolsumo)
    }
}

#[cfg(test)]
mod testoj {
    use super::*;
    use crate::kodo;

    #[test]
    fn kapa_rondiro_kaj_vrd1() {
        let agordo = kodo::agordo();
        let kapo = Kapo::nova(agordo, 1234).unwrap();
        let mut bufro = [0u8; KAPO_LONGO];
        kapo.skribi(&mut bufro).unwrap();
        assert_eq!(&bufro[0..4], &MAGIO_VRD1);
        assert_eq!(Kapo::legi(&bufro), Ok(kapo));
    }

    #[test]
    fn sekcio_validigita() {
        let sekcioj = [
            Sekcio {
                tipo: 1,
                pozicio: 208,
                longo: 16,
                skalo: 65536,
            },
            Sekcio {
                tipo: 2,
                pozicio: 224,
                longo: 16,
                skalo: 65536,
            },
        ];
        assert_eq!(validigi_sekciojn(240, &sekcioj), Ok(()));
        assert!(validigi_sekciojn(223, &sekcioj).is_err());
    }

    #[test]
    fn kontrolsumo_estas_determinisma() {
        let b = [1u8, 2, 3, 4];
        assert_eq!(kontrolsumo(&b), 10);
        let mut dosiero = [0u8; 8];
        dosiero[..4].copy_from_slice(&b);
        dosiero[4..8].copy_from_slice(&kontrolsumo(&b).to_le_bytes());
        assert_eq!(validigi_kontrolsumon(&dosiero), Ok(()));
        dosiero[4] ^= 1;
        assert_eq!(
            validigi_kontrolsumon(&dosiero),
            Err(Eraro::MalkongruaKontrolsumo)
        );
    }
}
