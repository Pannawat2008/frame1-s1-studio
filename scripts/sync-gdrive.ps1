<#
.SYNOPSIS
Mirrors Frame1-S1-Studio cleanly into Google Drive (G:\My Drive\Frame1-S1-Studio)
while excluding Rust target/, node_modules/, dist/, .git/, and generated wasm pkg.
#>

$Source = "C:\Users\Panna\.gemini\antigravity\scratch\Frame1-S1-Studio"
$Destination = "G:\My Drive\Frame1-S1-Studio"

if (-not (Test-Path "G:\My Drive")) {
    Write-Error "Google Drive mount (G:\My Drive) is not available."
    exit 1
}

New-Item -ItemType Directory -Force -Path $Destination | Out-Null

$robocopyArgs = @(
    $Source,
    $Destination,
    "/MIR",
    "/R:2",
    "/W:2",
    "/NP",
    "/NFL",
    "/NDL",
    "/XD", "target", "node_modules", "dist", ".git", "pkg", "wasm", "__pycache__",
    "/XF", "*.tmp", "*.log", "*.FCBak", "*.FCStd1"
)

& robocopy @robocopyArgs
$rc = $LASTEXITCODE
if ($rc -ge 8) {
    Write-Error "Robocopy failed with exit code $rc"
    exit $rc
}

$count = (Get-ChildItem -Path $Destination -Recurse -File).Count
Write-Output "Google Drive mirror complete (robocopy exit=$rc, files=$count): $Destination"
