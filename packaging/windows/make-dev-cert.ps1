[CmdletBinding()]
param(
    [string]$Publisher = "CN=ThrowToTrash Dev",
    [string]$OutDir = "$PSScriptRoot\..\out",
    [string]$Password = "throwtrash-dev"
)

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$outDirFull = (Resolve-Path -LiteralPath $OutDir).Path
$cert = New-SelfSignedCertificate `
    -Type CodeSigningCert `
    -Subject $Publisher `
    -CertStoreLocation 'Cert:\CurrentUser\My' `
    -KeyExportPolicy Exportable `
    -HashAlgorithm SHA256 `
    -NotAfter (Get-Date).AddYears(3)
$pfx = Join-Path $outDirFull 'ThrowToTrash.Dev.pfx'
$cer = Join-Path $outDirFull 'ThrowToTrash.Dev.cer'
$secure = ConvertTo-SecureString -String $Password -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $secure | Out-Null
Export-Certificate -Cert $cert -FilePath $cer | Out-Null
Import-Certificate -FilePath $cer -CertStoreLocation 'Cert:\CurrentUser\TrustedPeople' | Out-Null
Write-Host "Development certificate created and trusted for the current user."
Write-Host "  PFX: $pfx"
Write-Host "  CER: $cer"
Write-Host "  Password: $Password"