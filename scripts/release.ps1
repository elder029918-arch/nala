# Genera release/NalaSetup.exe: tests de frontend y Rust, build de Tauri y copia del instalador.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

function Invoke-Step([string]$name, [scriptblock]$cmd) {
  Write-Host "==> $name"
  & $cmd
  if ($LASTEXITCODE -ne 0) { Write-Error "Falló: $name (código $LASTEXITCODE)"; exit $LASTEXITCODE }
}

# Un latest.json de otra versión nunca debe quedarse en la carpeta (se subiría por error).
Remove-Item 'release/latest.json' -ErrorAction SilentlyContinue

Invoke-Step 'Tests del frontend' { npm test }
# El paquete va antes que los tests de Rust: Nala.msix es un recurso de Tauri y, en un equipo
# limpio (GitHub Actions), sin él no compila ni siquiera para las pruebas.
Invoke-Step 'Paquete de notificaciones' { powershell -ExecutionPolicy Bypass -File scripts/notify-package.ps1 }
Invoke-Step 'Tests de Rust' { cargo test --manifest-path src-tauri/Cargo.toml }

# Actualizaciones firmadas: hace falta la clave privada (TAURI_SIGNING_PRIVATE_KEY, su ruta o su
# contenido, y TAURI_SIGNING_PRIVATE_KEY_PASSWORD) y la pública en src-tauri/updater.pub.
$signed = (Test-Path 'src-tauri/updater.pub') -and [bool]$env:TAURI_SIGNING_PRIVATE_KEY
if ($signed) {
  $env:NALA_UPDATER_PUBKEY = (Get-Content -Raw 'src-tauri/updater.pub').Trim()
  # Tauri también necesita la clave pública en su configuración para firmar el instalador.
  $cfg = @{ bundle = @{ createUpdaterArtifacts = $true }; plugins = @{ updater = @{ pubkey = $env:NALA_UPDATER_PUBKEY } } }
  $cfgPath = Join-Path (Get-Location) 'src-tauri/target/tauri.updater.gen.json'
  New-Item -ItemType Directory -Force (Split-Path $cfgPath) | Out-Null
  [IO.File]::WriteAllText($cfgPath, ($cfg | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
  Invoke-Step 'Build de Tauri (firmado)' { npm run tauri build -- --config $cfgPath }
} else {
  Write-Warning 'Actualizaciones SIN FIRMAR: no se genera latest.json y este instalador no sirve para actualizar. Define TAURI_SIGNING_PRIVATE_KEY y TAURI_SIGNING_PRIVATE_KEY_PASSWORD en esta ventana (ver arreglos.md).'
  $env:NALA_UPDATER_PUBKEY = ''
  Invoke-Step 'Build de Tauri' { npm run tauri build }
}

$setup = Get-ChildItem 'src-tauri/target/release/bundle/nsis/Nala_*_x64-setup.exe' |
  Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $setup) { Write-Error 'No se encontró el instalador NSIS'; exit 1 }

New-Item -ItemType Directory -Force release | Out-Null
Copy-Item -LiteralPath $setup.FullName -Destination 'release/NalaSetup.exe' -Force
if ($signed) {
  $sig = Get-Content -Raw "$($setup.FullName).sig"
  $version = (Get-Content -Raw 'package.json' | ConvertFrom-Json).version
  $manifest = [ordered]@{
    version   = $version
    notes     = "Nala $version"
    pub_date  = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = [ordered]@{
      'windows-x86_64' = [ordered]@{
        signature = $sig.Trim()
        url       = "https://github.com/elder029918-arch/nala/releases/download/v$version/NalaSetup.exe"
      }
    }
  }
  # Sin BOM: el updater de Tauri no acepta JSON con BOM (Set-Content -Encoding utf8 lo añade en PS 5.1).
  $json = $manifest | ConvertTo-Json -Depth 5
  [IO.File]::WriteAllText((Join-Path (Get-Location) 'release/latest.json'), $json, (New-Object Text.UTF8Encoding $false))
  Write-Host "==> release/latest.json listo (sube NalaSetup.exe y latest.json a la release v$version)"
}
$mb = [math]::Round((Get-Item 'release/NalaSetup.exe').Length / 1MB, 1)
Write-Host "==> Listo: release/NalaSetup.exe ($mb MB)"
