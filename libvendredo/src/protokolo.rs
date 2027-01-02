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

/// Sintakse analizita ordono, kies tekstaj argumentoj pruntas la enigon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ordo<'a> {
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
    Demandi(&'a [u8]),
    /// Legas komandojn el dosiero.
    Legu(&'a [u8]),
    /// Skribas konversacion al dosiero.
    Skribu(&'a [u8]),
}

fn komanda_peco(linio: &[u8]) -> (&[u8], &[u8]) {
    let mut fino = 0;
    while let Some(bajto) = linio.get(fino) {
        if matches!(bajto, b' ' | b'\t') {
            break;
        }
        fino += 1;
    }
    let komando = linio.get(..fino).unwrap_or(&[]);
    let mut komenco = fino;
    while let Some(bajto) = linio.get(komenco) {
        if !matches!(bajto, b' ' | b'\t') {
            break;
        }
        komenco += 1;
    }
    let argumento = linio.get(komenco..).unwrap_or(&[]);
    (komando, argumento)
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

fn argumento_teksta(argumento: &[u8]) -> Result<&[u8], OrdonEraro> {
    if argumento.is_empty() {
        Err(OrdonEraro::Malplena)
    } else {
        Ok(argumento)
    }
}

fn du_entjeroj(argumento: &[u8]) -> Option<(u16, u16)> {
    let mut disigilo = 0;
    while let Some(bajto) = argumento.get(disigilo) {
        if matches!(bajto, b' ' | b'\t') {
            break;
        }
        disigilo += 1;
    }
    if disigilo == argumento.len() {
        return None;
    }
    let kodo = entjero_peco(argumento.get(..disigilo)?)?;
    let mut komenco = disigilo;
    while let Some(bajto) = argumento.get(komenco) {
        if !matches!(bajto, b' ' | b'\t') {
            break;
        }
        komenco += 1;
    }
    let mut fino = komenco;
    while let Some(bajto) = argumento.get(fino) {
        if matches!(bajto, b' ' | b'\t') {
            break;
        }
        fino += 1;
    }
    let vido = entjero_peco(argumento.get(komenco..fino)?)?;
    while let Some(bajto) = argumento.get(fino) {
        if !matches!(bajto, b' ' | b'\t') {
            return None;
        }
        fino += 1;
    }
    Some((kodo, vido))
}

/// Analizas arbitran bajtlinion sen paniko.
pub fn legi_ordono(linio: &[u8]) -> Result<Ordo<'_>, OrdonEraro> {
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
        b"demandi" => Ok(Ordo::Demandi(argumento_teksta(argumento)?)),
        b"legu" => Ok(Ordo::Legu(argumento_teksta(argumento)?)),
        b"skribu" => Ok(Ordo::Skribu(argumento_teksta(argumento)?)),
        _ => Ok(Ordo::Demandi(linio)),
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
        assert_eq!(legi_ordono(b"divido\t16\t32  "), Ok(Ordo::Divido(16, 32)));
        assert_eq!(
            legi_ordono(b"divido 16 32 kroma"),
            Err(OrdonEraro::NevalidaEntjero)
        );
        assert_eq!(legi_ordono(b"Skribu ion"), Ok(Ordo::Demandi(b"Skribu ion")));
        assert_eq!(legi_ordono(b"demandi ion"), Ok(Ordo::Demandi(b"ion")));
        assert_eq!(legi_ordono(b"demandi"), Err(OrdonEraro::Malplena));
        assert_eq!(legi_ordono(b"legu "), Err(OrdonEraro::Malplena));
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
