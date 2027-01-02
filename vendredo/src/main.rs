//! Esperanta komandlinio kaj REPL de Vendredo.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use libvendredo::limoj::MAKSIMUMA_PENSO;
use libvendredo::protokolo::{Ordo, legi_ordono};

const HELPO: &str = "\
Vendredo — la helpanto, kiu pensas kune kun vi.

Uzado:
  vendredo [--helpo] [--versio] [--penso N]
           [--gvidilo kodo|vido|memdecido] [--unufoja \"demando\"]
           [--dosiero <vojo>] [--pezoj <dosiero>]

Flagoj:
  --helpo      montras ĉi tiun helpon
  --versio     montras la version
  --penso N    tuta pensbuĝeto 0–256
  --gvidilo    kodo, vido aŭ memdecido
  --unufoja    respondas unu demandon kaj finiĝas
  --dosiero    traktas komandodosieron
  --pezoj      agordas la vojon al VRD1-pezoj

Komandoj:
  helpo, versio, stato, demandi, kodo, vido, memdecido, penso,
  divido, restarigu, legu, skribu, eliro";

struct Stato {
    penso: u16,
    gvidilo: &'static str,
    divido: Option<(u16, u16)>,
    pezoj: Option<String>,
}

impl Stato {
    fn nova() -> Self {
        Self {
            penso: 24,
            gvidilo: "memdecido",
            divido: None,
            pezoj: None,
        }
    }

    fn restarigu(&mut self) {
        self.penso = 24;
        self.gvidilo = "memdecido";
        self.divido = None;
    }

    fn stato(&self) {
        println!(
            "Stato: penso {} · gvidilo {}{}",
            self.penso,
            self.gvidilo,
            match self.divido {
                Some((k, v)) => format!(" · divido {k}/{v}"),
                None => String::new(),
            }
        );
    }
}

fn teksto_el(bufro: &[u8]) -> String {
    String::from_utf8_lossy(bufro)
        .trim_end_matches('\0')
        .to_string()
}

fn traktu_ordono(linio: &str, stato: &mut Stato) -> bool {
    match legi_ordono(linio.as_bytes()) {
        Ok(Ordo::Helpo) => println!("{HELPO}"),
        Ok(Ordo::Versio) => println!(
            "Vendredo {} (pensbuĝeto 0–{MAKSIMUMA_PENSO})",
            env!("CARGO_PKG_VERSION")
        ),
        Ok(Ordo::Stato) => stato.stato(),
        Ok(Ordo::Eliro) => return false,
        Ok(Ordo::Restarigu) => {
            stato.restarigu();
            println!("Restarigita: penso 24 · gvidilo memdecido");
        }
        Ok(Ordo::Memdecido) => {
            stato.gvidilo = "memdecido";
            stato.divido = None;
            println!("Gvidilo: memdecido");
        }
        Ok(Ordo::Kodo) => {
            stato.gvidilo = "kodo";
            stato.divido = None;
            println!("Gvidilo: kodo");
        }
        Ok(Ordo::Vido) => {
            stato.gvidilo = "vido";
            stato.divido = None;
            println!("Gvidilo: vido");
        }
        Ok(Ordo::Divido(kodo, vido)) => {
            if kodo <= 256 && vido <= 256 {
                stato.gvidilo = "divido";
                stato.divido = Some((kodo, vido));
                println!("Divido: Kodo {kodo} · Vido {vido}");
            } else {
                eprintln!("vendredo: la dividaj valoroj devas esti 0–256.");
            }
        }
        Ok(Ordo::Penso(penso)) => {
            if penso <= MAKSIMUMA_PENSO {
                stato.penso = penso;
                println!("Pensbuĝeto: {penso}");
            } else {
                eprintln!("vendredo: penso devas esti 0–{MAKSIMUMA_PENSO}");
            }
        }
        Ok(Ordo::Demandi(teksto)) => {
            let teksto = teksto_el(&teksto);
            println!("[simulita pezo] {teksto}");
        }
        Ok(Ordo::Legu(vojo)) => {
            let vojo = teksto_el(&vojo);
            if let Err(eraro) = traktu_dosieron(&vojo, stato) {
                eprintln!("vendredo: ne povas legi «{vojo}»: {eraro}");
            }
        }
        Ok(Ordo::Skribu(vojo)) => {
            let vojo = teksto_el(&vojo);
            if let Err(eraro) = std::fs::write(&vojo, b"Vendredo 0.3.0\n") {
                eprintln!("vendredo: ne povas skribi «{vojo}»: {eraro}");
            }
        }
        Err(eraro) => eprintln!("vendredo: {eraro:?}"),
    }
    true
}

fn traktu_dosieron(vojo: &str, stato: &mut Stato) -> io::Result<()> {
    let dosiero = std::fs::File::open(vojo)?;
    let bufro = io::BufReader::new(dosiero);
    for linio in bufro.lines() {
        let linio = linio?;
        if !traktu_ordono(&linio, stato) {
            break;
        }
    }
    Ok(())
}

fn rulu_repl(stato: &mut Stato) -> ExitCode {
    let enigo = io::stdin();
    let eligo = io::stdout();
    let mut enlego = enigo.lock();
    let mut elskribo = eligo.lock();
    loop {
        let _ = write!(elskribo, "> ");
        let _ = elskribo.flush();
        let mut linio = String::new();
        match enlego.read_line(&mut linio) {
            Ok(0) => return ExitCode::SUCCESS,
            Ok(_) => {
                let linio = linio.trim();
                if linio.is_empty() {
                    continue;
                }
                if !traktu_ordono(linio, stato) {
                    return ExitCode::SUCCESS;
                }
            }
            Err(eraro) => {
                eprintln!("vendredo: ne povas legi enigon: {eraro}");
                return ExitCode::from(1);
            }
        }
    }
}

fn main() -> ExitCode {
    let mut argumentoj = env::args().skip(1);
    let mut stato = Stato::nova();
    let mut unufoja: Option<String> = None;
    let mut dosiero: Option<String> = None;

    while let Some(argumento) = argumentoj.next() {
        match argumento.as_str() {
            "--helpo" => {
                println!("{HELPO}");
                return ExitCode::SUCCESS;
            }
            "--versio" => {
                println!(
                    "Vendredo {} (pensbuĝeto 0–{MAKSIMUMA_PENSO})",
                    env!("CARGO_PKG_VERSION")
                );
                return ExitCode::SUCCESS;
            }
            "--penso" => match argumentoj.next() {
                Some(valoro) => match valoro.parse::<u16>() {
                    Ok(penso) if penso <= MAKSIMUMA_PENSO => stato.penso = penso,
                    _ => {
                        eprintln!("vendredo: --penso devas esti 0–{MAKSIMUMA_PENSO}");
                        return ExitCode::from(2);
                    }
                },
                None => {
                    eprintln!("vendredo: --penso bezonas valoron.");
                    return ExitCode::from(2);
                }
            },
            "--gvidilo" => match argumentoj.next().as_deref() {
                Some("kodo") => stato.gvidilo = "kodo",
                Some("vido") => stato.gvidilo = "vido",
                Some("memdecido") => stato.gvidilo = "memdecido",
                _ => {
                    eprintln!("vendredo: --gvidilo devas esti kodo, vido aŭ memdecido.");
                    return ExitCode::from(2);
                }
            },
            "--unufoja" => match argumentoj.next() {
                Some(demando) => unufoja = Some(demando),
                None => {
                    eprintln!("vendredo: --unufoja bezonas demandon.");
                    return ExitCode::from(2);
                }
            },
            "--dosiero" => match argumentoj.next() {
                Some(vojo) => dosiero = Some(vojo),
                None => {
                    eprintln!("vendredo: --dosiero bezonas vojon.");
                    return ExitCode::from(2);
                }
            },
            "--pezoj" => match argumentoj.next() {
                Some(vojo) => stato.pezoj = Some(vojo),
                None => {
                    eprintln!("vendredo: --pezoj bezonas vojon.");
                    return ExitCode::from(2);
                }
            },
            alia => {
                eprintln!("vendredo: nekonata flago «{alia}». Uzu --helpo.");
                return ExitCode::from(2);
            }
        }
    }

    if let Some(vojo) = dosiero {
        match traktu_dosieron(&vojo, &mut stato) {
            Ok(_) => return ExitCode::SUCCESS,
            Err(eraro) => {
                eprintln!("vendredo: ne povas legi «{vojo}»: {eraro}");
                return ExitCode::from(1);
            }
        }
    }
    if let Some(demando) = unufoja {
        let linio = format!("demandi {demando}");
        traktu_ordono(&linio, &mut stato);
        return ExitCode::SUCCESS;
    }
    rulu_repl(&mut stato)
}
