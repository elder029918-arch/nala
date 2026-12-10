# Genera src-tauri/packaging/Nala.msix: paquete "sparse" que da identidad a nala.exe para leer
# las notificaciones de Windows. Lo firma si existe el certificado de `npm run notify-setup`.
$ErrorActionPreference = 'Stop'
# Lanzado desde PowerShell 7 (GitHub Actions), PowerShell 5 hereda sus rutas de módulos y se
# queda sin la unidad Cert:. Con las rutas del sistema carga sus propios módulos.
if ($PSVersionTable.PSVersion.Major -le 5) {
  $env:PSModulePath = [Environment]::GetEnvironmentVariable('PSModulePath', 'Machine')
  Import-Module Microsoft.PowerShell.Security
}
Set-Location (Split-Path -Parent $PSScriptRoot)
$out = 'src-tauri/packaging/Nala.msix'
$version = (Get-Content -Raw 'package.json' | ConvertFrom-Json).version
$pv = (($version -split '[-+]')[0]) + '.0'

$bin = 'C:\Program Files (x86)\Windows Kits\10\bin'
$makeappx = Get-ChildItem $bin -Recurse -Filter makeappx.exe -ErrorAction SilentlyContinue |
  Where-Object FullName -like '*\x64\*' | Sort-Object FullName -Descending | Select-Object -First 1
$signtool = Get-ChildItem $bin -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
  Where-Object FullName -like '*\x64\*' | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $makeappx) {
  Write-Warning 'Sin Windows SDK (makeappx): las notificaciones quedan desactivadas.'
  New-Item -ItemType File -Force $out | Out-Null
  exit 0
}

$tmp = Join-Path $env:TEMP 'nala-msix'
Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
New-Item -ItemType Directory $tmp | Out-Null
(Get-Content -Raw 'src-tauri/packaging/AppxManifest.xml').Replace('{{VERSION}}', $pv) |
  Set-Content -Encoding utf8 (Join-Path $tmp 'AppxManifest.xml')
Copy-Item 'src-tauri/icons/128x128.png' (Join-Path $tmp 'logo.png')

& $makeappx.FullName pack /o /nv /d $tmp /p $out | Out-Null
if ($LASTEXITCODE -ne 0) { Write-Error "makeappx falló ($LASTEXITCODE)"; exit 1 }

$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq 'CN=Nala Elder' -and $_.HasPrivateKey } |
  Select-Object -First 1
if ($cert -and $signtool) {
  & $signtool.FullName sign /fd SHA256 /sha1 $cert.Thumbprint $out | Out-Null
  if ($LASTEXITCODE -ne 0) { Write-Error "signtool falló ($LASTEXITCODE)"; exit 1 }
  Write-Host "==> Paquete de notificaciones firmado ($pv)"
} else {
  Write-Warning 'Paquete de notificaciones sin firmar: ejecuta una vez `npm run notify-setup` (ver README).'
}
