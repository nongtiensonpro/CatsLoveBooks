# Dot-source this file to prepare a local Rust build on Windows:
#   . .\scripts\dev-env.ps1
#
# CI and release builds use MSVC. This script is only for developer machines
# that do not have Visual Studio Build Tools installed. It expects the portable
# WinLibs toolchain in .tools\winlibs (see CONTRIBUTING.md).

$repoRoot = Split-Path -Parent $PSScriptRoot
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$winlibsBin = Join-Path $repoRoot ".tools\winlibs\mingw64\bin"

if (Test-Path $winlibsBin) {
    $env:Path = "$winlibsBin;$env:Path"
    $env:CC = "gcc"
    $env:CXX = "g++"
    $env:AR = "ar"
}

if (Test-Path $cargoBin) {
    $env:Path = "$cargoBin;$env:Path"
}

Write-Output "Rust dev environment ready (GNU host: $(Test-Path $winlibsBin))"
