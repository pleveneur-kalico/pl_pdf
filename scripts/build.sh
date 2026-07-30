#!/usr/bin/env bash
# Build helper pour PLpdf (bash / Git Bash sous Windows).
#
# Rend la build reproductible en fixant les deux variables d'environnement
# requises par le crate `mupdf` :
#   MUPDF_MSVC_PLATFORM_TOOLSET = v145  (toolset MSVC 14.50 installé)
#   LIBCLANG_PATH               = tools/libclang  (bindgen a besoin de libclang.dll)
#
# Voir README.md (section Build) pour la mise en place initiale de libclang.dll.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export MUPDF_MSVC_PLATFORM_TOOLSET="${MUPDF_MSVC_PLATFORM_TOOLSET:-v145}"
export LIBCLANG_PATH="${LIBCLANG_PATH:-$ROOT/tools/libclang}"

if [ ! -f "$LIBCLANG_PATH/libclang.dll" ]; then
  echo "ERREUR : libclang.dll absent de '$LIBCLANG_PATH'." >&2
  echo "Voir README.md (section Build) pour l'extraire de l'installeur LLVM." >&2
  exit 1
fi

if [ $# -eq 0 ]; then
  cargo build --release
else
  cargo "$@"
fi