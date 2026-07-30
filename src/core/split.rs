//! Extraction d'une plage de pages `[debut..fin]` (1-indexée, bornes incluses)
//! vers un PDF de sortie **optimisé**.
//!
//! Approche (inspirée de pdfsam qui, via sejda, supprime les pages hors
//! plage puis laisse l'`OptimizationPolicy` nettoyer les ressources) :
//!   1. ouvrir le PDF source avec MuPDF (`PdfDocument`) ;
//!   2. supprimer les pages situées **après** la plage (0-based `hi0+1..=total0`) ;
//!   3. supprimer les pages situées **avant** la plage (0-based `0..=lo0-1`) ;
//!   4. sauvegarder avec `optimize::write_options()` → garbage collect des
//!      ressources orphelines + clean + recompression.
//!
//! Indexation : l'utilisateur raisonne en pages 1-indexées (page 1 = première
//! page). En interne MuPDF est 0-indexé.
//!
//! Détail API `mupdf` 0.8.0 : `delete_pages` rejette les plages vides, d'où
//! les garde-fous `hi0 < total0` et `lo0 > 0`. On supprime la queue avant la
//! tête pour ne pas décaler les indices des pages conservées.

use std::path::Path;

use mupdf::pdf::PdfDocument;

use crate::core::optimize;
use crate::errors::PlPdfError;

/// Extrait les pages `start..=end` (1-indexées, incluses) de `input`
/// et écrit le résultat optimisé dans `output`.
pub fn split_pages(input: &Path, start: u32, end: u32, output: &Path) -> Result<(), PlPdfError> {
    // --- Validation des bornes ------------------------------------------------
    if start == 0 || end == 0 {
        return Err(PlPdfError::InvalidPageBounds(
            "les numéros de page commencent à 1".to_string(),
        ));
    }
    if start > end {
        return Err(PlPdfError::InvalidPageBounds(format!(
            "page de début ({start}) supérieure à la page de fin ({end})"
        )));
    }
    if !input.exists() {
        return Err(PlPdfError::SourceUnreadable(format!(
            "le fichier '{}' est introuvable",
            input.display()
        )));
    }
    let out_str = output.to_str().ok_or_else(|| {
        PlPdfError::InvalidOutputPath(format!(
            "chemin de sortie non-UTF-8 : '{}'",
            output.display()
        ))
    })?;
    let in_str = input.to_str().ok_or_else(|| {
        PlPdfError::SourceUnreadable(format!(
            "chemin d'entrée non-UTF-8 : '{}'",
            input.display()
        ))
    })?;

    // --- Ouverture du document ------------------------------------------------
    let mut doc = PdfDocument::open(in_str)
        .map_err(|e| PlPdfError::SourceUnreadable(format!("{} : {e}", input.display())))?;

    let total = doc
        .page_count()
        .map_err(|e| PlPdfError::Mupdf(e.to_string()))? as u32;
    if end > total {
        return Err(PlPdfError::PageOutOfRange { asked: end, total });
    }

    // --- Suppression des pages hors plage -------------------------------------
    // Pages à GARDER (0-indexé) : [lo0 ..= hi0]
    let lo0 = (start - 1) as usize;
    let hi0 = (end - 1) as usize;
    let total0 = (total - 1) as usize; // 0-based dernier index

    // (a) queue : pages après la plage. Condition pour éviter une plage vide.
    if hi0 < total0 {
        doc.delete_pages((hi0 + 1)..=total0)
            .map_err(|e| PlPdfError::Mupdf(e.to_string()))?;
    }
    // (b) tête : pages avant la plage. lo0 == 0 <=> start == 1 => rien à faire.
    if lo0 > 0 {
        doc.delete_pages(0..=(lo0 - 1))
            .map_err(|e| PlPdfError::Mupdf(e.to_string()))?;
    }

    // --- Sauvegarde optimisée -------------------------------------------------
    doc.save_with_options(out_str, optimize::write_options())
        .map_err(|e| PlPdfError::Mupdf(e.to_string()))?;

    Ok(())
}