# Builds the server-only Horizon from this repository and installs horizon-server,
# horizon-engine and horizon-prepare into $Prefix\bin (default %LOCALAPPDATA%\HorizonServer).
# Needs Rust 1.95+ (https://rustup.rs). See docs/hosting.md for the server itself.
param([string]$Prefix = "$env:LOCALAPPDATA\HorizonServer")
$ErrorActionPreference = 'Stop'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'install: Rust (cargo) is needed: https://rustup.rs'
}
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $here
cargo build --release -p horizon-server -p horizon-game --no-default-features --bin horizon-client
cargo build --release -p horizon-prepare
$bin = Join-Path $Prefix 'bin'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item 'target\release\horizon-server.exe' $bin -Force
Copy-Item 'target\release\horizon-client.exe' (Join-Path $bin 'horizon-engine.exe') -Force
Copy-Item 'target\release\horizon-prepare.exe' $bin -Force
Write-Host "Installed into ${bin}: horizon-server, horizon-engine, horizon-prepare"
Write-Host 'Next: prepare the game files (docs/hosting.md), then: horizon-server init && horizon-server run'
