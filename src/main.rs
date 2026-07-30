//! PLpdf — point d'entrée CLI.
//!
//! MVP : extraction d'une plage de pages optimisée.
//!
//! Usage :
//!     plpdf --input source.pdf --split <pageDebut> <pageFin> <sortie.pdf>
//!     plpdf -i source.pdf --split <debut> <fin> <sortie.pdf>
//!
//! `pageDebut` et `pageFin` sont 1-indexées et incluses. `sortie.pdf` accepte
//! un chemin complet.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

mod core;
mod errors;

use crate::core as plpdf_core;

#[derive(Parser, Debug)]
#[command(
    name = "PLpdf",
    version,
    about = "PLpdf — outils PDF en ligne de commande (split optimisé)"
)]
struct Cli {
    /// PDF source à lire.
    #[arg(short, long, required = true)]
    input: PathBuf,

    /// Extrait les pages [PAGE_DEBUT ..= PAGE_FIN] vers FICHIER_SORTIE,
    /// en optimisant le résultat (garbage collect + clean + compression).
    /// Les numéros de page sont 1-indexés et inclus.
    #[arg(
        long,
        num_args = 3,
        value_names = ["PAGE_DEBUT", "PAGE_FIN", "FICHIER_SORTIE"],
        required = true
    )]
    split: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.split.len() != 3 {
        eprintln!("--split attend exactement 3 valeurs : <PAGE_DEBUT> <PAGE_FIN> <FICHIER_SORTIE>");
        return ExitCode::from(2);
    }

    let start = match cli.split[0].parse::<u32>() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("PAGE_DEBUT invalide : '{}'", cli.split[0]);
            return ExitCode::from(2);
        }
    };
    let end = match cli.split[1].parse::<u32>() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("PAGE_FIN invalide : '{}'", cli.split[1]);
            return ExitCode::from(2);
        }
    };
    let output = PathBuf::from(&cli.split[2]);

    match plpdf_core::split_pages(&cli.input, start, end, &output) {
        Ok(()) => {
            // Rapport succinct (tailles source vs sortie si possible).
            if let (Ok(si), Ok(so)) = (std::fs::metadata(&cli.input), std::fs::metadata(&output)) {
                eprintln!(
                    "OK : pages {}..{} extraites → {} ({} → {} octets)",
                    start,
                    end,
                    output.display(),
                    si.len(),
                    so.len()
                );
            } else {
                eprintln!("OK : pages {}..{} extraites → {}", start, end, output.display());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ERREUR : {e}");
            ExitCode::FAILURE
        }
    }
}