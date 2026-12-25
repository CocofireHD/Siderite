# Builds Siderite and the plugin CLI into $Prefix\bin (default %LOCALAPPDATA%\HorizonServer).
# Needs Rust 1.95+ (https://rustup.rs). See docs/hosting.md for the server itself.
param(
    [string]$Prefix = "$env:LOCALAPPDATA\HorizonServer",
    [ValidateSet('release', 'fast')][string]$Profile = 'release'
)
$ErrorActionPreference = 'Stop'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'install: Rust (cargo) is needed: https://rustup.rs'
}
$bin = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath((Join-Path $Prefix 'bin'))
Push-Location -LiteralPath $PSScriptRoot
try {
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    cargo build --locked --profile $Profile --target-dir $target --no-default-features `
        -p siderite-plugin-sdk --bin siderite-plugin `
        -p horizon-server --bin horizon-server -p horizon-prepare --bin horizon-prepare `
        -p horizon-game --bin horizon-client --features horizon-game/upstream-parallel-mobs
    if ($LASTEXITCODE -ne 0) {
        throw "Siderite build failed (cargo exit $LASTEXITCODE). No files installed."
    }
    $output = Join-Path $target $Profile
    New-Item -ItemType Directory -Force -Path $bin | Out-Null
    Copy-Item -LiteralPath (Join-Path $output 'horizon-server.exe') -Destination $bin -Force
    Copy-Item -LiteralPath (Join-Path $output 'horizon-client.exe') -Destination (Join-Path $bin 'horizon-engine.exe') -Force
    Copy-Item -LiteralPath (Join-Path $output 'horizon-prepare.exe') -Destination $bin -Force
    Copy-Item -LiteralPath (Join-Path $output 'siderite-plugin.exe') -Destination $bin -Force
    Write-Host "Installed Siderite in $bin"
    Write-Host 'Follow the setup steps in README.md to prepare Minecraft 26.4.1 and start the server.'
} finally {
    Pop-Location
}
