//! Cœur métier de PLpdf, indépendant de l'interface (CLI).
//!
//! Séparation voulue (à la pdfsam qui isole `pdfsam-core`/sejda de l'UI) :
//! tout le code qui manipule les PDF vit ici et reste réutilisable pour
//! une future UI ou d'autres outils (merge, extract, rotate...).

pub mod optimize;
pub mod split;

pub use split::split_pages;