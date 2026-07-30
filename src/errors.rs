//! PLpdf — erreurs applicatives.
//!
//! Type d'erreur structuré pour distinguer les cas métier (bornes invalides,
//! PDF illisible...) des erreurs basses de la bibliothèque MuPDF.

use std::fmt;
use std::io;

/// Erreur renvoyée par les opérations PLpdf.
#[derive(Debug)]
pub enum PlPdfError {
    /// Une borne de page est invalide (0, début > fin, etc.).
    InvalidPageBounds(String),
    /// La page de fin dépasse le nombre de pages du document.
    PageOutOfRange { asked: u32, total: u32 },
    /// Le fichier d'entrée n'existe pas ou n'est pas un PDF lisible.
    SourceUnreadable(String),
    /// Le chemin de sortie est invalide (non-UTF-8, etc.).
    InvalidOutputPath(String),
    /// Erreur retournée par MuPDF (ouverture, suppression de page, sauvegarde).
    Mupdf(String),
    /// Erreur d'E/S fichier.
    Io(io::Error),
}

impl fmt::Display for PlPdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlPdfError::InvalidPageBounds(msg) => {
                write!(f, "bornes de pages invalides : {msg}")
            }
            PlPdfError::PageOutOfRange { asked, total } => {
                write!(
                    f,
                    "la page de fin ({asked}) dépasse le nombre de pages du document ({total})"
                )
            }
            PlPdfError::SourceUnreadable(msg) => {
                write!(f, "PDF source illisible : {msg}")
            }
            PlPdfError::InvalidOutputPath(msg) => {
                write!(f, "chemin de sortie invalide : {msg}")
            }
            PlPdfError::Mupdf(msg) => write!(f, "erreur MuPDF : {msg}"),
            PlPdfError::Io(e) => write!(f, "erreur d'E/S : {e}"),
        }
    }
}

impl std::error::Error for PlPdfError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PlPdfError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for PlPdfError {
    fn from(e: io::Error) -> Self {
        PlPdfError::Io(e)
    }
}