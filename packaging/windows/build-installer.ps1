[CmdletBinding()]
param(
    [string]$Iscc = "",
    [string]$CertPfx = "",
    [string]$CertPassword = "",
    [string]$Publisher = "CN=ThrowToTrash Dev",
    [string]$Version = "0.1.0.0",
    [switch]$ClassicOnly,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path $PSScriptRoot -Parent
$RepoRoot = Split-Path $RepoRoot -Parent
Set-Location $RepoRoot

if ($ClassicOnly -and $CertPfx) { throw 'Choose either -ClassicOnly or -CertPfx.' }
if (-not $ClassicOnly -and [string]::IsNullOrWhiteSpace($CertPfx)) {
    throw 'The Windows 11 installer needs -CertPfx. Use -ClassicOnly explicitly for the legacy installer.'
}
if (-not $SkipBuild) {
    cargo build --release --locked -p throw-trash -p throw-trash-shell
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
}

if (-not [string]::IsNullOrWhiteSpace($CertPfx)) {
    & (Join-Path $PSScriptRoot 'build-package.ps1') -CertPfx $CertPfx -CertPassword $CertPassword -Publisher $Publisher -Version $Version
} else {
    Write-Host 'No -CertPfx supplied: building a classic context-menu installer (Windows 11 "Show more options").'
}

$isccPath = $Iscc
if ([string]::IsNullOrWhiteSpace($isccPath)) {
    $candidates = @()
    if ($env:LOCALAPPDATA) { $candidates += (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe') }
    if (${env:ProgramFiles(x86)}) { $candidates += (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe') }
    if ($env:ProgramFiles) { $candidates += (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe') }
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) { $isccPath = $candidate; break }
    }
    if ([string]::IsNullOrWhiteSpace($isccPath)) {
        $command = Get-Command iscc -ErrorAction SilentlyContinue
        if ($command) { $isccPath = $command.Source }
    }
}
if ([string]::IsNullOrWhiteSpace($isccPath)) {
    throw 'ISCC.exe not found. Install Inno Setup 6 or pass -Iscc <path>.'
}

$compilerArgs = @()
if (-not $ClassicOnly) { $compilerArgs += '/DModern' }
$compilerArgs += (Join-Path $PSScriptRoot 'throw-trash.iss')
& $isccPath @compilerArgs
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }

$artifact = Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot '..\out') -Filter '*.exe' -File |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
if (-not $artifact) { throw 'ISCC succeeded but no installer .exe was produced.' }
Write-Host "Installer built: $($artifact.FullName)"
Write-Host "SHA256: $((Get-FileHash -LiteralPath $artifact.FullName -Algorithm SHA256).Hash)"