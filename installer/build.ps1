# Builds dist\UI_Builder.exe and dist\UI_Builder_Setup_<version>.exe (requires NSIS 3)
# Usage: powershell -ExecutionPolicy Bypass -File installer\build.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe", "$env:ProgramFiles\NSIS\makensis.exe" |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $nsis) { throw 'NSIS was not found. Install it from https://nsis.sourceforge.io/' }
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE) { throw 'cargo build failed' }
    New-Item -ItemType Directory -Force dist | Out-Null
    Copy-Item target\release\UI_Builder.exe dist\ -Force
    & $nsis /V2 /WX "/DVERSION=$version" installer\setup.nsi
    if ($LASTEXITCODE) { throw 'makensis failed' }
} finally { Pop-Location }
Get-Item "$root\dist\UI_Builder.exe", "$root\dist\UI_Builder_Setup_$version.exe" | Select-Object Name, Length
