//! La komandlinio de Vendredo.
//!
//! En M0 ĝi nur respondas al `--helpo` kaj `--versio`; la REPL kaj la
//! ceteraj Esperantaj komandoj venas en M3–M4.

use std::env;
use std::process::ExitCode;

use libvendredo::limoj::MAKSIMUMA_PENSO;

const HELPO: &str = "\
Vendredo — la helpanto, kiu pensas kune kun vi.

Uzado:
  vendredo [--helpo] [--versio]

Flagoj:
  --helpo    montras ĉi tiun helpon
  --versio   montras la version

La ceteraj komandoj (demandi, kodo, vido, memdecido, penso, divido,
stato, restarigu, legu, skribu, eliro) venas en M3–M4.";

fn main() -> ExitCode {
    let mut argumentoj = env::args().skip(1);
    match argumentoj.next().as_deref() {
        None | Some("--helpo") => {
            println!("{HELPO}");
            ExitCode::SUCCESS
        }
        Some("--versio") => {
            println!(
                "Vendredo {} (pensbuĝeto 0–{MAKSIMUMA_PENSO})",
                env!("CARGO_PKG_VERSION")
            );
            ExitCode::SUCCESS
        }
        Some(alia) => {
            eprintln!("vendredo: nekonata flago «{alia}». Uzu --helpo.");
            ExitCode::from(2)
        }
    }
}
