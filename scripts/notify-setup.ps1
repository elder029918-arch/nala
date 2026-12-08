# Una sola vez, en el PC de Elder: crea el certificado que firma el paquete de notificaciones y lo
# marca de confianza SOLO en este equipo (Windows pide permiso de administrador para eso).
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$subject = 'CN=Nala Elder'

$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq $subject -and $_.HasPrivateKey } |
  Select-Object -First 1
if (-not $cert) {
  $cert = New-SelfSignedCertificate -Type Custom -Subject $subject -KeyUsage DigitalSignature `
    -FriendlyName 'Nala (paquete de notificaciones)' -CertStoreLocation 'Cert:\CurrentUser\My' `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}') -NotAfter (Get-Date).AddYears(5)
  Write-Host '==> Certificado creado en tu almacén personal'
}

$cer = Join-Path $env:TEMP 'nala-notify.cer'
Export-Certificate -Cert $cert -FilePath $cer | Out-Null
Write-Host '==> Windows pedirá permiso de administrador para confiar en el certificado (solo en este PC).'
Start-Process powershell -Verb RunAs -Wait -ArgumentList @(
  '-NoProfile', '-Command', "Import-Certificate -FilePath '$cer' -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null"
)
Remove-Item $cer -ErrorAction SilentlyContinue
Write-Host '==> Listo. Ahora ejecuta `npm run release` e instala release\NalaSetup.exe.'
