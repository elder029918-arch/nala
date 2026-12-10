# Compila la app de Android (mobile/android) y deja el .apk en release/Nala-movil.apk.
# Usa el Java que trae Android Studio.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path (Split-Path -Parent $PSScriptRoot) 'mobile/android')
$env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr'
if (-not (Test-Path 'local.properties')) {
  "sdk.dir=$($env:LOCALAPPDATA -replace '\\','\\')\\Android\\Sdk" | Set-Content -Encoding ascii 'local.properties'
}
& .\gradlew.bat :app:testDebugUnitTest :app:assembleRelease -q
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$out = Join-Path (Split-Path -Parent (Split-Path -Parent $PWD)) 'release'
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item 'app/build/outputs/apk/release/app-release.apk' (Join-Path $out 'Nala-movil.apk') -Force
Write-Host "==> App lista: release/Nala-movil.apk"
