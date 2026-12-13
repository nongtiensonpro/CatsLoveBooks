# Runs the same gates as CI. Dot-source dev-env.ps1 first when using the GNU
# toolchain fallback on a machine without MSVC:
#   . .\scripts\dev-env.ps1
#   .\scripts\test.ps1

$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "dev-env.ps1")

cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --workspace
exit $LASTEXITCODE
