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
    Get-AppxPackage -Name 'ThrowToTrash' -ErrorAction SilentlyContinue | ForEach-Object {
        Remove-AppxPackage -Package $_.PackageFullName -ErrorAction SilentlyContinue
    }
}

if ($Uninstall) {
    Remove-ModernPackage
    $existingDll = Join-Path $InstallDir 'throw-trash-shell.dll'
    Remove-ClassicRegistration $existingDll
    if (-not $NoCopy -and (Test-Path -LiteralPath $InstallDir)) {
        $resolvedInstall = (Resolve-Path -LiteralPath $InstallDir).Path
        $resolvedScript = (Resolve-Path -LiteralPath $ScriptDir).Path
        $programsRoot = Join-Path $env:LOCALAPPDATA 'Programs'
        if ($resolvedInstall -ne $resolvedScript -and $resolvedInstall.StartsWith($programsRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
            Remove-Item -LiteralPath $resolvedInstall -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    Write-Host 'Uninstalled Throw to Trash.'
    return
}

if ([string]::IsNullOrWhiteSpace($SourceDir)) {
    if (Test-Path -LiteralPath (Join-Path $ScriptDir 'throw-trash.exe')) {
        $SourceDir = $ScriptDir
    } else {
        $SourceDir = (Resolve-Path -LiteralPath (Join-Path $ScriptDir '..\..\target\release')).Path
    }
}
$SourceDir = (Resolve-Path -LiteralPath $SourceDir).Path
foreach ($name in @('throw-trash.exe', 'throw-trash-shell.dll')) {
    $candidate = Join-Path $SourceDir $name
    if (-not (Test-Path -LiteralPath $candidate)) {
        throw "Missing build output: $candidate. Run cargo build --release --locked first."
    }
}

if (-not $NoCopy) {
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $SourceDir 'throw-trash.exe') -Destination $InstallDir -Force
    Copy-Item -LiteralPath (Join-Path $SourceDir 'throw-trash-shell.dll') -Destination $InstallDir -Force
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

if (-not $ModernOnly) {
    $regsvr = Get-Regsvr32Path
    & $regsvr /s $dll
    if ($LASTEXITCODE -ne 0) {
        throw "regsvr32 failed with exit code $LASTEXITCODE"
    }
}

if (-not $NoModern) {
    if ([string]::IsNullOrWhiteSpace($PackagePath)) {
        $autoPackage = Join-Path $InstallDir 'ThrowToTrash.Identity.msix'
        if (Test-Path -LiteralPath $autoPackage) {
            $PackagePath = $autoPackage
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($PackagePath)) {
        $PackagePath = (Resolve-Path -LiteralPath $PackagePath).Path
        try {
            try {
                Add-AppxPackage -Path $PackagePath -ExternalLocation $InstallDir -ErrorAction Stop
            } catch {
                $hex = '{0:X8}' -f ($_.Exception.HResult -band 0xFFFFFFFF)
                if ($hex -ne '80073CFB') {
                    throw
                }
                Get-AppxPackage -Name 'ThrowToTrash' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction Stop
                Add-AppxPackage -Path $PackagePath -ExternalLocation $InstallDir -ErrorAction Stop
            }
        } catch {
            if ($ModernOnly) {
                throw
            }
            Write-Warning "Could not register the modern Explorer command (the classic command remains available): $($_.Exception.Message)"
        }
    }
}

Write-Host "Installed Throw to Trash in $InstallDir"