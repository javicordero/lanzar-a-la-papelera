[CmdletBinding()]
param(
    [string]$SourceDir = "",
    [string]$InstallDir = "$env:LOCALAPPDATA\Programs\lanzar-a-la-papelera",
    [string]$PackagePath = "",
    [switch]$ModernOnly,
    [switch]$NoCopy,
    [switch]$NoModern,
    [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

function Get-Regsvr32Path {
    # Always use the 64-bit tool so the x64 shell DLL can be loaded even when
    # the installer or PowerShell process is 32-bit.
    if ([Environment]::Is64BitOperatingSystem -and -not [Environment]::Is64BitProcess) {
        $native = Join-Path $env:SystemRoot 'Sysnative\regsvr32.exe'
        if (Test-Path -LiteralPath $native) { return $native }
    }
    return (Join-Path $env:SystemRoot 'System32\regsvr32.exe')
}

function Remove-ClassicRegistration([string]$DllPath) {
    $regsvr = Get-Regsvr32Path
    if (Test-Path -LiteralPath $DllPath) {
        & $regsvr /s /u $DllPath | Out-Null
    }
    $clsid = '{C7A4E8D2-3B6F-4F1A-9D2C-5E8A1B7F6C31}'
    foreach ($key in @(
            "HKCU:\Software\Classes\CLSID\$clsid",
            "HKCU:\Software\Classes\*\shellex\ContextMenuHandlers\ThrowToTrash",
            "HKCU:\Software\Classes\Directory\shellex\ContextMenuHandlers\ThrowToTrash")) {
        Remove-Item -LiteralPath $key -Recurse -Force -ErrorAction SilentlyContinue
    }
}

function Remove-ModernPackage {
    Get-AppxPackage -Name 'ThrowToTrash' -ErrorAction Stop | ForEach-Object {
        Remove-AppxPackage -Package $_.PackageFullName -ErrorAction Stop
    }
}

if ($Uninstall) {
    Remove-ModernPackage
    $existingDll = Join-Path $InstallDir 'throw-trash-shell.dll'
    Remove-ClassicRegistration $existingDll
    if (-not $NoCopy -and (Test-Path -LiteralPath $InstallDir)) {
        foreach ($file in @('throw-trash.exe', 'throw-trash-shell.dll', 'ThrowToTrash.Identity.msix',
                'Assets\Square150x150Logo.png', 'Assets\Square44x44Logo.png', 'Assets\StoreLogo.png')) {
            $installed = Join-Path $InstallDir $file
            if (Test-Path -LiteralPath $installed -PathType Leaf) { Remove-Item -LiteralPath $installed -Force }
        }
        foreach ($dir in @((Join-Path $InstallDir 'Assets'), $InstallDir)) {
            if ((Test-Path -LiteralPath $dir) -and -not (Get-ChildItem -LiteralPath $dir -Force)) {
                Remove-Item -LiteralPath $dir
            }
        }
    }
    Write-Host 'Uninstalled Throw to Trash.'
    return
}

if ($ModernOnly -and $NoModern) { throw 'Conflicting menu modes.' }
$win11 = [int](Get-ItemPropertyValue -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -Name CurrentBuildNumber) -ge 22000
if ($ModernOnly -and -not $win11) { throw 'The modern menu requires Windows 11.' }
if ($win11 -and -not $NoModern) {
    if ([string]::IsNullOrWhiteSpace($PackagePath)) {
        $PackagePath = Join-Path $InstallDir 'ThrowToTrash.Identity.msix'
    }
    if (-not (Test-Path -LiteralPath $PackagePath -PathType Leaf)) {
        throw 'Missing signed ThrowToTrash.Identity.msix. Build with -CertPfx or explicitly request -NoModern for the classic menu.'
    }
    $PackagePath = (Resolve-Path -LiteralPath $PackagePath).Path
}

if ([string]::IsNullOrWhiteSpace($SourceDir)) {
    if (Test-Path -LiteralPath (Join-Path $ScriptDir 'throw-trash.exe')) {
        $SourceDir = $ScriptDir
    } else {
        $SourceDir = (Resolve-Path -LiteralPath (Join-Path $ScriptDir '..\..\target\release')).Path
    }
}
$SourceDir = (Resolve-Path -LiteralPath $SourceDir).Path
$sourceDll = if ($NoCopy) { 'throw-trash-shell.dll' } else { 'throw_trash_shell.dll' }
foreach ($name in @('throw-trash.exe', $sourceDll)) {
    $candidate = Join-Path $SourceDir $name
    if (-not (Test-Path -LiteralPath $candidate)) {
        throw "Missing build output: $candidate. Run cargo build --release --locked first."
    }
}

if (-not $NoCopy) {
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $SourceDir 'throw-trash.exe') -Destination $InstallDir -Force
    Copy-Item -LiteralPath (Join-Path $SourceDir $sourceDll) -Destination (Join-Path $InstallDir 'throw-trash-shell.dll') -Force
    $sourceAssets = Join-Path $SourceDir 'Assets'
    if (Test-Path -LiteralPath $sourceAssets) {
        Copy-Item -LiteralPath $sourceAssets -Destination $InstallDir -Recurse -Force
    } else {
        $scriptAssets = Join-Path $ScriptDir 'Assets'
        if (Test-Path -LiteralPath $scriptAssets) {
            Copy-Item -LiteralPath $scriptAssets -Destination $InstallDir -Recurse -Force
        }
    }
}

$InstallDir = (Resolve-Path -LiteralPath $InstallDir).Path
$dll = Join-Path $InstallDir 'throw-trash-shell.dll'
if (-not (Test-Path -LiteralPath $dll)) {
    throw "Missing installed DLL: $dll"
}

if ($win11 -and -not $NoModern) {
    try {
        Add-AppxPackage -Path $PackagePath -ExternalLocation $InstallDir -ErrorAction Stop
    } catch {
        # Reinstalling a package built with the same version but different content.
        if (('{0:X8}' -f $_.Exception.HResult) -ne '80073CFB') { throw }
        Remove-ModernPackage
        Add-AppxPackage -Path $PackagePath -ExternalLocation $InstallDir -ErrorAction Stop
    }
    $registered = Get-AppxPackage -Name 'ThrowToTrash' -ErrorAction Stop
    if (-not $registered -or $registered.Status -ne 'Ok') {
        throw 'The Explorer identity package is not healthy.'
    }
    $manifest = Get-AppxPackageManifest -Package $registered.PackageFullName
    if (-not $manifest.SelectSingleNode("//*[local-name()='Verb' and @Clsid='E2B9F6C4-7A1D-4C8E-B3F5-9D6A2E4C8B70']")) {
        throw 'The registered package lacks the Explorer command.'
    }
    Remove-ClassicRegistration $dll
    Write-Host "Modern Explorer command registered: $($registered.PackageFullName)"
} else {
    $regsvr = Get-Regsvr32Path
    $process = Start-Process -FilePath $regsvr -ArgumentList "/s `"$dll`"" -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "regsvr32 failed: $($process.ExitCode)" }
    Write-Host "Classic Explorer command registered."
}
Write-Host "Installed Throw to Trash in $InstallDir"
