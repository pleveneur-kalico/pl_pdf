<div align="center">

# PLpdf

**Outils PDF en ligne de commande — rapides, optimisés, composables.**

[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.74+-orange.svg)](https://www.rust-lang.org)
[![Build Status](https://img.shields.io/badge/build-Windows%20MSVC-0078D4?logo=windows)](https://github.com/pleveneur-kalico/pl_pdf/actions)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)

**PLpdf** est une suite d'outils PDF en ligne de commande écrite en **Rust**,
reposant sur **MuPDF** (via le crate `mupdf`). Le projet est conçu pour être
**composable** (un outil = une tâche, à la manière des commandes Unix) et
**optimisé systématiquement** (garbage collect, nettoyage, recompression).

</div>

---

## ✨ Fonctionnalités

- **`--split`** — Extraire une plage de pages `[début ..= fin]` (1-indexée, inclusive)
  d'un PDF source vers un PDF de sortie.
- **Optimisation systématique** — Chaque PDF produit est automatiquement optimisé :
  nettoyage des ressources orphelines, garbage collect maximal, recompression des flux.
- **Composable** — Une invocation = un fragment. Idéal pour les scripts et pipelines.
- **Rapide** — MuPDF en backend, Rust en frontend. Pas de JVM, pas de overhead.

### Roadmap (à venir)

- [ ] Modes de split automatiques (toutes les N pages, par signets, etc.)
- [ ] Fusion (`merge`) de plusieurs PDFs
- [ ] Extraction de pages (`extract`)
- [ ] Rotation de pages (`rotate`)
- [ ] Mode batch (plusieurs PDFs, même règle)
- [ ] Rapport détaillé de gain de taille

---

## 🚀 Installation

### Depuis les sources (recommandé)

```bash
# Cloner le dépôt
git clone https://github.com/pleveneur-kalico/pl_pdf.git
cd PLpdf

# Compiler (voir § Build pour les pré-requis)
./scripts/build.sh

# Le binaire se trouve dans target/release/plpdf.exe
```

### Avec Cargo (quand le crate sera publié)

```bash
cargo install plpdf
```

### Pré-requis

- **Rust** (toolchain stable, cible `x86_64-pc-windows-msvc`) — [rustup.rs](https://rustup.rs)
- **Visual Studio 2022+** avec le workload *Desktop development with C++*
  (fournit `cl.exe`, `link.exe`, MSBuild et le Windows SDK)
- **libclang.dll** pour `bindgen` (voir [Build](#-build))

> ⚠️ Actuellement, PLpdf est développé et testé **uniquement sous Windows (MSVC)**.
> Le support Linux/macOS est envisagé (le crate `mupdf` les supporte).

---

## 📖 Utilisation

### Extraire une plage de pages

```bash
plpdf --input source.pdf --split <PAGE_DEBUT> <PAGE_FIN> <FICHIER_SORTIE>
plpdf -i source.pdf --split <début> <fin> <sortie.pdf>
```

Les numéros de page sont **1-indexés** et **inclus**.

#### Exemples

```bash
# Extraire les pages 12 à 47
plpdf -i grand.pdf --split 12 47 chapitre2.pdf

# Extraire la première page uniquement
plpdf -i rapport.pdf --split 1 1 couverture.pdf

# Chemin complet de sortie
plpdf -i these.pdf --split 50 100 ./extraits/partie2.pdf
```

### Usage en pipeline (composable)

```bash
# Découper un PDF en 3 fragments (3 appels)
plpdf -i source.pdf --split 1 10 frag1.pdf
plpdf -i source.pdf --split 11 20 frag2.pdf
plpdf -i source.pdf --split 21 30 frag3.pdf
```

### Codes de sortie

| Code | Signification |
|------|---------------|
| `0`  | Succès        |
| `1`  | Erreur métier (fichier introuvable, page hors limite, etc.) |
| `2`  | Erreur d'usage CLI (arguments invalides) |

---

## 🔧 Build

### Variables d'environnement

Le crate `mupdf` nécessite deux variables sous Windows :

| Variable | Valeur | Raison |
|---|---|---|
| `MUPDF_MSVC_PLATFORM_TOOLSET` | `v145` | Force le toolset MSVC (adapter selon votre version : `v143`, `v145`…) |
| `LIBCLANG_PATH` | `<racine PLpdf>/tools/libclang` | Pour `bindgen` (utilisé par `mupdf-sys`) |

### Compiler

```bash
# Git Bash / bash (recommendé)
./scripts/build.sh                 # cargo build --release
./scripts/build.sh run -- -i ...   # cargo run -- ...

# PowerShell
./scripts/build.ps1

# À la main
export MUPDF_MSVC_PLATFORM_TOOLSET=v145
export LIBCLANG_PATH="$PWD/tools/libclang"
cargo build --release
```

> **Première build** : compile MuPDF en C (plusieurs minutes). Les builds
> suivantes sont incrémentales.

### Obtenir libclang.dll

```bash
# Télécharger l'installeur LLVM Windows :
# https://github.com/llvm/llvm-project/releases (LLVM-xx.x.x-win64.exe)
# Extraire uniquement bin/libclang.dll :
mkdir -p tools/libclang
"C:/Program Files/7-Zip/7z.exe" e LLVM-xx.x.x-win64.exe bin/libclang.dll -otools/libclang
```

---

## 🏗️ Architecture

```
PLpdf/
├── Cargo.toml              # Package Rust + [patch.crates-io] pour mupdf
├── LICENSE                 # AGPL-3.0
├── README.md
├── scripts/
│   ├── build.sh            # Script de build (bash)
│   └── build.ps1          # Script de build (PowerShell)
├── vendor/mupdf/           # Copie locale patchée du crate mupdf 0.8.0
└── src/
    ├── main.rs             # CLI (clap derive) + orchestration
    ├── errors.rs           # Type d'erreur structuré PlPdfError
    └── core/               # Cœur métier (indépendant de la CLI)
        ├── mod.rs          # Point d'entrée du module core
        ├── split.rs        # Extraction d'une plage [début..=fin]
        └── optimize.rs     # Options d'écriture (clean + garbage=4 + compress)
```

Le cœur métier (`core/`) est volontairement isolé de la CLI, à la manière dont
pdfsam sépare `pdfsam-core`/sejda de l'UI. Cette séparation permet de
réutiliser la logique pour de futurs outils ou une éventuelle interface.

---

## ⚙️ Optimisation

Chaque PDF produit par PLpdf est automatiquement optimisé via MuPDF :

| Option | Effet |
|---|---|
| **`clean`** | Réécriture du PDF, suppression des ressources orphelines (polices, images, XObjects) |
| **`sanitize`** | Nettoyage des structures PDF non conformes |
| **`garbage_level = 4`** | Garbage collect maximal des objets orphelins + compactage de la table xref |
| **`compress`** | Recompression des flux (FlateDecode) |

Cette optimisation est **systématique et non paramétrable** (équivalent de
`OptimizationPolicy.AUTO` de sejda/pdfsam).

---

## 🧪 Tester

Des PDFs de test sont disponibles dans le dépôt de référence :

```bash
# Depuis la racine du projet
ls ../pdfsam-master/pdfsam-service/src/test/resources/*.pdf

# Exemple
./target/release/plpdf.exe -i ../pdfsam-master/pdfsam-service/src/test/resources/test_outline.pdf --split 2 3 out.pdf
```

---

## 🤝 Contribuer

Les contributions sont les bienvenues ! Voici comment contribuer :

1. **Lire** [`AGENTS.md`](AGENTS.md) et [`reflexion.md`](../reflexion.md) pour
   comprendre le contexte et les décisions de conception.
2. **Ouvrir une issue** pour discuter des changements envisagés.
3. **Soumettre une Pull Request** avec une description claire.

### Règles

- Ne jamais modifier le dossier `pdfsam-master/` (code source de référence).
- Toute nouvelle fonctionnalité suit la séparation `core/` ↔ CLI.
- Les erreurs utilisent `PlPdfError` (pas de `anyhow` dans le core).
- L'optimisation est systématique : toute écriture PDF passe par
  `core::optimize::write_options()`.

---

## 📜 Licence

Copyright © 2025 PLpdf authors.

Ce programme est un logiciel libre : vous pouvez le redistribuer et/ou le
modifier selon les termes de la **GNU Affero General Public License** version 3
telle que publiée par la Free Software Foundation.

Voir le fichier [`LICENSE`](LICENSE) pour le texte complet de la licence.

---

## 🙏 Remerciements

- [**pdfsam**](https://github.com/torakiki/pdfsam) — pour l'inspiration
  conceptuelle (modes de split, politique d'optimisation, suppression des
  signets pointant vers des pages absentes). PLpdf n'utilise aucun code de
  pdfsam.
- [**MuPDF**](https://mupdf.com) — le moteur PDF performant qui rend tout
  cela possible.
- [**mupdf crate**](https://crates.io/crates/mupdf) — les bindings Rust
  pour MuPDF.
