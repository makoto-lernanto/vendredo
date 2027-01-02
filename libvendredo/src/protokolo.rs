//! Esperanta ordonparsero por Vendredo.

use crate::limoj::MAKSIMUMA_ORDONO;

/// Eraro de ordonparsero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrdonEraro {
    /// La eniglinio estas malplena.
    Malplena,
    /// La linio aŭ komando estas tro longa.
    TroLonga,
    /// La komando aŭ ĝia argumento ne estas konata.
    Nekonata,
    /// Entjera argumento ne estas valida.
    NevalidaEntjero,
}

/// Sintakse analizita ordono.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ordo {
    /// Montras helpon.
    Helpo,
    /// Montras version.
    Versio,
    /// Montras staton.
    Stato,
    /// Forlasas la REPL-on.
    Eliro,
    /// Restarigas reĝimon kaj buĝeton.
    Restarigu,
    /// Aŭtomata pensdistribuo.
    Memdecido,
    /// Nur Kodo.
    Kodo,
    /// Nur Vido.
    Vido,
    /// Fiksa divido inter Kodo kaj Vido.
    Divido(u16, u16),
    /// Pensbuĝeto.
    Penso(u16),
    /// Teksta demando.
    Demandi([u8; MAKSIMUMA_ORDONO as usize]),
    /// Legas komandojn el dosiero.
    Legu([u8; MAKSIMUMA_ORDONO as usize]),
    /// Skribas konversacion al dosiero.
    Skribu([u8; MAKSIMUMA_ORDONO as usize]),
}

fn komanda_peco(linio: &[u8]) -> (&[u8], &[u8]) {
    match linio.iter().position(|b| matches!(b, b' ' | b'\t')) {
        Some(p) => {
            let argumento = linio[p..]
                .iter()
                .position(|b| !matches!(b, b' ' | b'\t'))
                .map_or(&linio[linio.len()..], |q| &linio[p + q..]);
            (&linio[..p], argumento)
        }
        None => (linio, &linio[linio.len()..]),
    }
}

fn kopiu_tekston(linio: &[u8]) -> Option<[u8; MAKSIMUMA_ORDONO as usize]> {
    if linio.is_empty() || linio.len() > MAKSIMUMA_ORDONO as usize {
        return None;
    }
    let mut eligo = [0u8; MAKSIMUMA_ORDONO as usize];
    eligo[..linio.len()].copy_from_slice(linio);
    Some(eligo)
}

fn entjero_peco(longo: &[u8]) -> Option<u16> {
    if longo.is_empty() {
        return None;
    }
    let mut valoro: u32 = 0;
    for b in longo {
        if !b.is_ascii_digit() {
            return None;
        }
        valoro = valoro.checked_mul(10)?.checked_add(u32::from(*b - b'0'))?;
    }
    u16::try_from(valoro).ok()
}

fn du_entjeroj(argumento: &[u8]) -> Option<(u16, u16)> {
    let unua = argumento.iter().position(|b| matches!(b, b' ' | b'\t'))?;
    let rest = argumento[unua..]
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t'))
        .map(|q| &argumento[unua + q..])?;
    let dua = rest
        .iter()
        .position(|b| matches!(b, b' ' | b'\t'))
        .unwrap_or(rest.len());
    let kodo = entjero_peco(&argumento[..unua])?;
    let vido = entjero_peco(&rest[..dua])?;
    Some((kodo, vido))
}

/// Analizas arbitran bajtlinion sen paniko.
pub fn legi_ordono(linio: &[u8]) -> Result<Ordo, OrdonEraro> {
    if linio.is_empty() {
        return Err(OrdonEraro::Malplena);
    }
    if linio.len() > MAKSIMUMA_ORDONO as usize {
        return Err(OrdonEraro::TroLonga);
    }
    let (komando, argumento) = komanda_peco(linio);
    match komando {
        b"helpo" if argumento.is_empty() => Ok(Ordo::Helpo),
        b"versio" if argumento.is_empty() => Ok(Ordo::Versio),
        b"stato" if argumento.is_empty() => Ok(Ordo::Stato),
        b"eliro" if argumento.is_empty() => Ok(Ordo::Eliro),
        b"restarigu" if argumento.is_empty() => Ok(Ordo::Restarigu),
        b"memdecido" if argumento.is_empty() => Ok(Ordo::Memdecido),
        b"kodo" if argumento.is_empty() => Ok(Ordo::Kodo),
        b"vido" if argumento.is_empty() => Ok(Ordo::Vido),
        b"penso" => {
            let valoro = match argumento {
                b"malalta" => 8,
                b"meza" => 24,
                b"alta" => 64,
                b"maksimuma" => 128,
                alia => entjero_peco(alia).ok_or(OrdonEraro::NevalidaEntjero)?,
            };
            if valoro <= 256 {
                Ok(Ordo::Penso(valoro))
            } else {
                Err(OrdonEraro::NevalidaEntjero)
            }
        }
        b"divido" => {
            let (kodo, vido) = du_entjeroj(argumento).ok_or(OrdonEraro::NevalidaEntjero)?;
            if kodo <= 256 && vido <= 256 {
                Ok(Ordo::Divido(kodo, vido))
            } else {
                Err(OrdonEraro::NevalidaEntjero)
            }
        }
        b"demandi" => Ok(Ordo::Demandi(
            kopiu_tekston(argumento).ok_or(OrdonEraro::TroLonga)?,
        )),
        b"legu" => Ok(Ordo::Legu(
            kopiu_tekston(argumento).ok_or(OrdonEraro::TroLonga)?,
        )),
        b"skribu" => Ok(Ordo::Skribu(
            kopiu_tekston(argumento).ok_or(OrdonEraro::TroLonga)?,
        )),
        _ => Ok(Ordo::Demandi(
            kopiu_tekston(linio).ok_or(OrdonEraro::TroLonga)?,
        )),
    }
}

#[cfg(test)]
mod testoj {
    use super::*;

    #[test]
    fn bazaj_ordono() {
        assert_eq!(legi_ordono(b"helpo"), Ok(Ordo::Helpo));
        assert_eq!(legi_ordono(b"penso alta"), Ok(Ordo::Penso(64)));
        assert_eq!(legi_ordono(b"divido 16 32"), Ok(Ordo::Divido(16, 32)));
        assert_eq!(
            legi_ordono(b"Skribu ion"),
            Ok(Ordo::Demandi(kopiu_tekston(b"Skribu ion").unwrap()))
        );
    }

    #[test]
    fn malvalida_bufro() {
        assert_eq!(legi_ordono(b""), Err(OrdonEraro::Malplena));
        assert_eq!(
            legi_ordono(&[b'x'; MAKSIMUMA_ORDONO as usize + 1]),
            Err(OrdonEraro::TroLonga)
        );
    }
}
