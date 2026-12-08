# Genera release/NalaSetup.exe: tests de frontend y Rust, build de Tauri y copia del instalador.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

function Invoke-Step([string]$name, [scriptblock]$cmd) {
  Write-Host "==> $name"
  & $cmd
  if ($LASTEXITCODE -ne 0) { Write-Error "Falló: $name (código $LASTEXITCODE)"; exit $LASTEXITCODE }
}

Invoke-Step 'Tests del frontend' { npm test }
Invoke-Step 'Tests de Rust' { cargo test --manifest-path src-tauri/Cargo.toml }
Invoke-Step 'Build de Tauri' { npm run tauri build }

$setup = Get-ChildItem 'src-tauri/target/release/bundle/nsis/Nala_*_x64-setup.exe' |
  Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $setup) { Write-Error 'No se encontró el instalador NSIS'; exit 1 }

New-Item -ItemType Directory -Force release | Out-Null
Copy-Item -LiteralPath $setup.FullName -Destination 'release/NalaSetup.exe' -Force
$mb = [math]::Round((Get-Item 'release/NalaSetup.exe').Length / 1MB, 1)
Write-Host "==> Listo: release/NalaSetup.exe ($mb MB)"
