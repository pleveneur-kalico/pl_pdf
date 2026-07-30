# Build helper pour PLpdf (Windows / PowerShell).
#
# Pourquoi ce script existe :
#   - le crate `mupdf` compile MuPDF (C) via MSBuild ; le solution MuPDF
#     cible le Platform Toolset v142 (VS 2019) par défaut, qui n'est pas
#     installé ici. On le force sur le toolset installé (v145 = MSVC 14.50).
#   - `mupdf-sys` utilise bindgen, qui a besoin de libclang.dll. On fournit
#     le dll dans ./tools/libclang/ (à extraire une fois, voir README).
#
# Variables d'environnement requises à chaque build :
#   MUPDF_MSVC_PLATFORM_TOOLSET = v145
#   LIBCLANG_PATH               = <racine PLpdf>/tools/libclang

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$libclang = Join-Path $root "tools\libclang"

if (-not (Test-Path (Join-Path $libclang "libclang.dll"))) {
    Write-Error @"
libclang.dll est absent de '$libclang'.
Étapes (une seule fois) :
  1. Télécharger l'installeur LLVM Windows :
     https://github.com/llvm/llvm-project/releases (LLVM-xx.x.x-win64.exe)
  2. Extraire uniquement bin/libclang.dll avec 7-Zip :
     7z e LLVM-win64.exe bin/libclang.dll -o"$libclang"
"@
    exit 1
}

$env:MUPDF_MSVC_PLATFORM_TOOLSET = "v145"
$env:LIBCLANG_PATH = $libclang

Write-Host "MUPDF_MSVC_PLATFORM_TOOLSET=$($env:MUPDF_MSVC_PLATFORM_TOOLSET)"
Write-Host "LIBCLANG_PATH=$($env:LIBCLANG_PATH)"

if ($args.Count -eq 0) {
    cargo build --release
} else {
    cargo @args
}