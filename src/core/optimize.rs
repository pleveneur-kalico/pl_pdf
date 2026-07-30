//! Politique d'optimisation à l'écriture.
//!
//! Équivalent de sejda `OptimizationPolicy.AUTO` (cf. pdfsam
//! `SplitParametersBuilder`) mais appliquée **systématiquement, sans
//! paramétrage possible** (décision Q5).
//!
//! Ce que fait MuPDF à la sauvegarde avec ces options :
//!   - `clean`            : rewrite des objets, supprime les ressources
//!                          (polices, images, XObjects) devenues inutilisées
//!                          après suppression des pages hors plage ;
//!   - `sanitize`         : nettoie les structures PDF non conformes ;
//!   - `garbage_level = 4`: garbage collect maximal des objets orphelins du
//!                          catalogue + compactage de la table xref
//!                          (NB: dans le crate `mupdf`, `garbage` booléen et
//!                          `garbage_level` partagent le même champ, donc
//!                          `set_garbage_level(4)` active et fixe le niveau) ;
//!   - `compress`         : recompression des flux (FlateDecode).
//!
//! API vérifiée contre `mupdf` 0.8.0 (PdfWriteOptions = builder, inner privé).

use mupdf::pdf::PdfWriteOptions;

/// Options d'écriture = optimisation maximale, non modifiable.
pub fn write_options() -> PdfWriteOptions {
    let mut o = PdfWriteOptions::default();
    o.set_clean(true)
        .set_sanitize(true)
        .set_garbage_level(4) // active le garbage collect au niveau max (4)
        .set_compress(true);
    o
}