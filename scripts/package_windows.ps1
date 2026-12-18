# Builds the Windows x64 installer (NSIS setup .exe) and portable .exe.
# Requires: Windows, Rust (MSVC toolchain via rustup), Node.js 20+.
# Usage (PowerShell):  .\scripts\package_windows.ps1
$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
Set-Location $Root

# Link the C runtime statically so ofm-bridge.exe runs on PCs without the
# Visual C++ Redistributable installed.
$env:RUSTFLAGS = "$env:RUSTFLAGS -C target-feature=+crt-static".Trim()

Write-Host 'Building Rust simulation engine (release)...'
cargo build --release -p ofm-bridge
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

Write-Host 'Building Windows installer and portable app (x64)...'
Set-Location (Join-Path $Root 'app')
if (-not (Test-Path node_modules)) {
  npm ci
  if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }
}
npm run dist:win
if ($LASTEXITCODE -ne 0) { throw 'electron-builder failed' }

Write-Host 'Done! Windows apps created at:'
Get-ChildItem (Join-Path $Root 'app\release\*.exe') | Format-Table Name, Length
