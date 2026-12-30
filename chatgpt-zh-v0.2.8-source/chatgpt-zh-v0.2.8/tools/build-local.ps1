param(
    [switch]$SkipTests,
    [string]$MinGWPath = ""
)

$ErrorActionPreference = "Stop"
$project = Split-Path -Parent $PSScriptRoot
Push-Location $project
try {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) {
        throw "cargo was not found. Install Rust from https://rustup.rs and reopen the terminal."
    }
    if ($MinGWPath) {
        if (-not (Test-Path (Join-Path $MinGWPath "gcc.exe"))) {
            throw "-MinGWPath must point to a MinGW bin directory containing gcc.exe and dlltool.exe."
        }
        $env:PATH = "$MinGWPath;$env:PATH"
    }
    if (-not $SkipTests) {
        & cargo test --locked
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }
    }
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    $exe = Join-Path $project "target\release\ai-client-zh.exe"
    if (-not (Test-Path $exe)) { throw "Release executable was not produced: $exe" }
    $item = Get-Item $exe
    Write-Host ""
    Write-Host ("Built: {0} ({1:N2} MiB)" -f $item.FullName, ($item.Length / 1MB))
    Write-Host ("SHA256: {0}" -f (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant())
}
finally {
    Pop-Location
}
