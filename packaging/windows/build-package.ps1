[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$CertPfx,
    [string]$CertPassword = "",
    [string]$Publisher = "CN=ThrowToTrash Dev",
    [string]$PackageName = "ThrowToTrash",
    [string]$ApplicationId = "ThrowToTrash",
    [string]$Version = "0.1.0.0",
    [string]$OutDir = "$PSScriptRoot\..\out",
    [switch]$SkipSign
)

$ErrorActionPreference = 'Stop'

function Find-SdkTool([string]$Name) {
    $command = Get-Command $Name -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $roots = @()
    if (${env:ProgramFiles(x86)}) { $roots += (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin') }
    if ($env:ProgramFiles) { $roots += (Join-Path $env:ProgramFiles 'Windows Kits\10\bin') }
    foreach ($root in $roots) {
        if (Test-Path -LiteralPath $root) {
            $found = Get-ChildItem -LiteralPath $root -Recurse -Filter $Name -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -match '\\x64\\' } |
                Sort-Object FullName -Descending |
                Select-Object -First 1
            if ($found) { return $found.FullName }
        }
    }
    throw "$Name was not found. Install the Windows SDK."
}

$outDirFull = $OutDir
New-Item -ItemType Directory -Force -Path $outDirFull | Out-Null
$outDirFull = (Resolve-Path -LiteralPath $outDirFull).Path
$stage = Join-Path $outDirFull 'identity'
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

$appManifestPath = Join-Path $PSScriptRoot 'app.manifest'
if (Test-Path -LiteralPath $appManifestPath) {
    $appManifest = Get-Content -LiteralPath $appManifestPath -Raw
    if ($appManifest -notmatch 'publisher="([^"]+)"') { throw 'app.manifest publisher not found.' }
    $manifestPublisher = [System.Net.WebUtility]::HtmlDecode($Matches[1])
    if ($appManifest -notmatch 'packageName="([^"]+)"') { throw 'app.manifest packageName not found.' }
    $manifestPackageName = $Matches[1]
    if ($appManifest -notmatch 'applicationId="([^"]+)"') { throw 'app.manifest applicationId not found.' }
    $manifestApplicationId = $Matches[1]
    if ($manifestPublisher -ne $Publisher -or $manifestPackageName -ne $PackageName -or $manifestApplicationId -ne $ApplicationId) {
        throw "Embedded app.manifest identity ($manifestPublisher, $manifestPackageName, $manifestApplicationId) does not match the package ($Publisher, $PackageName, $ApplicationId). Edit packaging\windows\app.manifest and rebuild throw-trash.exe first."
    }
}

$template = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'AppxManifest.template.xml') -Raw
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Assets') -Destination $stage -Recurse
$manifest = $template.Replace('{{PUBLISHER}}', [System.Security.SecurityElement]::Escape($Publisher)).Replace('{{NAME}}', $PackageName).Replace('{{APP_ID}}', $ApplicationId).Replace('{{VERSION}}', $Version)
Set-Content -LiteralPath (Join-Path $stage 'AppxManifest.xml') -Value $manifest -Encoding UTF8 -NoNewline

$msix = Join-Path $outDirFull 'ThrowToTrash.Identity.msix'
$makeAppx = Find-SdkTool 'MakeAppx.exe'
& $makeAppx pack /o /nv /d $stage /p $msix
if ($LASTEXITCODE -ne 0) { throw "MakeAppx failed with exit code $LASTEXITCODE" }

if (-not $SkipSign) {
    $pfx = (Resolve-Path -LiteralPath $CertPfx).Path
    $signtool = Find-SdkTool 'SignTool.exe'
    $signArgs = @('sign', '/fd', 'SHA256', '/f', $pfx)
    if (-not [string]::IsNullOrEmpty($CertPassword)) {
        $signArgs += @('/p', $CertPassword)
    }
    $signArgs += $msix
    & $signtool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "SignTool failed with exit code $LASTEXITCODE" }
}

Write-Host "Sparse identity package ready: $msix"
Write-Host "Publisher: $Publisher; package name: $PackageName; version: $Version"
Write-Host "The app manifest embedded in throw-trash.exe must match these identity values."